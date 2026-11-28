#!/bin/sh
# Render each mockup screen to shots/<name>-<n>.png at 1280x800 @2x. Usage: ./shoot.sh a-ledger [b-console ...]
# SCREENS=5 ./shoot.sh chosen for mockups with more than three screens.
cd "$(dirname "$0")"
for n in "$@"; do for s in $(seq 1 ${SCREENS:-3}); do
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --disable-gpu --hide-scrollbars --force-device-scale-factor=2 --window-size=1280,800 --allow-file-access-from-files --virtual-time-budget=3000 --screenshot="shots/$n-$s.png" "file://$PWD/$n.html?s=$s" >/dev/null 2>&1
done; done
