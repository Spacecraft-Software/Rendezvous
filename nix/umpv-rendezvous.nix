# SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Overlay (R-407): umpv becomes Rendezvous.
#
# mpv ships umpv, a Python script, and nixpkgs' `mpv` wrapper replaces it
# with a makeWrapper script that sets $MPV and runs the Python one. This
# overlay changes only that last wrapper step: bin/umpv is ./umpv-shim.sh,
# which hands the same arguments to `rendezvous`. umpv, umpv.desktop and
# anything else that calls umpv keep working and feed the same player.
# Install rendezvous beside it.
#
# Nothing else changes, by maintainer decision (2026-12-26): mpv-unwrapped
# is untouched, so mpv comes prebuilt from the binary cache, and yt-dlp and
# the PipeWire and OpenAL outputs stay, with the Python they bring. Python
# therefore stays in mpv's closure; what goes is the Python umpv on PATH.
# `checks.<system>.umpv-rendezvous` asserts both halves.
_final: prev: {
  # symlinkJoin bakes postBuild into buildCommand when it is called, so the
  # swap is appended to buildCommand itself.
  mpv = prev.mpv.overrideAttrs (old: {
    buildCommand = old.buildCommand + ''
      rm "$out/bin/umpv"
      install -m755 ${./umpv-shim.sh} "$out/bin/umpv"
      substituteInPlace "$out/bin/umpv" --subst-var-by mpv "$out/bin/mpv"
    '';
  });
}
