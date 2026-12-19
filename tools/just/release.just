set positional-arguments
set shell := ["bash", "-cue"]

root_dir := justfile_directory()
out_dir := root_dir / ".output/release"
target_dir := env("CARGO_TARGET_DIR", root_dir / ".output/target")
nu_log := root_dir / "tools/nu/log.nu"
nu_cmd := root_dir / "tools/nu/release.nu"
cargo := root_dir / "Cargo.toml"
ext_manifest := root_dir / "components/extension/src/manifest.json"
zip := out_dir / "flemmote-extension.zip"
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

  new=$("{{nu_cmd}}" update-version --dry-run "$1" "{{cargo}}" "{{ext_manifest}}")
  if git rev-parse -q --verify "refs/tags/v${new}" >/dev/null; then
    "{{nu_log}}" err "Tag v${new} exists already"
    exit 1
  fi

  "{{nu_cmd}}" update-version "${new}" "{{cargo}}" "{{ext_manifest}}"
  git commit -m "chore: bump v${new}" -- "{{cargo}}" "{{root_dir}}/Cargo.lock" "{{ext_manifest}}"
  git tag -a "v${new}" -m "v${new}"
  "{{nu_log}}" info "Tagged v${new}: git push --follow-tags, then publish its release"

# Fails if the crates' or the extension's version differs from tag.
check-version tag:
  @"{{nu_cmd}}" check-version "$1" "{{cargo}}" "{{ext_manifest}}"

# Upload binary to target GitHub release (needs gh auth)
upload tag: (check-version tag) build
  @"{{nu_log}}" info "Uploading {{bin}} to release {{tag}}..."
  gh release upload "$1" "{{out_dir}}/{{bin}}" --clobber

# Build the extension and zip it.
extension:
  just -f "{{root_dir}}/justfile" rust::wasm ts::build
  mkdir -p "{{out_dir}}" && rm -f "{{zip}}"
  cd "{{root_dir}}/.output/extension" && zip -qr "{{zip}}" . -x '*.d.ts'
  @"{{nu_log}}" info "Release ready: {{zip}}"

# Upload the extension to target GitHub release (needs gh auth)
upload-extension tag: (check-version tag) extension
  @"{{nu_log}}" info "Uploading the extension to release {{tag}}..."
  gh release upload "$1" "{{zip}}" --clobber
