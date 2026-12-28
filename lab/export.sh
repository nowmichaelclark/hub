#!/usr/bin/env bash
# Writes the patches for today's game again, from the commits of the branch
# `stack` in work/now. Each commit has the name of its patch as its message.
set -euo pipefail
cd "$(dirname "$0")"
base=$(cat patches/today/BASE)
rm -f patches/today/*.patch
for c in $(git -C work/now rev-list --reverse "$base..stack"); do
  name=$(git -C work/now log -1 --format=%s "$c")
  git -C work/now diff "$c~1" "$c" -- . ':!lab_check' > "patches/today/$name.patch"
done
ls patches/today
