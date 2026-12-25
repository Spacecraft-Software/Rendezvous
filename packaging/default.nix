# SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Rendezvous package (Standard §5.5): the release tarball, a release asset of
# the signed tag, built with the shared recipe in ../nix/package.nix. From a
# checkout:
#   nix-build -E 'let pkgs = import <nixpkgs> { }; in pkgs.callPackage ./packaging/default.nix { }'
# `version` and `hash` are written by tools/release.sh and checked against the
# tag by `release.sh verify` — never edit them by hand. `localSrc` builds a
# source tree instead of the tarball. (Not `src`: callPackage fills any
# argument it finds in nixpkgs, and `pkgs.src` is a throwing alias.)
{
  callPackage,
  fetchurl,
  localSrc ? null,
}:

let
  version = "0.2.0"; # tools/release.sh
  release = fetchurl {
    url = "https://github.com/Spacecraft-Software/Rendezvous/releases/download/v${version}/rendezvous-${version}.tar.gz";
    hash = "sha256-7TZ0FBi9rpM9KUBhEhtM49EHJlI0UlSKXMZIesKK2TY="; # tools/release.sh
  };
in
callPackage ../nix/package.nix {
  inherit version;
  source = if localSrc == null then release else localSrc;
}
