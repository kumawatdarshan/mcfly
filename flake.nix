{
  description = "mcfly - intelligent shell history search";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = {
    self,
    nixpkgs,
  }: let
    systems = nixpkgs.lib.systems.flakeExposed;
    forEachSystem = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    cargoToml = builtins.fromTOML (builtins.readFile ./Cargo.toml);
  in {
    packages = forEachSystem (pkgs: {
      default = pkgs.rustPlatform.buildRustPackage {
        pname = cargoToml.package.name;
        inherit (cargoToml.package) version;

        # src/init.rs embeds the shell scripts at compile time.
        src = pkgs.lib.fileset.toSource {
          root = ./.;
          fileset = pkgs.lib.fileset.unions [
            ./Cargo.toml
            ./Cargo.lock
            ./src
            ./mcfly.bash
            ./mcfly.zsh
            ./mcfly.fish
            ./mcfly.ps1
          ];
        };

        cargoLock.lockFile = ./Cargo.lock;
        buildInputs = [pkgs.sqlite];
      };
    });

    devShells = forEachSystem (pkgs: {
      default = pkgs.mkShell {
        packages = [pkgs.cargo pkgs.rustc pkgs.rustfmt];
      };
    });
  };
}
