#!/bin/sh
# Gets Ballad Falls at one fixed commit into lab/work/balladfalls, adds
# lab.patch to that copy and builds its tools. Nothing goes back to the app.
set -e
cd "$(dirname "$0")/.."
REV=00341dd2a101346b915f74490a8b2c86088f0e15
if [ ! -d work/balladfalls/.git ]; then
    mkdir -p work/balladfalls
    git -C work/balladfalls init -q
    git -C work/balladfalls remote add origin https://github.com/nowmichaelclark/balladfalls
fi
git -C work/balladfalls cat-file -e "$REV" 2>/dev/null ||
    git -C work/balladfalls fetch -q --depth 1 origin "$REV"
git -C work/balladfalls checkout -q -f "$REV"
git -C work/balladfalls clean -q -fd core/src core/examples
git -C work/balladfalls apply "$PWD/sound/lab.patch"
cd work/balladfalls/core
cargo build --release --example dlgen --example dlrender --example labcost --example labir --example labgrow
