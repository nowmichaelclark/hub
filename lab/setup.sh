#!/bin/sh
# Gets the generator of Broken Friends at one fixed commit into lab/work/bf
# and adds the lab's patches to that copy. Nothing goes back to the game.
# Usage: lab/setup.sh [last patch], for example `lab/setup.sh 01` for the
# first patch only. With 00 it is the game's code with no change.
set -e
cd "$(dirname "$0")"
REV=4dfe2154cc1b5efbd4c19e6e3274b2b5c40e26c1
if [ ! -d work/bf/.git ]; then
    mkdir -p work/bf
    git -C work/bf init -q
    git -C work/bf remote add origin https://github.com/nowmichaelclark/brokenfriends
fi
git -C work/bf cat-file -e "$REV" 2>/dev/null ||
    GIT_LFS_SKIP_SMUDGE=1 git -C work/bf fetch -q --depth 1 origin "$REV"
GIT_LFS_SKIP_SMUDGE=1 git -C work/bf checkout -q -f "$REV"
git -C work/bf clean -q -fd rust
for p in patches/*.patch; do
    n=$(basename "$p" | cut -c1-2)
    if [ "$n" -le "${1:-99}" ]; then git -C work/bf apply "$PWD/$p"; fi
done
echo "The generator is ready in lab/work/bf ($REV, with the patches)."
