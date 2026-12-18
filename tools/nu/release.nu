#!/usr/bin/env -S nu --stdin

use lib/log.nu *

# Sets the version of a crate in the workspace from a semver string or bump type.
export def "main update-version" [
  bump: string # version bump, e.g. 1.4.0 or bump (major|minor|patch)
  manifest: string # The crate's Cargo.toml
  --dry-run # Print the version it would set, and set nothing
] {
  let package = (open $manifest | get package)
  let old = ($package.version | into semver)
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

  # cargo-edit: updates Cargo.lock too.
  cargo set-version --package $package.name ($new | into string)
}

# Release helper commands.
#
# Run `release.nu <subcommand> --help` for details on each subcommand.
def main [] {}
