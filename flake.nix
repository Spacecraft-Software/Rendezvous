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
      # Development builds use the working tree; packaging/default.nix on its
      # own builds the release tarball.
      packages = forAllSystems (system: {
        default = nixpkgs.legacyPackages.${system}.callPackage ./packaging/default.nix {
          localSrc = nixpkgs.lib.cleanSourceWith {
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

      checks = forAllSystems (system: {
        package = self.packages.${system}.default;
      });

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
