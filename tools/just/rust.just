set positional-arguments
set shell := ["bash", "-cue"]

root_dir := justfile_directory()
core_dir := root_dir / "components/core"
wasm := core_dir / "target/wasm32-unknown-unknown/release/tldw_nugget.wasm"
nu_log := root_dir / "tools/nu/log.nu"

# List the recipes
[private]
default:
  @just -f "{{source_file()}}" --list --unsorted

# Run the tests
test *args:
  @"{{nu_log}}" info "Testing rust code..."
  cd "{{core_dir}}" && cargo test "$@"

# Lint the code
lint *args:
  @"{{nu_log}}" info "Linting rust code..."
  cd "{{core_dir}}" && cargo clippy --all-targets "$@" -- -D warnings

# Build the WASM core and its bindings into the extension's src/pkg
build:
  @"{{nu_log}}" info "Building wasm core..."
  cd "{{core_dir}}" && cargo build --release --target wasm32-unknown-unknown
  wasm-bindgen --target web --out-dir "{{root_dir}}/components/extension/src/pkg" "{{wasm}}"

# Update the dependencies within their version ranges
update:
  @"{{nu_log}}" info "Updating rust dependencies..."
  cd "{{core_dir}}" && cargo update
