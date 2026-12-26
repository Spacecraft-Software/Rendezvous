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

      # umpv becomes Rendezvous (R-407); see the file's header.
      overlays.umpv-rendezvous = import ./nix/umpv-rendezvous.nix;

      checks = forAllSystems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
          swapped = pkgs.appendOverlays [ self.overlays.umpv-rendezvous ];
        in
        {
          package = self.packages.${system}.default;
          # Fetches mpv's closure from the binary cache, so the
          # `umpv-rendezvous` workflow runs it only when the overlay, the
          # shim or the nixpkgs pin changes.
          umpv-rendezvous =
            assert pkgs.lib.assertMsg (
              swapped.mpv-unwrapped.drvPath == pkgs.mpv-unwrapped.drvPath
            ) "the overlay must not rebuild mpv-unwrapped";
            pkgs.runCommand "umpv-rendezvous-check" { } ''
              umpv=${swapped.mpv}/bin/umpv
              head -1 "$umpv" | grep -qx '#!/bin/sh' || { echo "umpv is not the shim" >&2; exit 1; }
              grep -q 'exec rendezvous' "$umpv"
              ! grep -q '@mpv@' "$umpv" || { echo "@mpv@ was not substituted" >&2; exit 1; }
              # A stand-in rendezvous records what umpv hands it.
              mkdir bin
              cat > bin/rendezvous <<'FAKE'
              #!${pkgs.runtimeShell}
              { echo "MPV=$MPV"; printf '%s\n' "$@"; } > "$SEEN"
              FAKE
              chmod +x bin/rendezvous
              export SEEN=$PWD/seen PATH=$PWD/bin:$PATH
              MPV=custom ${pkgs.runtimeShell} "$umpv" 'a file.mkv' b.webm
              printf '%s\n' MPV=custom --quiet queue add -- 'a file.mkv' b.webm > want
              diff want seen
              env -u MPV ${pkgs.runtimeShell} "$umpv" x
              grep -qx 'MPV=${swapped.mpv}/bin/mpv' seen
              # No files: only make sure a player runs, as umpv does.
              ${pkgs.runtimeShell} "$umpv"
              printf '%s\n' "MPV=${swapped.mpv}/bin/mpv" --quiet player start > want
              diff want seen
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
