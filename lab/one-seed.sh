#!/bin/sh
# E2: the same worlds from builds with different math libraries.
# Usage: lab/one-seed.sh [number of seeds]. Needs the Rust targets
# x86_64-unknown-linux-musl and aarch64-unknown-linux-musl, and qemu-user.
set -e
cd "$(dirname "$0")"
N=${1:-4}
OUT=target/one-seed
mkdir -p $OUT
BIN=one_seed_one_world
cargo build -q --profile quick --bin $BIN
cargo build -q --profile quick --bin $BIN --target x86_64-unknown-linux-musl
./target/quick/$BIN "$N" > $OUT/glibc.txt &
RAYON_NUM_THREADS=1 ./target/quick/$BIN "$N" > $OUT/glibc-one-thread.txt &
# The same program on a processor with no FMA: glibc then takes other code.
GLIBC_TUNABLES=glibc.cpu.hwcaps=-FMA,-AVX2,-AVX512F,-FMA4 ./target/quick/$BIN "$N" > $OUT/glibc-no-fma.txt &
./target/x86_64-unknown-linux-musl/quick/$BIN "$N" > $OUT/musl.txt &
wait
if command -v qemu-aarch64 > /dev/null && [ -z "$SKIP_ARM" ]; then
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld \
        cargo build -q --profile quick --bin $BIN --target aarch64-unknown-linux-musl
    qemu-aarch64 ./target/aarch64-unknown-linux-musl/quick/$BIN "$N" > $OUT/arm-musl.txt
fi
for f in $OUT/*.txt; do
    [ "$f" = $OUT/glibc.txt ] && continue
    n=$(diff "$OUT/glibc.txt" "$f" | grep -c '^>' || true)
    echo "$(basename "$f" .txt): $n of $(wc -l < "$f") parts differ from glibc"
    diff "$OUT/glibc.txt" "$f" | grep '^[<>]' || true
done
