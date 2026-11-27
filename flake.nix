{
  description = "Karukan Japanese input method";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = {
    self,
    nixpkgs,
  }: let
    forAllSystems = nixpkgs.lib.genAttrs ["x86_64-linux" "aarch64-linux"];
  in {
    packages = forAllSystems (system: let
      pkgs = nixpkgs.legacyPackages.${system};
      fcitx5-karukan = pkgs.callPackage ./package.nix {src = self;};
    in {
      inherit fcitx5-karukan;
      default = fcitx5-karukan;
    });

    devShells = forAllSystems (system: let
      pkgs = nixpkgs.legacyPackages.${system};
    in {
      default = pkgs.mkShell {
        inputsFrom = [self.packages.${system}.fcitx5-karukan];
        packages = [pkgs.rustfmt pkgs.clippy];
      };
    });
  };
}
