{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      nixpkgs,
      flake-utils,
      fenix,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
        fenix-pkgs = fenix.packages.${system};

        # Latest nightly with the complete component set for warnings and Miri
        rust-nightly = fenix-pkgs.combine [
          # `avr-none` and `msp430-none-elf` are built with `-Zbuild-std=core`
          fenix-pkgs.complete.toolchain
          fenix-pkgs.targets.riscv32i-unknown-none-elf.latest.rust-std
          # 32-bit target without a hardware divide, for comparing `u128` division codegen
          fenix-pkgs.targets.thumbv6m-none-eabi.latest.rust-std
        ];

        # avr-gcc is the default linker for `avr-none`, and its libgcc gives a size baseline for
        # the division routines
        avrTools = [
          pkgs.pkgsCross.avr.buildPackages.gcc
          pkgs.pkgsCross.avr.buildPackages.binutils
          # cycle-accurate AVR simulator, plus what a host harness linking `libsimavr` needs
          pkgs.simavr
          pkgs.libelf
          pkgs.pkg-config
        ];

        # Uses the crate MSRV with minimal profile
        msrv = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).package.rust-version;
        rust-msrv =
          (fenix-pkgs.toolchainOf {
            channel = msrv;
            sha256 = "sha256-Qxt8XAuaUR2OMdKbN4u8dBJOhSHxS+uS06Wl9+flVEk=";
          }).minimalToolchain;

        commonTools = with pkgs; [
          nixfmt
          just
          ripgrep
          jq
          cargo-sort
          cargo-machete
          cargo-nextest
          cargo-show-asm
          cargo-llvm-cov
        ];

        # NOTE: `packages` is the field for things that just need to be on the `PATH`,
        # `buildInputs` is for libraries that get linked against. There is no `pkg-config` or
        # `hardeningDisable` because nothing in the dependency tree compiles any C.
        mkShell = rust: pkgs.mkShell { packages = [ rust ] ++ commonTools; };
      in
      {
        devShells = {
          default = mkShell rust-pinned;
          msrv = mkShell rust-msrv;
          nightly = mkShell rust-nightly;
          # nightly plus AVR and MSP430 cross tools
          avr = pkgs.mkShell { packages = [ rust-nightly ] ++ commonTools ++ avrTools; };
        };

        # run `nix fmt` to format all nix files
        formatter = pkgs.nixfmt-tree;
      }
    );
}
