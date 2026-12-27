# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.0](https://github.com/mewz-project/wasker/compare/v0.3.1...v0.4.0) - 2026-12-27

### Fixed

- Call the start function ([#200](https://github.com/mewz-project/wasker/pull/200))

## [0.3.1](https://github.com/mewz-project/wasker/compare/v0.3.0...v0.3.1) - 2026-12-25

### Other

- Update spec tests to wg-2.0 ([#197](https://github.com/mewz-project/wasker/pull/197))
- Run the malformed text tests ([#196](https://github.com/mewz-project/wasker/pull/196))
- Update wasmparser to 0.263 ([#193](https://github.com/mewz-project/wasker/pull/193))
- Check ld before compiling in parallel ([#195](https://github.com/mewz-project/wasker/pull/195))
- Validate Wasm before compile ([#194](https://github.com/mewz-project/wasker/pull/194))
- Link libgcc in release build ([#179](https://github.com/mewz-project/wasker/pull/179))

## [0.3.0](https://github.com/mewz-project/wasker/compare/v0.2.5...v0.3.0) - 2026-12-22

### Fixed

- fix trunc_sat operations ([#144](https://github.com/mewz-project/wasker/pull/144))

### Other

- Compile in parallel ([#169](https://github.com/mewz-project/wasker/pull/169))
- Fix static release build ([#175](https://github.com/mewz-project/wasker/pull/175))
- Update Rust target to wasm32-wasip1 ([#176](https://github.com/mewz-project/wasker/pull/176))
- *(deps)* bump rust from 1.98.0-bookworm to 1.100.0-bookworm ([#164](https://github.com/mewz-project/wasker/pull/164))
- *(deps)* bump wat from 1.261.0 to 1.263.0 ([#160](https://github.com/mewz-project/wasker/pull/160))
- *(deps)* bump inkwell from 0.10.0 to 0.11.0 ([#158](https://github.com/mewz-project/wasker/pull/158))
- *(deps)* bump actions/checkout from 6 to 7 ([#139](https://github.com/mewz-project/wasker/pull/139))
- Mask the shift count of shl and shr ([#168](https://github.com/mewz-project/wasker/pull/168))
- Add --cpu option to choose the target CPU ([#167](https://github.com/mewz-project/wasker/pull/167))
- *(deps)* bump log from 0.4.34 to 0.4.35 ([#163](https://github.com/mewz-project/wasker/pull/163))
- *(deps)* bump wast from 261.0.0 to 263.0.0 ([#161](https://github.com/mewz-project/wasker/pull/161))
- Zero-extend memory.copy/memory.fill operands to i64 ([#166](https://github.com/mewz-project/wasker/pull/166))
- propagate NaN and order signed zeros in float min/max ([#162](https://github.com/mewz-project/wasker/pull/162))
- Run spectest directly ([#153](https://github.com/mewz-project/wasker/pull/153))

## [0.2.5](https://github.com/mewz-project/wasker/compare/v0.2.4...v0.2.5) - 2026-09-27

### Other

- Fix release build ([#135](https://github.com/mewz-project/wasker/pull/135))
- *(deps)* bump actions/cache from 4 to 6 ([#131](https://github.com/mewz-project/wasker/pull/131))
- *(deps)* bump softprops/action-gh-release from 2 to 3 ([#130](https://github.com/mewz-project/wasker/pull/130))
- *(deps)* bump actions/checkout from 6 to 7 ([#124](https://github.com/mewz-project/wasker/pull/124))

## [0.2.4](https://github.com/mewz-project/wasker/compare/v0.2.3...v0.2.4) - 2026-09-26

### Other

- Fix CI error ([#134](https://github.com/mewz-project/wasker/pull/134))
- Add static linked release binary ([#121](https://github.com/mewz-project/wasker/pull/121))
- Add --version option ([#122](https://github.com/mewz-project/wasker/pull/122))
- *(deps)* bump rust from 1.88.0-bookworm to 1.98.0-bookworm ([#123](https://github.com/mewz-project/wasker/pull/123))

## [0.2.3](https://github.com/mewz-project/wasker/compare/v0.2.2...v0.2.3) - 2026-09-03

### Other

- *(deps)* bump log from 0.4.28 to 0.4.29 ([#110](https://github.com/mewz-project/wasker/pull/110))
- *(deps)* bump actions/checkout from 5 to 6 ([#102](https://github.com/mewz-project/wasker/pull/102))
- Upgrade inkwell to 0.10.0 (LLVM22) ([#117](https://github.com/mewz-project/wasker/pull/117))
- Use memmove for Wasm's memory.copy ([#118](https://github.com/mewz-project/wasker/pull/118))

## [0.2.2](https://github.com/mewz-project/wasker/compare/v0.2.1...v0.2.2) - 2026-02-06

### Fixed

- fix environment.import_section_size ([#108](https://github.com/mewz-project/wasker/pull/108))

### Other

- support remained truct float insts ([#115](https://github.com/mewz-project/wasker/pull/115))
- Support truct float insts ([#114](https://github.com/mewz-project/wasker/pull/114))
- Clean up ImportSection handling for unsupported types ([#105](https://github.com/mewz-project/wasker/pull/105))

## [0.2.1](https://github.com/mewz-project/wasker/compare/v0.2.0...v0.2.1) - 2025-11-04

### Fixed

- update i64 insts ([#63](https://github.com/mewz-project/wasker/pull/63))

### Other

- *(deps)* bump clap from 4.5.50 to 4.5.51 ([#95](https://github.com/mewz-project/wasker/pull/95))
- *(deps)* bump log from 0.4.27 to 0.4.28 ([#96](https://github.com/mewz-project/wasker/pull/96))
- Replace all debug!() calls with trace!() ([#93](https://github.com/mewz-project/wasker/pull/93))
- *(deps)* bump actions/checkout from 4 to 5 ([#78](https://github.com/mewz-project/wasker/pull/78))
- *(deps)* bump anyhow from 1.0.98 to 1.0.100 ([#88](https://github.com/mewz-project/wasker/pull/88))
- *(deps)* bump wat from 1.235.0 to 1.240.0 ([#90](https://github.com/mewz-project/wasker/pull/90))
- *(deps)* bump clap from 4.5.41 to 4.5.50 ([#92](https://github.com/mewz-project/wasker/pull/92))
- remove wabt ([#74](https://github.com/mewz-project/wasker/pull/74))
- cleanup dockerfile ([#73](https://github.com/mewz-project/wasker/pull/73))
- update block test ([#67](https://github.com/mewz-project/wasker/pull/67))
- *(deps)* bump clap from 4.5.40 to 4.5.41 ([#71](https://github.com/mewz-project/wasker/pull/71))
- release automation ([#68](https://github.com/mewz-project/wasker/pull/68))
- update branch tests ([#66](https://github.com/mewz-project/wasker/pull/66))
- add i32 testcase ([#65](https://github.com/mewz-project/wasker/pull/65))
- execute testsuite ([#62](https://github.com/mewz-project/wasker/pull/62))
- Bump env_logger from 0.10.2 to 0.11.6 ([#64](https://github.com/mewz-project/wasker/pull/64))
