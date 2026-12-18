set positional-arguments
root_dir := justfile_directory()
nu_log := root_dir / "tools/nu/log.nu"

# Manage the WASM core: components/core
[group("modules")]
mod rust 'tools/just/rust.just'
# Manage the extension: components/extension
[group("modules")]
mod ts 'tools/just/ts.just'
# Manage nix outputs
[group("modules")]
mod nix 'tools/just/nix.just'
# Manage release binaries
[group("modules")]
mod release 'tools/just/release.just'
# Manage agent guidelines and skills
[group("modules")]
mod agents 'tools/just/agents.just'

# List the recipes
[private]
default:
  @just --list --unsorted

# Install git hooks and sync the agent skills
[group("tooling")]
setup: && agents::sync
  @"{{nu_log}}" info "Setting up git hooks..."
  prek install

# Run tests
[group("tooling")]
test: rust::test

# Lint repo
[group("tooling")]
lint: rust::lint ts::lint nix::lint

# Build the extension into .output/extension, to load unpacked
[group("tooling")]
build: rust::build ts::build

# Update all lock files
[group("tooling")]
update: rust::update ts::update nix::update

# Format repo
[group("tooling")]
format *args:
  @"{{nu_log}}" info "Formatting repository tree..."
  treefmt --config-file "{{root_dir}}/tools/configs/treefmt.toml" --tree-root "{{root_dir}}" "$@"

# Fail on unformatted files, formatting them
[private]
check-format *args:
  @just format --fail-on-change --no-cache "$@" || \
    { "{{nu_log}}" err "Unformatted files: run 'just format' locally."; exit 1; }
