set positional-arguments
set shell := ["bash", "-cue"]

root_dir := justfile_directory()
ext_dir := root_dir / "components/extension"
out_dir := root_dir / ".output/extension"
nu_log := root_dir / "tools/nu/log.nu"
biome_config := root_dir / "tools/configs/biome.json"

# List the recipes
[private]
default:
  @just -f "{{source_file()}}" --list --unsorted

# Lint the code
lint *args:
  @"{{nu_log}}" info "Linting typescript code..."
  @biome lint --config-path "{{biome_config}}" --error-on-warnings "$@" "{{ext_dir}}/src"

# Build the extension. tsc checks it against the bindings: rust::build first.
build: npm-ci
  #!/usr/bin/env nu
  source {{nu_log}}
  cd "{{ext_dir}}"

  log info "Building panel..."
  (
    ^npx tsc;
    glob 'src/{manifest.json,panel.html,background.js}' 
    | each { cp $in "{{out_dir}}/" };
    mkdir "{{out_dir}}/icons";
    glob "{{root_dir}}/docs/assets/icons/icon-{16,32,48,128}.png"
    | each { cp $in "{{out_dir}}/icons/" }
  )

  {extension: ("{{out_dir}}" | path relative-to {{root_dir}})} | print

# Update the npm dependencies within their version ranges
update:
  @"{{nu_log}}" info "Updating npm dependencies..."
  cd "{{ext_dir}}" && npm update

# Install the npm dependencies, if the lock changed since
[private]
npm-ci:
  @cd "{{ext_dir}}" && { [ node_modules/.package-lock.json -nt package-lock.json ] || npm ci; }
