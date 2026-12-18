set positional-arguments
set shell := ["bash", "-cue"]

root_dir := justfile_directory()
out_dir := root_dir / ".output/release"
target_dir := env("CARGO_TARGET_DIR", root_dir / ".output/target")
nu_log := root_dir / "tools/nu/log.nu"
nu_cmd := root_dir / "tools/nu/release.nu"
manifest := root_dir / "components/cli/Cargo.toml"
# This machine's binary: flem-linux-x86_64, flem-macos-aarch64...
bin := "flem-" + os() + "-" + arch()

# List recipes
[private]
default:
  @just -f "{{source_file()}}" --list --unsorted

# Build the release binary.
build:
  @"{{nu_log}}" info "Building {{bin}}..."
  cd "{{root_dir}}" && cargo build --release --locked -p flemmote-cli
  mkdir -p "{{out_dir}}" && cp "{{target_dir}}/release/flem" "{{out_dir}}/{{bin}}"
  @"{{nu_log}}" info "Release ready: {{out_dir}}/{{bin}}"

# Bump version, commit and tag it v<version>
bump version:
  #!/usr/bin/env bash
  set -euo pipefail

  new=$("{{nu_cmd}}" update-version --dry-run "$1" "{{manifest}}")
  if git rev-parse -q --verify "refs/tags/v${new}" >/dev/null; then
    "{{nu_log}}" err "Tag v${new} exists already"
    exit 1
  fi

  "{{nu_cmd}}" update-version "${new}" "{{manifest}}"
  git commit -m "chore: bump v${new}" -- "{{manifest}}" "{{root_dir}}/Cargo.lock"
  git tag -a "v${new}" -m "v${new}"
  "{{nu_log}}" info "Tagged v${new}: git push --follow-tags, then publish its release"

# Fails if the CLI's version differs from tag.
check-version tag:
  @version=$(cd "{{root_dir}}" && cargo pkgid -p flemmote-cli); version=${version##*@}; \
    [ "${1#v}" = "$version" ] && \
    { "{{nu_log}}" info "Tag $1 == version $version"; } || \
    { "{{nu_log}}" err "Tag $1 != version $version: bump it with just release::bump"; exit 1; }

# Upload binary to target GitHub release (needs gh auth)
upload tag: (check-version tag) build
  @"{{nu_log}}" info "Uploading {{bin}} to release {{tag}}..."
  gh release upload "$1" "{{out_dir}}/{{bin}}" --clobber
