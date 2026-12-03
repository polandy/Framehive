# SPDX-FileCopyrightText: 2026 Framehive contributors
# SPDX-License-Identifier: GPL-3.0-or-later

# The toolchain comes from rust-toolchain.toml, so shell, build and CI use the same compiler.
{
  description = "Framehive – modular photo library";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    { nixpkgs, rust-overlay, ... }:
    let
      toolchain = pkgs: pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];
      forEachSystem =
        function:
        nixpkgs.lib.genAttrs systems (
          system:
          function (
            import nixpkgs {
              inherit system;
              overlays = [ rust-overlay.overlays.default ];
            }
          )
        );
      # nixpkgs' LibRaw lacks zlib, libjpeg (deflate, lossy DNG) and OpenMP on macOS (ADR 0028 §2).
      libraw =
        pkgs:
        pkgs.libraw.overrideAttrs (old: {
          buildInputs = (old.buildInputs or [ ]) ++ [
            pkgs.zlib
            pkgs.libjpeg
          ];
          propagatedBuildInputs =
            (old.propagatedBuildInputs or [ ])
            ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isDarwin [ pkgs.llvmPackages.openmp ];
        });
      # `disk:` reads take the PTP chunked path (ADR 0034 §3); `vusb` is seen only via IOLIBS.
      libgphoto2 =
        pkgs:
        pkgs.libgphoto2.overrideAttrs (old: {
          patches = (old.patches or [ ]) ++ [
            ./nix/patches/libgphoto2-directory-read-file.patch
            ./nix/patches/libgphoto2-vusb-partial-object.patch
            ./nix/patches/libgphoto2-vusb-claim.patch
            ./nix/patches/libgphoto2-vusb-unplug.patch
            ./nix/patches/libgphoto2-vusb-locked.patch
            ./nix/patches/libgphoto2-vusb-connected.patch
          ];
          configureFlags = (old.configureFlags or [ ]) ++ [ "--enable-vusb" ];
          postInstall = (old.postInstall or "") + ''
            mkdir -p $out/lib/libgphoto2_port/vusb
            mv $out/lib/libgphoto2_port/*/vusb.* $out/lib/libgphoto2_port/vusb/
          '';
        });
      # Only manifests, sources and the docs/ and specs/ Markdown the tests read rebuild it.
      framehive =
        pkgs:
        let
          inherit (pkgs) lib;
          rustPlatform = pkgs.makeRustPlatform {
            cargo = toolchain pkgs;
            rustc = toolchain pkgs;
          };
          markdown = lib.fileset.fileFilter (file: file.hasExt "md") ./.;
        in
        rustPlatform.buildRustPackage {
          pname = "framehive";
          version = (lib.importTOML ./Cargo.toml).workspace.package.version;
          src = lib.fileset.toSource {
            root = ./.;
            fileset = lib.fileset.unions [
              (lib.fileset.difference (lib.fileset.unions [
                ./Cargo.toml
                ./Cargo.lock
                ./.cargo
                ./apps
                ./crates
                ./modules
                ./xtask
              ]) markdown)
              (lib.fileset.intersection markdown ./docs)
              (lib.fileset.intersection markdown ./specs)
            ];
          };
          cargoLock.lockFile = ./Cargo.lock;
          cargoBuildFlags = [
            "-p"
            "framehive-cli"
          ];
          cargoTestFlags = [
            "-p"
            "framehive-cli"
          ];
          # `framehive import camera:` reads cameras through adapter-gphoto2 (ADR 0034).
          buildInputs = [ (libgphoto2 pkgs) ];
          # The CLI tests load libgphoto2's port drivers from here (apps/cli/tests/import_camera.rs).
          FRAMEHIVE_TEST_IOLIBS = "${libgphoto2 pkgs}/lib/libgphoto2_port";
          meta = {
            description = "Modular photo library: imports photos and videos from the command line";
            license = lib.licenses.gpl3Plus;
            mainProgram = "framehive";
          };
        };
    in
    {
      devShells = forEachSystem (pkgs: {
        default = pkgs.mkShell {
          # Otherwise binaries get the runpath $PWD/outputs/out/lib, which breaks reproducibility.
          NIX_NO_SELF_RPATH = true;
          FRAMEHIVE_TEST_IOLIBS = "${libgphoto2 pkgs}/lib/libgphoto2_port";
          buildInputs = [
            (libraw pkgs)
            (libgphoto2 pkgs)
          ];
          packages = [
            (toolchain pkgs)
            pkgs.actionlint
            pkgs.b3sum
            pkgs.cargo-deny
            pkgs.cargo-nextest
            pkgs.cargo-public-api
            pkgs.curl
            # adapter-xmp's round trips read and write sidecars with it (CORE-009, D25).
            pkgs.exiftool
            pkgs.gh
            pkgs.gnutar
            pkgs.reuse
            pkgs.zizmor
            pkgs.zstd
          ];
        };
        # cargo-fuzz needs unstable sanitizer and coverage flags, hence a dated nightly (ADR 0037 §3).
        fuzz = pkgs.mkShell {
          packages = [
            pkgs.rust-bin.nightly."2026-10-15".minimal
            pkgs.cargo-fuzz
          ];
        };
      });

      packages = forEachSystem (pkgs: {
        default = framehive pkgs;
      });

      apps = forEachSystem (pkgs: {
        default = {
          type = "app";
          program = "${framehive pkgs}/bin/framehive";
        };
      });

      formatter = forEachSystem (pkgs: pkgs.nixfmt-rfc-style);
    };
}
