//! `compiler` is the root module of Wasker compiler.

use crate::environment::Environment;
use crate::inkwell::init_inkwell;
use crate::section::translate_module;
use anyhow::{anyhow, bail, Context, Result};
use clap::Parser;
use inkwell::{context, passes::PassBuilderOptions, targets};
use std::ops::Range;
use std::path;
use wasmparser::{Payload, Validator, WasmFeatures};
use wat;

#[derive(Parser, Debug)]
#[command(version)]
pub struct Args {
    pub input_file: path::PathBuf,

    #[arg(short, long, default_value = "./wasm.o")]
    pub output_file: path::PathBuf,

    /// LLVM CPU to generate code for
    ///
    /// native: the CPU running Wasker
    /// x86-64, x86-64-v2, x86-64-v3, x86-64-v4: the x86-64 microarchitecture levels
    /// skylake, znver4, ...: other LLVM CPU names (`llc -mcpu=help` lists them)
    #[arg(long, default_value = "native", verbatim_doc_comment)]
    pub cpu: String,

    /// Number of parallel jobs. More than 1 needs `ld`.
    #[arg(short, long, default_value_t = 1)]
    pub jobs: usize,
}

/// Receive a path to a Wasm binary or WAT and compile it into ELF binary.
pub fn compile_wasm_from_file(args: &Args) -> Result<()> {
    // Load bytes as either *.wat or *.wasm
    log::info!("input: {}", args.input_file.as_path().display());
    let buf: Vec<u8> = std::fs::read(&args.input_file)
        .with_context(|| format!("fail to read {}", args.input_file.display()))?;

    // If input is *.wat, convert it into *wasm
    // If input is *.wasm, do nothing
    let wasm = wat::parse_bytes(&buf).context("fail to parse wat")?;

    compile_wasm(&wasm, args)
}

/// Receive a Wasm binary and compile it into ELF binary.
pub fn compile_wasm(wasm: &[u8], args: &Args) -> Result<()> {
    let features = WasmFeatures {
        tail_call: false,
        ..Default::default()
    };
    Validator::new_with_features(features)
        .validate_all(wasm)
        .context("invalid Wasm")?;

    targets::Target::initialize_native(&targets::InitializationConfig::default())
        .map_err(|e| anyhow!("failed to initialize native target: {e}"))?;

    let cpu = resolve_cpu(&args.cpu);
    log::info!("target cpu: {}", cpu.name);

    let obj_path = args.output_file.as_path();
    let ranges = partition_functions(wasm, args.jobs.max(1))?;
    if ranges.len() == 1 {
        let ll_path = obj_path.with_extension("ll");
        compile_part(
            wasm,
            &cpu,
            ranges[0].clone(),
            true,
            obj_path,
            Some(&ll_path),
        )?;
    } else {
        check_ld()?;
        log::info!(
            "write to {} in {} parts, it may take a while",
            obj_path.display(),
            ranges.len()
        );
        let cpu = &cpu;
        let part_paths: Vec<path::PathBuf> = (0..ranges.len())
            .map(|i| obj_path.with_extension(format!("{i}.o")))
            .collect();
        std::thread::scope(|s| {
            let handles: Vec<_> = ranges
                .iter()
                .zip(&part_paths)
                .enumerate()
                .map(|(i, (range, part_path))| {
                    std::thread::Builder::new()
                        .stack_size(PART_THREAD_STACK_SIZE)
                        .spawn_scoped(s, move || {
                            compile_part(wasm, cpu, range.clone(), i == 0, part_path, None)
                                .with_context(|| format!("error compile part {i}"))
                        })
                })
                .collect();
            for handle in handles {
                handle?.join().map_err(|_| anyhow!("thread panicked"))??;
            }
            anyhow::Ok(())
        })?;
        link_parts(&part_paths, obj_path)?;
    }

    log::info!("Compile success");
    Ok(())
}

// Same stack size as the main thread
const PART_THREAD_STACK_SIZE: usize = 8 << 20;

/// Split functions into at most `jobs` ranges of similar byte size.
fn partition_functions(wasm: &[u8], jobs: usize) -> Result<Vec<Range<u32>>> {
    let mut sizes = Vec::new();
    for payload in wasmparser::Parser::new(0).parse_all(wasm) {
        if let Payload::CodeSectionEntry(body) = payload? {
            sizes.push(body.range().len());
        }
    }
    let total: usize = sizes.iter().sum();

    let mut ranges = Vec::new();
    let mut start = 0;
    let mut acc = 0;
    for (i, size) in sizes.iter().enumerate() {
        acc += size;
        let end = i as u32 + 1;
        if ranges.len() + 1 < jobs
            && end < sizes.len() as u32
            && acc * jobs >= total * (ranges.len() + 1)
        {
            ranges.push(start..end);
            start = end;
        }
    }
    ranges.push(start..sizes.len() as u32);
    Ok(ranges)
}

fn compile_part(
    wasm: &[u8],
    cpu: &TargetCpu,
    code_range: Range<u32>,
    is_primary: bool,
    obj_path: &path::Path,
    ll_path: Option<&path::Path>,
) -> Result<()> {
    // Prepare inkwell (Rust-wrapper of LLVM) instances
    let context = context::Context::create();
    let module = context.create_module("wasker_module");
    let builder = context.create_builder();
    let (inkwell_types, inkwell_insts) = init_inkwell(&context, &module);
    let mut environment = Environment::new(
        &context,
        &module,
        builder,
        inkwell_types,
        inkwell_insts,
        code_range,
        is_primary,
    );

    // translate wasm to LLVM IR
    let start = std::time::Instant::now();
    translate_module(wasm, &mut environment)?;
    let translate = start.elapsed();

    let target_machine = get_target_machine(cpu)
        .map_err(|e| anyhow!(e))
        .context("error get_target_machine")?;
    let pass_options = PassBuilderOptions::create();
    let start = std::time::Instant::now();
    module
        .run_passes("default<O3>", &target_machine, pass_options)
        .map_err(|e| anyhow!(e.to_string()))
        .context("fail run_passes")?;
    let optimize = start.elapsed();

    if let Some(ll_path) = ll_path {
        log::info!("write to {}", ll_path.display());
        module
            .print_to_file(ll_path)
            .map_err(|e| anyhow!(e.to_string()))
            .context("fail print_to_file")?;

        log::info!("write to {}, it may take a while", obj_path.display());
    }

    // output LLVM IR to native ELF
    let start = std::time::Instant::now();
    target_machine
        .write_to_file(&module, targets::FileType::Object, obj_path)
        .map_err(|e| anyhow!(e.to_string()))
        .context("fail write_to_file")?;
    log::debug!(
        "{}: translate {:.1}s, optimize {:.1}s, codegen {:.1}s",
        obj_path.display(),
        translate.as_secs_f64(),
        optimize.as_secs_f64(),
        start.elapsed().as_secs_f64()
    );
    Ok(())
}

fn check_ld() -> Result<()> {
    std::process::Command::new("ld")
        .arg("--version")
        .output()
        .context("fail to run ld. Install binutils or use --jobs 1")?;
    Ok(())
}

fn link_parts(part_paths: &[path::PathBuf], obj_path: &path::Path) -> Result<()> {
    let status = std::process::Command::new("ld")
        .arg("-r")
        .arg("-o")
        .arg(obj_path)
        .args(part_paths)
        .status()
        .context("fail to run ld")?;
    if !status.success() {
        bail!("ld -r failed: {status}");
    }
    for part_path in part_paths {
        std::fs::remove_file(part_path)?;
    }
    Ok(())
}

struct TargetCpu {
    name: String,
    features: String,
}

fn resolve_cpu(cpu: &str) -> TargetCpu {
    if cpu == "native" {
        TargetCpu {
            name: targets::TargetMachine::get_host_cpu_name().to_string(),
            features: targets::TargetMachine::get_host_cpu_features().to_string(),
        }
    } else {
        TargetCpu {
            name: cpu.to_owned(),
            features: String::new(),
        }
    }
}

fn get_target_machine(cpu: &TargetCpu) -> Result<targets::TargetMachine, String> {
    use targets::{CodeModel, RelocMode, Target, TargetMachine};

    let triple = TargetMachine::get_default_triple();
    let target = Target::from_triple(&triple).map_err(|e| format!("failed to get target: {e}"))?;

    let opt_level = inkwell::OptimizationLevel::Aggressive;
    let reloc_mode = RelocMode::Default;
    let code_model = CodeModel::Default;

    target
        .create_target_machine(
            &triple,
            &cpu.name,
            &cpu.features,
            opt_level,
            reloc_mode,
            code_model,
        )
        .ok_or("failed to get target machine".to_string())
}
