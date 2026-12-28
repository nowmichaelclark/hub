# One seed on two systems

**One seed on two systems** is an experiment on Broken Friends (December 27, 2026). The game promises that a seed gives the same world on each computer. Some of its code uses functions whose last bit depends on the math library of the system. The experiment made the same worlds with two libraries. Every world differed, most of them by less than a millimeter and one by 4.8 m at its worst place. A patch that computes these functions in the game's own code made all worlds equal.

## The question

Nobody had compared two systems ([[Findings for the game's sessions|Broken Friends/Findings for the game's sessions]]). The lab has no Windows computer, so it used what one Linux computer can show: the same source code with the math of glibc, the usual library on Linux, and of musl, another one. It also ran glibc as on an older processor without the FMA instruction, and an ARM program in an emulator. The result that counts as a real problem was fixed beforehand: one changed fingerprint is enough.

## Results

**Worlds.** With musl, 53 of 84 numbers of 15 worlds changed, among them the heights of all 15. The game's own fingerprint test would fail for each of its three seeds.

| Seeded worlds 1 to 12 | Glibc against musl |
|---|---|
| Worlds with a different height somewhere | 12 of 12 |
| Largest difference in most worlds | under 0.4 mm |
| Worlds with a difference over 1 cm | 4 of 12 (3 to 3,946 points out of 4.2 million) |
| Largest difference of all | 4.8 m (seed 4) |
| Obstacles that moved by more than 1 cm | none |

So the worlds look the same almost everywhere. At a few places a tiny difference tips a choice between two values, and the ground jumps.

**Functions.** Two million random inputs for each function, glibc against musl:

| Function | Inputs with another last bit |
|---|---|
| `hypot` | 12.9 percent |
| `powf`, `exp`, `ln`, `cbrt` | none |
| `atan2` | 0.27 percent |
| `asin` | 9.1 percent |
| `sin`, `cos` | 1.3 percent |

`hypot` is the whole reason here. The generator calls it 165 times, in 42 files. Runs with one thread, with four threads and without FMA gave the same bits.

## The cure

The patch replaces the four functions in all of `rust/worldgen/src/` by versions made from basic operations in 64 bits.

- **`hypot`** as the root of the sum of the squares in `f64`, rounded once at the end. This has the same bits as glibc for all two million inputs. So no world that was made on Linux moves because of it.
- **`powf`, `exp` and `ln`** by series in `f64`. They agree with glibc except for 0.06 percent of the inputs (`ln` 0.7 percent).

With the patch, glibc and musl gave the same 84 numbers, and the emulated ARM processor the same as far as it ran (plain zone 1, all eight parts). Against today's worlds, at most 6 of 4.2 million heights moved, by at most 0.008 mm. No lake, river, fall, cave or prop changed. The fingerprints of the heights still have to be stored again once. The time of a zone did not change within the noise of the test (5 percent).

## What it says about Windows

A yearly study of math libraries measures the largest error of each function. For `hypot` in single precision it gives 0.501 for both glibc and Microsoft's library, and 0.927 for musl.[1] An error so near to a half means a result that is almost always rounded right, so glibc and Windows probably agree on `hypot`. That is an inference. For `powf` and `ln`, Microsoft's figures differ from those of glibc, so some last bits there surely differ.

To see what that does, a second run flipped the last bit of every twentieth result of `powf`, `exp` and `ln` only. The heights of all worlds changed again, but by at most 0.03 mm, and nothing else moved.

The likely state between Linux and Windows is therefore: the fingerprints differ, and the eye sees nothing. Shared seeds are safe to look at. A replay or a physics test that needs equal bits is not. The patch removes the question, and a run of the fingerprint test on Windows would prove it.

## For the game

The patch is `lab/patches/02-same-bits.patch`, for commit 4dfe215. It goes on top of patch 01, but touches other lines. New code should call `same_hypot` in place of `hypot`. Two uses stay with the standard library: `sin`, `cos`, `atan2` and `asin` in the smoke wall, the light of the caves, the falls and the signs of the streams. They shape no ground.

The newer `lab/patches/today/4-same-bits.patch` fits the game as of December 27, 2026, see [[Patches for the worlds|Broken Friends/Patches for the worlds]]. It also covers `sin`, `cos`, `atan2` and `asin` in the light of the caves. On that version, today's game gave none of 12 zones the same with musl as with glibc. With the patch all 12 were the same, and the shapes, colors and light of their caves too. Against today's worlds at most 18 of 4.2 million heights moved, by at most 0.015 mm.

On Windows, `cargo test --release -p bf-worldgen plain_zones` in the game's `rust/` folder answers the open part, with the patch and without it.

## Repeat it

`lab/setup.sh 01` for the code without the cure or `lab/setup.sh` for the code with it, then `lab/one-seed.sh 12`. The output is in `lab/results/e2-one-seed.txt`.

## Related pages

- [[Lab]]
- [[Floating-point determinism|Background/Floating-point determinism]]
- [[Seeded randomness|Background/Seeded randomness]]
- [[How a zone is made|Broken Friends/How a zone is made]]

## Sources

- The runs of December 27, 2026: rustc 1.100.1, glibc 2.39, the musl of Rust's target `x86_64-unknown-linux-musl`, and QEMU for ARM.
- [1] Gladman, B.; Innocente, V.; Mather, J.; Zimmermann, P. (August 2025). ["Accuracy of Mathematical Functions in Single, Double, Double Extended, and Quadruple Precision"](https://homepages.loria.fr/PZimmermann/papers/glibc242.pdf). Table 1. For functions of two inputs the figures are the largest error found, not a proved limit.
