# Patches for the worlds

**Patches for the worlds** says how a session of Broken Friends can take the lab's changes to the ground, the caves and the look of the land. There are nine patches in one order. The first six make worlds faster and the same on each system, and no player should see a difference. The last three change how something looks, and two of them are off until a session turns them on. The lab does not touch the game's repo.

The patches fit the game at commit d218014 (pull request 91, December 27, 2026). They lie in `lab/patches/today/`, and the file `BASE` there names the commit. The older ones in `lab/patches/` with two digits fit commit 4dfe215 only.

## The nine patches

| Patch | What it does | Changes a world? | More |
|---|---|---|---|
| `1-caves-in-a-band` | Meshes the caves with noise only where a wall is | No. One cave piece appears that today's game loses | [[Cave walls in a band|Lab/Cave walls in a band]] |
| `2-sixteen-at-once` | Makes the ground and its gullies sixteen samples at a time | No | [[Gullies sixteen at a time|Lab/Gullies sixteen at a time]] |
| `3-one-thread-steps` | Finds hollows, lakes and rivers with better searches | No | [[Water that finds its way faster|Lab/Water that finds its way faster]] |
| `4-same-bits` | Uses the game's own math in place of the system's, in 60 files | By 0.015 mm at most, at 18 of 4.2 million places in the worst of 16 zones | [[One seed on two systems|Lab/One seed on two systems]] |
| `5-near-shapes` | Colors and lights the caves with only the shapes near a point | No | [[Cave walls in a band|Lab/Cave walls in a band]] |
| `6-runnels` | Does the new gullies on the walls of planets as in patch 2 | No | This page |
| `7-bent-tiles` | Bends the tiles of salt, sand and lava, so that no squares show | Only the look, in the shader | [[Tiles that never line up|Lab/Tiles that never line up]] |
| `8-even-ranks` | Spreads rocks and plants with no clumps by chance | Off. On, every seed gets its rocks and plants in other places | [[Stones that lie evenly|Lab/Stones that lie evenly]] |
| `9-river-ranges` | Mountains that rivers made, as a new kind of land | Off. On, that zone is another land | [[Rivers that made the mountains|Lab/Rivers that made the mountains]] |

## What it brings

Times on four threads of a cloud computer, the sum of three worlds, the middle of three runs taken in turn. A laptop can give other ratios.

| | Today | With patches 1 to 6 | |
|---|---|---|---|
| Ground of plain zones | 8.8 s | 3.9 s | 2.3 times as fast |
| Ground of planets | 13.3 s | 9.0 s | 1.5 times as fast |
| An eighth of the cave pieces, plain | 2.9 s | 1.5 s | 1.9 times as fast |
| An eighth of the cave pieces, planets | 1.9 s | 0.8 s | 2.2 times as fast |

- **Same worlds:** before patch 4, all 20 grounds that were compared had the same bits as in the game. So had 36,738 cave pieces of 32 worlds. In seeded world 9 there is one piece more. The game's bound for the slope of a tunnel is up to 14 percent too low, so it took that piece for solid rock and left a hole.
- **Same on each system:** the lab built the program a second time with another math library (musl in place of glibc). Today's game then gave none of 12 zones the same. With the patches all 12 were the same, and so were the caves in them with their colors and light. Windows itself was not tried.
- **Tests:** with all nine patches, 292 tests of the generator and 309 of the game's own code passed and none failed, as before the patches (291 and 309). Patch 4 brings the one more.

## Steps

1. In the root of the game's repo, for each number in turn: `git apply --3way /path/to/hub/lab/patches/today/1-caves-in-a-band.patch`, then the check below, then one commit. Patches 2, 7 and 8 also apply alone. The others need the ones before them, and 9 needs 2 and 3.
2. After patches 1, 2, 3, 5 and 6, check that no world moved (next section). After patch 4, no height may move by more than 0.1 mm.
3. Run the game's tests after patch 6. In the lab the slowest took minutes.
4. For patch 7, open the game on a salt plain, on dunes and on lava. The lab could not compile the shader.
5. Patches 8 and 9 wait for Mikey's eye. The settings are `ScatterParams::even_ranks` and `evolve::turn_on`, which sets all that belongs to the river mountains.

## How to check that no world moved

The folder `lab/laptop/check/` of the hub is a small program for it. Copy it beside the folder `rust` of the game and call it before and after a patch:

```sh
cp -r /path/to/hub/lab/laptop/check lab_check
cd lab_check
cargo run --release -- 1 6 6 8 > /tmp/before.txt
```

It makes six plain zones and six planets and prints a time and hashes for each. After the patch, all hashes must be the same. The two kinds of hash for a cave are its shape and its shape with colors and light. The numbers say: runs, zones, worlds with caves, and one cave piece of so many. Take the folder away before the commit.

## If a patch no longer applies

- **`--3way` marks a conflict.** That is the usual case after some pull requests. Patch 4 goes stale first, because it touches 60 files. Do not repair it by hand: take only its part in `detmath.rs`, then replace `.hypot(`, `.powf(`, `.exp()` and `.ln()` with `.same_hypot(` and so on in all of `rust/worldgen/src/`, and add `use crate::detmath::SameBits as _;` where the compiler asks for it.
- **The cave field changed.** Patch 1 has a bound for each term that moves a wall or a floor. A new term needs a new bound. This happened between the two commits: a floor of rock beds has a *negative* relief, and the first version of the bound was too small. The function `check_bounds` in `caves/field/band.rs` finds such a mistake in a second. It must count no shape as `bumpy`.
- **A new step makes the ground slow again.** The game got a new user of the gully filter between the two commits, and it took over half of the time of a planet's ground on one thread. Patch 6 is only that. Look for new calls of `erosion_filter` and `fbm` in a loop over all samples.
- **Then check again** as above. A patch that applies cleanly can still be wrong.

## A test for a laptop

One command in the hub's folder does the whole comparison on Linux and Windows. It needs git, Rust and access to the game's repo:

```sh
cargo run --release --manifest-path lab/laptop/Cargo.toml
```

It makes two copies of the game in `lab/work/laptop`, puts patches 1 to 6 on one, times both by turns and compares their worlds with the ones of the lab's computer. At the end it prints ten lines to send back. If the game's folder is not beside the hub's, add its path after `--`. In the cloud it took about seven minutes with the building. The lab ran it twice on Linux, with the same worlds and nearly the same ratios. For Windows it was only checked that it compiles.

## The cave patches of other tests

These change the caves of each seed, so they need a new version of the recipe and new stored fingerprints. They are for commit 4dfe215 and were not tried on top of the nine patches here:

- [[Rooms that no one can reach|Lab/Rooms that no one can reach]]: patches 10 and 11.
- [[A way back from each place|Lab/A way back from each place]]: `new-worlds/ways-back.patch`.
- [[Dunes made by the wind|Lab/Dunes made by the wind]]: patch 12, for the ends of the dunes.

## Related pages

- [[Findings for the game's sessions|Broken Friends/Findings for the game's sessions]]
- [[Patches for the bear|Broken Friends/Patches for the bear]]
- [[How a zone is made|Broken Friends/How a zone is made]]
- [[Lab]]

## Sources

- The runs of the lab on December 27 and 28, 2026: `lab/results/e8-times.txt` and `lab/results/e8-worlds.txt`.
- The code of the game in the repo `nowmichaelclark/brokenfriends` at commit d218014.
