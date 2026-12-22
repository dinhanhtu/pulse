#!/usr/bin/env bash
# Run one command as the only client of a throwaway headless wlroots compositor (cage).
# WLR_BACKENDS=headless means no DRM and no libinput backend is ever opened, and the private
# XDG_RUNTIME_DIR hides the user's real Wayland socket, so nothing can appear on the real session.
# -d makes cage answer "server-side" to xdg-decoration, as Hyprland does; without it cage demands
# client-side frames, winit draws its own, and cage mispositions them (a grey 4 px edge, 8x32 px lost).
# usage: headless-cage.sh <command> [args...]
set -euo pipefail
dir=$(mktemp -d /tmp/pulse-cage.XXXXXX)
chmod 700 "$dir"
trap 'rm -rf "$dir"' EXIT
env -u WAYLAND_DISPLAY -u DISPLAY -u HYPRLAND_INSTANCE_SIGNATURE \
  XDG_RUNTIME_DIR="$dir" WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 \
  cage -d -- "$@"
