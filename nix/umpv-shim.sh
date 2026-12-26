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
# Without files, umpv only makes sure a player is running (an empty one
# when none is): that is how the umpv desktop entry starts from a menu.
if [ "$#" -eq 0 ]; then
    exec rendezvous --quiet player start >/dev/null
fi
exec rendezvous --quiet queue add -- "$@" >/dev/null
