# SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Development shell and package. flake.lock pins nixpkgs, and with it the
# release toolchain (Standard §24.2, §25.1).
{
  description = "Rendezvous: join the running mpv or launch one";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs =
    { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
    in
    {
      # Development builds use the working tree. The recipe is nix/package.nix,
      # not packaging/ (export-ignore, so absent from a `github:` input);
      # packaging/default.nix builds the release tarball with the same recipe.
      packages = forAllSystems (system: {
        default = nixpkgs.legacyPackages.${system}.callPackage ./nix/package.nix {
          version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).package.version;
          source = nixpkgs.lib.cleanSourceWith {
            src = ./.;
            filter =
              path: type:
              !(builtins.elem (baseNameOf path) [
                "target"
                "result"
                "PRD.md"
                "PLAN.md"
                "TODO.md"
              ]);
          };
        };
      });

      # mpv without Python for minimal images (R-407); see the file's header.
      overlays.mpv-without-python = import ./nix/mpv-without-python.nix;

      checks = forAllSystems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
          minimal = pkgs.appendOverlays [ self.overlays.mpv-without-python ];
          closure = pkgs.closureInfo { rootPaths = [ minimal.mpv ]; };
        in
        {
          package = self.packages.${system}.default;
          # Builds mpv from source: run by the `minimal-mpv` CI workflow only
          # when the overlay or the nixpkgs pin changes.
          mpv-without-python = pkgs.runCommand "mpv-without-python-check" { } ''
            if grep -E -- '-python3-[0-9]|-yt-dlp-' ${closure}/store-paths; then
              echo "Python is back in mpv's closure (above)" >&2
              exit 1
            fi
            grep -q 'exec rendezvous' ${minimal.mpv.unwrapped}/bin/umpv
            touch "$out"
          '';
        }
      );

      devShells = forAllSystems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
        in
        {
          default = pkgs.mkShell {
            packages = [
              pkgs.cargo
              pkgs.rustc
              pkgs.clippy
              pkgs.rustfmt
              pkgs.rust-analyzer
              pkgs.cargo-audit
              pkgs.cargo-deny
              pkgs.reuse
              pkgs.mpv
              pkgs.desktop-file-utils
              pkgs.cargo-cyclonedx
              pkgs.hyperfine
              pkgs.time
              pkgs.texinfo
              pkgs.gh
              pkgs.jaq
              pkgs.shellcheck
              pkgs.git
              pkgs.nixfmt
            ];
          };
        }
      );

      formatter = forAllSystems (system: nixpkgs.legacyPackages.${system}.nixfmt);
    };
}
