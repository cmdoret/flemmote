set positional-arguments
set shell := ["bash", "-cue"]

root_dir := justfile_directory()
nu_log := root_dir / "tools/nu/log.nu"
vendir_cfg := root_dir / "tools/vendir/vendir.yml"
vendir_lock := root_dir / "tools/vendir/vendir.lock.yml"

# List the recipes
[private]
default:
  @just -f "{{source_file()}}" --list --unsorted

# Sync agent skills into .agents/, at the locked versions if locked
sync: && link
  #!/usr/bin/env bash
  set -euo pipefail
  cd "{{root_dir}}"
  locked=$([ -f "{{vendir_lock}}" ] && echo --locked || true)
  "{{nu_log}}" info "Syncing agent skills..."
  vendir sync $locked --file "{{vendir_cfg}}" --lock-file "{{vendir_lock}}"

# Update agent skills to their latest versions, and their lock
update: && link
  @"{{nu_log}}" info "Updating agent skills..."
  cd "{{root_dir}}" && vendir sync --file "{{vendir_cfg}}" --lock-file "{{vendir_lock}}"

# Link CLAUDE.md and each skill into .claude/skills, where Claude Code finds them
[private]
link:
  #!/usr/bin/env bash
  set -euo pipefail
  shopt -s nullglob
  cd "{{root_dir}}"
  ln -sfn AGENTS.md CLAUDE.md
  mkdir -p .claude/skills
  # Only links are replaced: skills of your own in .claude/skills stay.
  find .claude/skills -maxdepth 1 -type l -delete
  for skill in .agents/skills/*/*/SKILL.md; do
    dir=$(dirname "$skill")
    ln -s "../../$dir" ".claude/skills/$(basename "$dir")"
  done
