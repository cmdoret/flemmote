# Contributing

## Setup

Set up [Nix](https://nixos.org/download) and [direnv](https://direnv.net) for your shell:

```sh
git clone https://github.com/cmdoret/flemmote && cd flemmote
direnv allow   # or: nix develop
just setup     # git hooks, agent skills
```

The Nix dev shell has the whole toolchain: Rust with the wasm32 target, `wasm-bindgen-cli`, Node and just.
Without Nix, install these yourself, with `wasm-bindgen-cli` at the version pinned in `components/core/Cargo.toml`.

## Tasks

We use just as a task runner:

| | |
|---|---|
| `just test` | cargo test |
| `just lint` | clippy, biome, `nix flake check` |
| `just format` | rustfmt, biome, nixfmt |
| `just build` | Builds all rust packages, and the extension|
| `just rust::run <url>` | the CLI |
| `just update` | Cargo, npm and flake locks |
| `just` | show every recipe |

The git hooks format and lint on commit. CI runs the same recipes in the `ci` dev shell.

`tsc` type-checks the panel against the WASM bindings, so `just build` type-checks the TypeScript, not `just lint`.

## Release

```sh
just release::bump minor   # or patch, major, x.y.z: commits the crates' and the extension's version, tags it
git push --follow-tags
```

Then publish a GitHub release of the tag. CI builds `flem` on each machine, zips the extension, and uploads them.

## Code

See [architecture](architecture.md).
