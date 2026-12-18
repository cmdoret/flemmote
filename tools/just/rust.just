set positional-arguments
set shell := ["bash", "-cue"]

root_dir := justfile_directory()
wasm := env("CARGO_TARGET_DIR", root_dir / "target") / "wasm32-unknown-unknown/wasm/tldw_nugget.wasm"
nu_log := root_dir / "tools/nu/log.nu"

# List the recipes
[private]
default:
  @just -f "{{source_file()}}" --list --unsorted

# Run the tests
test *args:
  @"{{nu_log}}" info "Testing rust code..."
  cd "{{root_dir}}" && cargo test --workspace "$@"

# Lint the code
lint *args:
  @"{{nu_log}}" info "Linting rust code..."
  cd "{{root_dir}}" && cargo clippy --workspace --all-targets "$@" -- -D warnings

# Build the WASM core and its bindings into .output/extension/pkg
build:
  @"{{nu_log}}" info "Building wasm core..."
  cd "{{root_dir}}" && cargo build -p tldw-nugget --profile wasm --target wasm32-unknown-unknown
  wasm-bindgen --target web --out-dir "{{root_dir}}/.output/extension/pkg" "{{wasm}}"

# Write a note for a YouTube video with the CLI: `just rust::run <url>`
run *args:
  cd "{{root_dir}}" && cargo run --release -p tldw-nugget-cli -- "$@"

# Update the dependencies within their version ranges
update:
  @"{{nu_log}}" info "Updating rust dependencies..."
  cd "{{root_dir}}" && cargo update
