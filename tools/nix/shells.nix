# The dev shells: `ci` has what CI runs, `default` adds the git hooks.
{ pkgs }:
let
  baseTools = with pkgs; [
    biome # formats and lints the TypeScript
    cargo
    clippy
    just
    lld # nixpkgs' rustc links wasm32 with lld, not rustup's rust-lld
    nixfmt
    nodejs # npm, and tsc from node_modules
    nushell
    rustc # ships the wasm32-unknown-unknown std
    rustfmt
    treefmt
    wasm-bindgen-cli_0_2_130 # must match the wasm-bindgen pin in components/core/Cargo.toml
  ];
  devTools = with pkgs; [
    cargo-edit # cargo set-version, for just release::bump
    prek
    vendir
  ];
in
{
  ci = pkgs.mkShell { packages = baseTools; };

  default = pkgs.mkShell {
    packages = baseTools ++ devTools;
  };
}
