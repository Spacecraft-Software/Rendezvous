#!/bin/sh
# SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
# SPDX-License-Identifier: GPL-3.0-or-later
#
# umpv, as installed by Rendezvous' `umpv-rendezvous` overlay: the same
# socket and the same single player as mpv's Python umpv. Like the wrapper
# it replaces, it points $MPV at the wrapped mpv unless the caller set one;
# Rendezvous honors $MPV at launch.
: "${MPV:=@mpv@}"
export MPV
command -v rendezvous >/dev/null 2>&1 || {
    echo "umpv: this umpv hands off to rendezvous, which is not on PATH" >&2
    exit 127
}
exec rendezvous --quiet queue add -- "$@" >/dev/null
