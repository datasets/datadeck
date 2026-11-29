#!/bin/sh
# Publish the website to Flowershow (site "datadeck").
# The site's pages live in site/; the changelog lives at the repo root (changelog/)
# and is copied in at publish time so it isn't kept twice in git.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
tmp=$(mktemp -d)
mkdir -p "$tmp/site"
rsync -a --exclude .DS_Store "$root/site/" "$tmp/site/"
rsync -a "$root/changelog/" "$tmp/site/changelog/"
cd "$tmp"
fl --name datadeck --yes site
rm -rf "$tmp"
