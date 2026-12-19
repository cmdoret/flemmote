#!/usr/bin/env -S nu --stdin

use lib/log.nu *

# Sets the version of the workspace and the extension from a semver string or bump type.
export def "main update-version" [
  bump: string # version bump, e.g. 1.4.0 or bump (major|minor|patch)
  cargo: string # The workspace's Cargo.toml
  extension: string # The extension's manifest.json
  --dry-run # Print the version it would set, and set nothing
] {
  let old = (open $cargo | get workspace.package.version | into semver)
  let new = if $bump in [major minor patch] {
    $old | semver bump $bump
  } else {
    try { $bump | str replace --regex '^v' '' | into semver } catch {
      log error $"Not a bump: ($bump), want semver, or major|minor|patch"
      exit 1
    }
  }

  if $new <= $old {
    log error $"Version ($new | into string) isn't after ($old | into string)"
    exit 1
  }

  if $dry_run {
    print ($new | into string)
    return
  }

  # cargo-edit: sets workspace.package.version, and updates Cargo.lock.
  cargo set-version --workspace --manifest-path $cargo ($new | into string)
  # As text, to keep the file's formatting.
  open --raw $extension
  | str replace --regex '"version": "[^"]*"' $'"version": "($new | into string)"'
  | save --force $extension
}

# Fails if the workspace's or the extension's version differs from the tag.
export def "main check-version" [
  tag: string # e.g. v1.4.0
  cargo: string # The workspace's Cargo.toml
  extension: string # The extension's manifest.json
] {
  let want = ($tag | str replace --regex '^v' '')
  let versions = [
    [file version];
    [$cargo (open $cargo | get workspace.package.version)]
    [$extension (open $extension | get version)]
  ]
  let wrong = ($versions | where version != $want)
  for it in $wrong {
    log error $"Tag ($tag) != ($it.version) in ($it.file): bump it with just release::bump"
  }
  if ($wrong | is-not-empty) { exit 1 }
  log info $"Tag ($tag) == version ($want)"
}

# Release helper commands.
#
# Run `release.nu <subcommand> --help` for details on each subcommand.
def main [] {}
