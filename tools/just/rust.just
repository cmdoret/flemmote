set positional-arguments
set shell := ["bash", "-cue"]

root_dir := justfile_directory()
out_dir := root_dir / ".output"
target_dir := env("CARGO_TARGET_DIR", out_dir / "target")
wasm := target_dir / "wasm32-unknown-unknown/wasm/flemmote.wasm"
nu_log := root_dir / "tools/nu/log.nu"

# List the recipes
[private]
default:
  @just -f "{{source_file()}}" --list --unsorted

# Run the tests
test *args:
  @"{{nu_log}}" info "Testing rust code..."
  @cd "{{root_dir}}" && cargo test --workspace "$@"

# Lint the code
lint *args:
  @"{{nu_log}}" info "Linting rust code..."
  @cd "{{root_dir}}" && cargo clippy --workspace --all-targets "$@" -- -D warnings

# Build the WASM core and its bindings
wasm:
  #!/usr/bin/env nu
  cd "{{root_dir}}"
  source {{nu_log}}

  log info "Building wasm core... "
  ^cargo build -p flemmote --profile wasm --target wasm32-unknown-unknown

  log info "Building wasm bindings..."
  ^wasm-bindgen --target web --out-dir "{{out_dir}}/extension/pkg" "{{wasm}}"

# Build the WASM core, its bindings and the CLI
build: wasm
  #!/usr/bin/env nu
  cd "{{root_dir}}"
  source {{nu_log}}

  log info "Building cli..."
  ^cargo build -p flemmote-cli
  {
    core: "{{wasm}}",
    wasm: "{{out_dir}}/extension/pkg",
    cli: "{{target_dir}}/debug/flem"
  }
  | record each {|k, v| {$k: ($v | path relative-to "{{root_dir}}" )}}
  | print

# Run the CLI
run *args:
  cd "{{root_dir}}" && cargo run --release -p flemmote-cli -- "$@"

# Update the dependencies within their version ranges
update:
  @"{{nu_log}}" info "Updating rust dependencies..."
  @cd "{{root_dir}}" && cargo update
