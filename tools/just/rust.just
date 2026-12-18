set positional-arguments
set shell := ["bash", "-cue"]

root_dir := justfile_directory()
out_dir := root_dir / ".output"
wasm := env("CARGO_TARGET_DIR", root_dir / "target") / "wasm32-unknown-unknown/wasm/flemmote.wasm"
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

# Build rust packages and extension 
build:
  #!/usr/bin/env nu
  cd "{{root_dir}}"
  source {{nu_log}}
  
  log info "Building wasm core... "
  ^cargo build -p flemmote --profile wasm --target wasm32-unknown-unknown --target-dir "{{out_dir}}/core"

  log info "Building wasm bindings..."
  ^wasm-bindgen --target web --out-dir "{{out_dir}}/extension/pkg" "{{wasm}}"

  log info "Building cli..."
  ^cargo build -p flemmote-cli --release --target-dir "{{out_dir}}/cli"
  {
    core: "{{out_dir}}/core",
    wasm: "{{out_dir}}/extension/pkg",
    cli:  "{{out_dir}}/cli"
  }
  | record each {|k, v| {$k: ($v | path relative-to "{{root_dir}}" )}}
  | print

# Write a note for a YouTube video with the CLI: `just rust::run <url>`
run *args:
  cd "{{root_dir}}" && cargo run --release -p flemmote-cli -- "$@"

# Update the dependencies within their version ranges
update:
  @"{{nu_log}}" info "Updating rust dependencies..."
  cd "{{root_dir}}" && cargo update
