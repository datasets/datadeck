#!/bin/zsh
# Takes screenshots of the real app for docs/mockups/shots/app-*.png.
#
# Each scene launches the release build (the debug build decodes charts too
# slowly for every thumbnail to be ready) with screenshot flags, waits for Factory,
# the inbox and thumbnails, captures the window with `screencapture -l` and quits
# the app. Nothing is typed or clicked. Captures come from a copy of
# tests/fixtures/config, so your own inbox and preferences are not touched;
# Factory is read (never written) from $DATADECK_FACTORY_DIR, by default
# ~/src/datasets/factory.
#
# Usage: scripts/shoot-app.sh [OUT_DIR]   (default docs/mockups/shots)
# Needs: macOS, and Screen Recording permission for the terminal that runs it.
# WAIT=seconds sets the pause before each capture (default 6).
# SCENES=posting shoots the posting scenes instead (bsky-*.png): the Post panel
# and confirm step with a fake account from the environment (nothing is sent),
# the accounts sheet, and a story after "Check with post tool" (a dry run).

set -u
cd "${0:A:h}/.."

out=${1:-docs/mockups/shots}
factory=${DATADECK_FACTORY_DIR:-$HOME/src/datasets/factory}
wait=${WAIT:-6}
# palmer-penguins.md in the fixture inbox; ids are derived from the URL.
penguins=found:-8394431536276640770

if [[ $(uname) != Darwin ]]; then
  echo "shoot-app: screenshots need macOS (screencapture)." >&2
  exit 1
fi
if [[ ! -d $factory ]]; then
  echo "shoot-app: no Factory directory at $factory; set DATADECK_FACTORY_DIR." >&2
  exit 1
fi

cargo build --release --locked || exit 1
mkdir -p "$out"
work=$(mktemp -d "${TMPDIR:-/tmp}/datadeck-shots.XXXXXX") || exit 1
trap 'rm -rf "$work"' EXIT

# Extra environment for the next scene, as NAME=value words.
extra=()

shoot() {
  local name=$1; shift
  local config=$work/config-$name
  mkdir -p "$config"
  cp -R tests/fixtures/config/. "$config/"
  env XDG_CONFIG_HOME="$config" DATADECK_FACTORY_DIR="$factory" DATADECK_TODAY=2026-11-28 \
    "${extra[@]}" ./target/release/datadeck --window-size 1280x800 --print-window-id "$@" \
    > "$work/$name.out" 2> "$work/$name.err" &
  local pid=$!
  sleep "$wait"
  local id=$(sed -n 's/^window-id: //p' "$work/$name.out")
  local ok=1
  if [[ -z $id ]]; then
    echo "shoot-app: $name: the app printed no window id." >&2
    ok=0
  elif ! screencapture -x -o -l "$id" "$out/$name.png" 2> "$work/$name.capture" \
      || [[ ! -s $out/$name.png ]]; then
    echo "shoot-app: $name: screencapture failed: $(cat "$work/$name.capture")" >&2
    echo "shoot-app: give this terminal Screen Recording permission in System Settings → Privacy & Security, then run again." >&2
    ok=0
  fi
  kill "$pid" 2> /dev/null
  wait "$pid" 2> /dev/null
  if (( ! ok )); then
    cat "$work/$name.err" >&2
    exit 1
  fi
  echo "shot $out/$name.png"
}

if [[ ${SCENES:-} == posting ]]; then
  # A fake account: the handle is not real and the password is a dummy.
  extra=(DATADECK_BLUESKY_HANDLE=datadeck-test.invalid DATADECK_BLUESKY_APP_PASSWORD=dummy-not-a-password)
  shoot bsky-panel --view list --select "$penguins" --post --channel bluesky
  shoot bsky-confirm --view list --select "$penguins" --confirm-post
  extra=()
  shoot bsky-accounts --view list --accounts
  wait=$(( wait + 6 ))
  shoot bsky-tool --view list --select arctic-sea-ice --post --channel bluesky --check-tool
  exit 0
fi

shoot app-1 --view list
shoot app-2 --view wall
shoot app-3 --view triage
shoot app-4 --view list --query co2
shoot app-5 --view list --select arctic-sea-ice --post
shoot app-6 --view list --select "$penguins" --open
