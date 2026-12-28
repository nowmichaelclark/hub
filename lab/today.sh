#!/usr/bin/env bash
# A copy of Broken Friends as it was on December 27 (patches/today/BASE) in
# work/now, with the patches of patches/today/ as one commit each. The programs
# in today/ use it. Nothing goes back to the game.
set -euo pipefail
cd "$(dirname "$0")"
from=${1:-https://github.com/nowmichaelclark/brokenfriends}
[ -e work/now ] && { echo "work/now is there already"; exit 0; }
mkdir -p work
export GIT_LFS_SKIP_SMUDGE=1
base=$(cat patches/today/BASE)
git clone -q --no-checkout "$from" work/now
cd work/now
git cat-file -e "$base^{commit}" 2>/dev/null ||
  git fetch -q https://github.com/nowmichaelclark/brokenfriends "$base"
git checkout -q -b stack "$base"
for p in ../../patches/today/*.patch; do
  git apply "$p"
  git add -A
  git -c user.name=lab -c user.email=lab@localhost commit -qm "$(basename "$p" .patch)"
done
git log --oneline -10
