# SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Rendezvous package (Standard §5.5). The check phase runs the full test
# suite against a real, headless mpv; RENDEZVOUS_REQUIRE_MPV makes a missing
# mpv a failure rather than a silent skip.
{
  lib,
  rustPlatform,
  mpv-unwrapped,
  texinfo,
}:

rustPlatform.buildRustPackage (finalAttrs: {
  pname = "rendezvous";
  version = "0.1.0";

  src = lib.cleanSourceWith {
    src = ../.;
    filter =
      path: type:
      let
        base = baseNameOf path;
      in
      !(builtins.elem base [
        "target"
        "result"
        "PRD.md"
        "PLAN.md"
        "TODO.md"
      ]);
  };

  cargoLock.lockFile = ../Cargo.lock;

  # The Info manual (Standard §8). Nix profiles index share/info themselves,
  # so no install-info hook is needed here (it is in guix.scm and PKGBUILD).
  nativeBuildInputs = [ texinfo ];

  nativeCheckInputs = [ mpv-unwrapped ];
  env.RENDEZVOUS_REQUIRE_MPV = "1";

  postInstall = ''
    mkdir -p "$out/share/info"
    makeinfo --no-split doc/rendezvous.texi -o "$out/share/info/rendezvous.info"
    install -Dm644 packaging/rendezvous.desktop "$out/share/applications/rendezvous.desktop"
    install -Dm644 SKILL.md "$out/share/doc/rendezvous/SKILL.md"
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
