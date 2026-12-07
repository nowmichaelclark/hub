#!/usr/bin/env bash
# Clone or update Ballad Falls, Bent Fables, Broken Friends and the hub (wiki and shared tools) in ~/dev.
DEV="/home/kruu-mikey/dev"
REPOS="balladfalls bentfables brokenfriends hub"
mkdir -p "$DEV"
for r in $REPOS; do
  echo "== $r =="
  if [ -d "$DEV/$r/.git" ]; then
    git -C "$DEV/$r" pull --ff-only || echo "!! $r: pull failed (local changes?)"
  else
    git clone "https://github.com/nowmichaelclark/$r.git" "$DEV/$r"
  fi
done
echo; read -rp "Done. Press Enter to close."
