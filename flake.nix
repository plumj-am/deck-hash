{
  description = "deck-hash: a silly 52!-state hashing algorithm powered by a virtual deck of cards";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      fenix,
    }:
    let
      inherit (nixpkgs.lib.attrsets) genAttrs;
      inherit (nixpkgs.lib.meta) getExe';

      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];
      forAllSystems =
        f:
        genAttrs systems (
          system:
          let
            pkgs = nixpkgs.legacyPackages.${system};
            fenixPkgs = fenix.packages.${system};
            buildToolchain = fenixPkgs.minimal.toolchain;
            rustPlatform = pkgs.makeRustPlatform {
              cargo = buildToolchain;
              rustc = buildToolchain;
            };
          in
          f {
            inherit pkgs fenixPkgs rustPlatform;
          }
        );
    in
    {
      packages = forAllSystems (
        { rustPlatform, ... }:
        let
          deck-hash = rustPlatform.buildRustPackage {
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

      apps = forAllSystems (
        { pkgs, ... }:
        {
          default = {
            type = "app";
            program = "${getExe' self.packages.${pkgs.stdenv.hostPlatform.system}.default "deck-hash"}";
          };
        }
      );

      devShells = forAllSystems (
        { pkgs, fenixPkgs, ... }:
        {
          default = pkgs.mkShell {
            packages = [
              (fenixPkgs.complete.withComponents [
                "cargo"
                "clippy"
                "rust-src"
                "rustc"
                "rustfmt"
              ])
              fenixPkgs.rust-analyzer
            ];
          };
        }
      );
    };
}
