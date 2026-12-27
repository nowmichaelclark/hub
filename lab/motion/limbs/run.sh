#!/bin/sh
# Copies the bear's animation out of lab/work/bf (made by lab/setup.sh), adds
# anim.patch, runs the game's own tests of anim.rs without and with the change
# turned on, and then the comparison.
set -e
cd "$(dirname "$0")"
S=../../work/bf/rust/game/src
rm -rf game && mkdir -p game/rust/game/src
cp $S/anim.rs $S/limbs.rs $S/spring.rs $S/climb.rs game/rust/game/src/
git apply --directory="$(git rev-parse --show-prefix)game" anim.patch
for f in anim limbs spring climb; do sed 's/use glam::/use crate::math::/' game/rust/game/src/$f.rs > src/$f.rs; done
rm -rf game
cargo test --release -q
LAB_ON=1 cargo test --release -q
cargo run --release -q --bin limbs
cargo run --release -q --bin bodies
cargo run --release -q --bin crawl
cargo run --release -q --bin slopes
