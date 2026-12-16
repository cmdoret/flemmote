set positional-arguments
set shell := ["bash", "-cue"]

root_dir := justfile_directory()
wasm := root_dir / "target/wasm32-unknown-unknown/release/tldw_nugget.wasm"
nu_log := root_dir / "tools/nu/log.nu"

# List the recipes
[private]
default:
  @just -f "{{source_file()}}" --list --unsorted

# Run the Rust tests
test *args:
  @"{{nu_log}}" info "Testing rust code..."
  cd "{{root_dir}}" && cargo test "$@"

# Lint the Rust code. tsc checks the TypeScript at build: it needs the WASM bindings.
lint *args:
  @"{{nu_log}}" info "Linting rust code..."
  cd "{{root_dir}}" && cargo clippy --all-targets "$@" -- -D warnings

# Build the WASM core into extension/pkg, and the panel into extension/panel.js
build: npm-ci
  @"{{nu_log}}" info "Building wasm core..."
  cd "{{root_dir}}" && cargo build --release --target wasm32-unknown-unknown
  wasm-bindgen --target web --out-dir "{{root_dir}}/extension/pkg" "{{wasm}}"
  @"{{nu_log}}" info "Building panel..."
  cd "{{root_dir}}" && npx tsc

# Update the Rust and npm dependencies within their version ranges
update:
  @"{{nu_log}}" info "Updating rust and npm dependencies..."
  cd "{{root_dir}}" && cargo update && npm update

# Install the npm dependencies, if the lock changed since
[private]
npm-ci:
  cd "{{root_dir}}" && { [ node_modules/.package-lock.json -nt package-lock.json ] || npm ci; }
