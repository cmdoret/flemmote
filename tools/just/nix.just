set positional-arguments
set shell := ["bash", "-cue"]

root_dir := justfile_directory()
nu_log := root_dir / "tools/nu/log.nu"

# List the recipes
[private]
default:
  @just -f "{{source_file()}}" --list --unsorted

# Check the flake: its outputs evaluate
lint *args:
  @"{{nu_log}}" info "Linting nix flake..."
  nix flake check "$@" "{{root_dir}}"

# Update flake lock
update *args:
  @"{{nu_log}}" info "Updating nix lock..."
  nix flake update "$@" --flake "{{root_dir}}"

# Exec cmd in shell
[no-cd]
develop shell="default" +cmd=env("SHELL", "bash"):
  nix develop \
    "{{root_dir}}#{{shell}}" \
    --command {{cmd}}

# Start an Nix interpreter with loaded flake.
[no-cd]
repl *args:
  nix repl "$@" "{{root_dir}}"
