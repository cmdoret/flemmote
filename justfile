set positional-arguments
root_dir := justfile_directory()
nu_log := root_dir / "tools/nu/log.nu"

# Build, test and lint the extension and its WASM core
[group("modules")]
mod extension 'tools/just/extension.just'
# Manage nix outputs
[group("modules")]
mod nix 'tools/just/nix.just'

# List the recipes
[private]
default:
  @just --list --unsorted

# Install git hooks
[group("tooling")]
setup:
  @"{{nu_log}}" info "Setting up git hooks..."
  prek install

# Run tests
[group("tooling")]
test: extension::test

# Lint repo
[group("tooling")]
lint: extension::lint nix::lint

# Build the extension into extension/, to load unpacked
[group("tooling")]
build: extension::build

# Update all lock files
[group("tooling")]
update: extension::update nix::update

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
