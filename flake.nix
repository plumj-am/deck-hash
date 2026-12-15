{
  description = "deck-hash: a silly 52!-state hashing algorithm powered by a virtual deck of cards";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    {
      self,
      nixpkgs,
    }:
    let
      inherit (nixpkgs.lib.attrsets) genAttrs;
      inherit (nixpkgs.lib.meta) getExe';

      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];
      forAllSystems = f: genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      packages = forAllSystems (
        pkgs:
        let
          deck-hash = pkgs.rustPlatform.buildRustPackage {
            pname = "deck-hash";
            version = "0.1.0";
            src = self;

            cargoLock.lockFile = ./Cargo.lock;

            meta = {
              description = "A silly 52!-state hashing algorithm powered by a virtual deck of cards";
              mainProgram = "deck-hash";
            };
          };
        in
        {
          inherit deck-hash;
          default = deck-hash;
        }
      );

      apps = forAllSystems (pkgs: {
        default = {
          type = "app";
          program = "${getExe' self.packages.${pkgs.stdenv.hostPlatform.system}.default "deck-hash"}";
        };
      });

      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          packages = [
            pkgs.cargo
            pkgs.clippy
            pkgs.rust-analyzer
            pkgs.rustc
            pkgs.rustfmt
          ];

          RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
        };
      });
    };
}
