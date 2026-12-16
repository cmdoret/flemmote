{
  description = "tldw-nugget: minimal, timestamped notes from YouTube videos";

  inputs.nixpkgs.url = "github:nixos/nixpkgs/nixos-26.11";

  # The outputs: their recipes are in ./tools/nix.
  outputs =
    { nixpkgs, ... }:
    let
      forAllSystems = nixpkgs.lib.genAttrs [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];
    in
    {
      devShells = forAllSystems (
        system: import ./tools/nix/shells.nix { pkgs = nixpkgs.legacyPackages.${system}; }
      );
    };
}
