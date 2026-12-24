#!/usr/bin/env bash
# Run a command that starts OxiCalc and wait until its window is on the screen of
# a private X server. $DISPLAY is set for the command.
set -euo pipefail
app_id=io.github.mateusrdp.oxicalc
trap 'kill $(jobs -p) $xvfb $events 2>/dev/null || true' EXIT

# The server reports its display number once it is ready for clients.
exec 3< <(exec Xvfb -displayfd 1 -screen 0 420x820x24 -ac -nolisten tcp 2>/dev/null)
xvfb=$!
read -r display <&3
export DISPLAY=:$display

exec 4< <(exec stdbuf -oL xev -root -event substructure)
events=$!

"$@" &
timeout 60 grep -q MapNotify <&4 || { echo "smoke.sh: no window appeared" >&2; exit 1; }

# The window has to carry the desktop file's name, or it gets no icon.
xwininfo -root -tree | grep "\"OxiCalc\": (\"[^\"]*\" \"$app_id\")"
[[ -z ${SCREENSHOT:-} ]] || xwd -root -silent > "$SCREENSHOT"
