#!/bin/sh
# Gets Broken Friends as it was on December 27, 2026 (d218014) into
# lab/work/today and adds the patches of this folder. Nothing goes back to
# the game. Usage: lab/land/setup.sh [last patch], 00 for no patch.
set -e
cd "$(dirname "$0")"
REV=d21801403edae88495a22e6ac3547dba1f37e4c0
W=../work/today
if [ ! -d $W/.git ]; then
    mkdir -p $W
    git -C $W init -q
    git -C $W remote add origin https://github.com/nowmichaelclark/brokenfriends
fi
git -C $W cat-file -e "$REV" 2>/dev/null ||
    GIT_LFS_SKIP_SMUDGE=1 git -C $W fetch -q --depth 1 origin "$REV"
GIT_LFS_SKIP_SMUDGE=1 git -C $W checkout -q -f "$REV"
git -C $W clean -q -fd rust
for p in patches/*.patch; do
    [ -e "$p" ] || continue
    n=$(basename "$p" | cut -c1-2)
    if [ "$n" -le "${1:-99}" ]; then git -C $W apply "$PWD/$p"; fi
done
echo "The generator is ready in lab/work/today ($REV, with the patches)."
