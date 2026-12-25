# SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Rendezvous package (Standard §5.5). On its own it builds the deterministic
# release tarball, a release asset of the signed tag:
#   nix-build -E 'let pkgs = import <nixpkgs> { }; in pkgs.callPackage ./packaging/default.nix { }'
# `version` and `hash` are written by tools/release.sh and checked against the
# tag by `release.sh verify` — never edit them by hand. The flake passes the working
# tree as `localSrc` for development builds instead. (Not `src`: callPackage
# fills any argument it finds in nixpkgs, and `pkgs.src` is a throwing alias.)
#
# The check phase runs the full test suite against a real, headless mpv;
# RENDEZVOUS_REQUIRE_MPV makes a missing mpv a failure rather than a skip.
# Nix profiles index share/info themselves, so no install-info hook is needed.
{
  lib,
  rustPlatform,
  fetchurl,
  mpv-unwrapped,
  texinfo,
  localSrc ? null,
}:

let
  version = "0.1.1"; # tools/release.sh
  release = fetchurl {
    url = "https://github.com/Spacecraft-Software/Rendezvous/releases/download/v${version}/rendezvous-${version}.tar.gz";
    hash = "sha256-m+7wZvbZ9ZT31ovnnTPOINJ8He4lWgJ1PE0coA5y/ow="; # tools/release.sh
  };
in
rustPlatform.buildRustPackage (finalAttrs: {
  pname = "rendezvous";
  inherit version;

  src = if localSrc == null then release else localSrc;

  # The tarball ships Cargo.lock unchanged, so the checkout's copy matches it.
  cargoLock.lockFile = ../Cargo.lock;

  # The Info manual (Standard §8).
  nativeBuildInputs = [ texinfo ];

  nativeCheckInputs = [ mpv-unwrapped ];
  env.RENDEZVOUS_REQUIRE_MPV = "1";

  postInstall = ''
    mkdir -p "$out/share/info"
    makeinfo --no-split doc/rendezvous.texi -o "$out/share/info/rendezvous.info"
    install -Dm644 data/rendezvous.desktop "$out/share/applications/rendezvous.desktop"
    install -Dm644 SKILL.md "$out/share/doc/rendezvous/SKILL.md"
    install -Dm644 data/completions/rendezvous.bash "$out/share/bash-completion/completions/rendezvous"
    install -Dm644 data/completions/_rendezvous "$out/share/zsh/site-functions/_rendezvous"
    install -Dm644 data/completions/rendezvous.fish "$out/share/fish/vendor_completions.d/rendezvous.fish"
    install -Dm644 data/completions/rendezvous.nu "$out/share/nushell/vendor/autoload/rendezvous.nu"
    install -Dm644 -t "$out/share/rendezvous/completions" data/completions/_rendezvous.ps1 data/completions/rendezvous.elv
  '';

  meta = {
    description = "Join the running mpv or launch one: a single-instance mpv launcher beside umpv";
    homepage = "https://Rendezvous.SpacecraftSoftware.org/";
    license = lib.licenses.gpl3Plus;
    maintainers = [ ];
    mainProgram = "rendezvous";
    platforms = lib.platforms.unix;
  };
})
