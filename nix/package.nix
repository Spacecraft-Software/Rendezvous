# SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
# SPDX-License-Identifier: GPL-3.0-or-later
#
# The one Nix build recipe. Two callers pass the source and version:
#   flake.nix                the working tree, version from Cargo.toml
#   packaging/default.nix    the release tarball (version and hash filled by
#                            tools/release.sh)
# It lives outside packaging/ because packaging/ is export-ignore: a
# `github:` flake input arrives through GitHub's archive API, which drops
# export-ignored paths, so a flake that imported packaging/ could not build.
# (The argument is `source`, not `src`: callPackage fills any argument it
# finds in nixpkgs, and `pkgs.src` is a throwing alias.)
#
# The check phase runs the full test suite against a real, headless mpv;
# RENDEZVOUS_REQUIRE_MPV makes a missing mpv a failure rather than a skip.
# Nix profiles index share/info themselves, so no install-info hook is needed.
{
  lib,
  rustPlatform,
  mpv-unwrapped,
  texinfo,
  source,
  version,
}:

rustPlatform.buildRustPackage (finalAttrs: {
  pname = "rendezvous";
  inherit version;
  src = source;

  # The release tarball ships Cargo.lock unchanged, so this copy matches it.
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
