#!/bin/bash
# Every mix of the five changes, with and without 0-faster.patch: does each apply,
# does it give the notes of the lab's own build with the same flags, and does a
# loop of version 2 stay as it is? Needs lab/sound/setup.sh first. About 40 minutes.
#   bash lab/sound/ready/mixes.sh
cd "$(dirname "$0")"; P=$PWD; LAB=$P/../../work/balladfalls; T=$(mktemp -d); export CARGO_TARGET_DIR=$T/target
names=(ending bars under grow leading); flags=(2176 256 512 64 2)
dump() { # program, flags, words of the request
  S=$(python3 -c "import random;r=random.Random(5);print(*[r.randrange(2**32) for _ in range(500)])"); F=$(echo $S | cut -d' ' -f1-60)
  { LAB=$2 $1 "${3:--}" $S; LAB=$2 $1 "bars=64,journey=arc${3:+,$3}" $F; LAB=$2 $1 "bars=256,journey=arc${3:+,$3}" $F; } | sha256sum | cut -c1-16; }
build() { mkdir -p core/examples/labsame; grep -v "dlcore::LAB" $LAB/core/examples/labsame/main.rs > core/examples/labsame/main.rs; (cd core && cargo build --release --example labsame 2>&1 | grep -E "^error" -A6); }
yes() { [ "$1" = "$2" ] && echo yes || echo NO; }
(cd $LAB/core && CARGO_TARGET_DIR=$T/lab cargo build -q --release --example labsame)
git clone -q --shared $LAB $T/app; cd $T/app; git checkout -q 00341dd; build; old=$(dump $T/target/release/examples/labsame 0 version=2)
for f in 1 0; do for m in $(seq 0 31); do
  git checkout -q -f 00341dd; git clean -fdq core; ok=yes; on=0; n=""
  [ $f = 1 ] && { git apply --3way $P/0-*.patch 2>/dev/null || ok=NO; n="faster "; }
  for i in 0 1 2 3 4; do [ $((m >> i & 1)) = 1 ] && { git apply --3way $P/$((i + 1))-*.patch 2>/dev/null || ok=NO; on=$((on + flags[i])); n="$n${names[i]} "; }; done
  build; B=$T/target/release/examples/labsame
  echo "applies $ok, same notes as the lab $(yes $(dump $B 0) $(dump $T/lab/release/examples/labsame $on)), version 2 as before $(yes $(dump $B 0 version=2) $old): ${n:-nothing}"
done; done; rm -rf $T
