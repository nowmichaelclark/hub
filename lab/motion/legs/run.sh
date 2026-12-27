#!/bin/sh
# M5: the stiff legs of the bear on real ground. Copies the game's animation
# out of lab/work/bf (`lab/setup.sh 00`), and needs lab/work/ground
# (lab/motion/ground, seeds 1 to 24).
set -e
cd "$(dirname "$0")"
S=../../work/bf/rust/game/src
for f in anim limbs spring climb; do sed 's/use glam::/use crate::math::/' $S/$f.rs > src/$f.rs; done
# The lab turns two fixed numbers of the hips into a switch.
sed -i 's/0\.6 \* lowest_foot\.max(-0\.06)/crate::HIPS.with(|h| h.get().0 * lowest_foot.max(-h.get().1))/' src/anim.rs
grep -q 'crate::HIPS' src/anim.rs
cp ../limbs/src/math.rs src/math.rs
cp ../walk/src/ground.rs src/ground.rs
${CARGO:-cargo} run --release -q
