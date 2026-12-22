# Example application in Rust

## Build Wasm binary from Rust
```
cd wasker/examples/rust

# Add Wasm target if you haven't done yet
rustup target add wasm32-wasip1

# Build
# Wasm file will be generated at target/wasm32-wasip1/debug/rust.wasm
cargo build --target wasm32-wasip1
```