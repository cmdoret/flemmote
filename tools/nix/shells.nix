# The dev shells: `ci` has what CI runs, `default` adds the git hooks, and `cuda` adds CUDA to build
# the CLI for NVIDIA GPUs.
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
    zip # the extension, for just release::upload-extension
  ];
  devTools = with pkgs; [
    cargo-edit # cargo set-version, for just release::bump
    prek
    vendir
  ];

  # Pinned to the newest CUDA that cudarc (through candle) supports: it refuses newer ones.
  cudaPackages =
    (import pkgs.path {
      inherit (pkgs.stdenv.hostPlatform) system;
      config.allowUnfree = true;
    }).cudaPackages_13_4;
in
{
  ci = pkgs.mkShell { packages = baseTools; };

  default = pkgs.mkShell {
    packages = baseTools ++ devTools;
  };
}
// pkgs.lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {

  cuda = pkgs.mkShell {
    packages = baseTools ++ devTools ++ [ cudaPackages.cudatoolkit ];
    CUDA_HOME = cudaPackages.cudatoolkit; # cudarc links the CUDA libraries from there
    NVCC_CCBIN = "${cudaPackages.backendStdenv.cc}/bin"; # a gcc that nvcc supports
    LD_LIBRARY_PATH = "${pkgs.addDriverRunpath.driverLink}/lib"; # the driver's libcuda, for cargo run
    # Built binaries look for the driver's libcuda before the toolkit's stub, also outside this shell.
    RUSTFLAGS = "-C link-arg=-Wl,-rpath,${pkgs.addDriverRunpath.driverLink}/lib";
  };
}
