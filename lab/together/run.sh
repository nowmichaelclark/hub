#!/usr/bin/env bash
# E41: for each commit of the branch `all` in work/all from the ninth patch on,
# the hashes of the zones. run.sh SEEDS OUTDIR
set -euo pipefail
cd "$(dirname "$0")"
[ -e ../work/step ] || git -C ../work/all worktree add -q --detach ../step
mkdir -p "$2"
for c in $(git -C ../work/all rev-list --reverse stack~1..all); do
  name=$(git -C ../work/all log -1 --format=%s "$c")
  git -C ../work/step checkout -q "$c"
  cargo build -q --release
  for part in ${1//,/ }; do ./target/release/lab-together "$part" & done > "$2/$name.txt"
  wait
  echo "$name"
done
