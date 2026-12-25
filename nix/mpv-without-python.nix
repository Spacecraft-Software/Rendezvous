# SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
# SPDX-License-Identifier: GPL-3.0-or-later
#
# Overlay (R-407): mpv without Python, for minimal images.
#
# Python reaches mpv's closure three ways, and this removes all three:
#   - mpv-unwrapped ships umpv, a Python script. It is replaced by
#     ./umpv-shim.sh, which hands the same arguments to `rendezvous`; umpv,
#     umpv.desktop and anything else that calls umpv keep working and feed
#     the same player. Install rendezvous beside it.
#   - mpv's PipeWire and OpenAL outputs both link libpipewire, whose
#     GStreamer dependency carries Python. mpv is built without them and
#     plays through PulseAudio (which PipeWire's pipewire-pulse serves) or
#     ALSA instead.
#   - The mpv wrapper adds yt-dlp (Python) for streaming sites. It is built
#     with `youtubeSupport = false`; mpv still finds a yt-dlp on PATH, so a
#     system that wants it can install it separately.
#
# Replacing mpv-unwrapped rebuilds mpv and everything linking libmpv from
# source. `checks.<system>.mpv-without-python` fails if Python reappears.
_final: prev: {
  mpv-unwrapped =
    (prev.mpv-unwrapped.override {
      pipewireSupport = false;
      openalSupport = false;
    }).overrideAttrs
      (old: {
        postInstall = (old.postInstall or "") + ''
          install -m755 ${./umpv-shim.sh} "$out/bin/umpv"
        '';
      });
  mpv = prev.mpv.override { youtubeSupport = false; };
}
