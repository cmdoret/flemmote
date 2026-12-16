set positional-arguments
set shell := ["bash", "-cue"]

root_dir := justfile_directory()
ext_dir := root_dir / "components/extension"
nu_log := root_dir / "tools/nu/log.nu"

# List the recipes
[private]
default:
  @just -f "{{source_file()}}" --list --unsorted

# Build the panel into src/panel.js. tsc checks it against the bindings: rust::build first.
build: npm-ci
  @"{{nu_log}}" info "Building panel..."
  cd "{{ext_dir}}" && npx tsc

# Update the npm dependencies within their version ranges
update:
  @"{{nu_log}}" info "Updating npm dependencies..."
  cd "{{ext_dir}}" && npm update

# Install the npm dependencies, if the lock changed since
[private]
npm-ci:
  cd "{{ext_dir}}" && { [ node_modules/.package-lock.json -nt package-lock.json ] || npm ci; }
