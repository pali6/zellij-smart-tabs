{
  description = "A Zellij plugin that auto-renames tabs using configurable templates.";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

    crane.url = "github:ipetkov/crane";

    flake-utils.url = "github:numtide/flake-utils";

    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      crane,
      flake-utils,
      rust-overlay,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ (import rust-overlay) ];
        };

        rustWithWasiTarget = pkgs.rust-bin.stable.latest.default.override {
          extensions = [
            "rust-src"
            "rust-std"
            "rust-analyzer"
          ];
          targets = [ "wasm32-wasip1" ];
        };

        # NB: we don't need to overlay our custom toolchain for the *entire*
        # pkgs (which would require rebuilding anything else which uses rust).
        # Instead, we just want to update the scope that crane will use by
        # appending our specific toolchain there.
        craneLib = (crane.mkLib pkgs).overrideToolchain rustWithWasiTarget;

        zellij-smart-tabs = craneLib.buildPackage {
          src = craneLib.cleanCargoSource (craneLib.path ./.);

          cargoExtraArgs = "--target wasm32-wasip1";

          # Tests need the host target (Makefile sets `--target $(host)`);
          # crane already builds with the wasm32 target above, so skip checks
          # here and let `cargo test` run separately in the devShell.
          doCheck = false;
          doNotSign = true;

          buildInputs =
            [
              pkgs.libiconv
            ]
            ++ pkgs.lib.optionals pkgs.stdenv.isDarwin [
            ];
        };
      in
      {
        checks = {
          inherit zellij-smart-tabs;
        };

        packages.default = zellij-smart-tabs;

        devShells.default = craneLib.devShell {
          checks = self.checks.${system};

          packages = with pkgs; [
            rustWithWasiTarget
            clippy
            rustfmt
            pkg-config
            openssl
          ];
        };
      }
    );
}
