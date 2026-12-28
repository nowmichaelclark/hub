# The lab

Small experiments on the math of generated worlds and sounds, for Broken
Friends, Ballad Falls and Bent Fables. The answers are in the wiki, on the
page [Lab](../wiki/Lab.md). The questions, written before each run, are in
`questions.md`, and the raw output is in `results/`.

## Run one

```sh
lab/setup.sh                                # once: the game's generator, with the lab's patches
cd lab
cargo run --release --bin cave_band         # E1
./one-seed.sh 12                            # E2
cargo run --release --bin way_back 1-10     # E20
cargo run --release --bin shelf pick DIR    # E21
```

Needs Rust and git. `setup.sh` puts a copy of Broken Friends at one fixed
commit into `lab/work/` (not in git) and adds the files of `patches/` to it.
Nothing goes back to the game. The patches that fit the game of December 27
are in `patches/today/`, and the wiki page Patches for the worlds says how a
session of the game takes them over. `laptop/` is one command that times the
game with and without them and compares the worlds, and `today/` has the
programs that need today's game (the audit, the pictures, the cave looks):
`lab/today.sh` once, then run them as usual. `export.sh` writes the
patches again from the commits in that worktree. The patches in `patches/new-worlds/` change the worlds of the
seeds, so `setup.sh` leaves them out.

## Add one

1. Write the question in `questions.md`, with the result that counts as a
   yes, and commit it.
2. One program in `src/bin/`, or a crate of its own in a subfolder when it
   needs other parts than the generator of worlds. Say at its head how to run it.
3. Keep the output that the wiki quotes in `results/`.
4. Compare ratios on one computer. A time from the cloud is no time on a
   laptop or a phone.

## Caves, sponges and dunes

`way_check` floods the caves of a world from their mouths (E10), with `cave_spot`
and `cave_plan` for a close look at one place. `cave_ways` and `cave_damage`
(E10, E11) measure and break caves, `sponge_ways` and then `sponge_random` (E12)
the sponge rooms, `self_dunes` and `dune_ends` (E13) the sand. `src/space.rs` has
the parts for any grid of air and rock: clearance, the widest way, pieces and
loops. Patches 10 to 12 are for the game, 13 only repeats a test that failed.

## The lands of the newer game

`land/` tests the game as it was a day later (d218014, with 25 kinds of land):
`land/setup.sh` puts it into `work/today` with the patches 20 to 23 of
`land/patches/`, and `land/setup.sh 00` without any. Those patches do not fit the older copy
in `work/bf`, so they have a folder of their own. From `land/`,
`cargo run --release --bin NAME -- 301-340`:

- `rocks`, `stones` and `fallen_map` (E30): the fallen rock. `fill` and `fill_parts` (E36):
  what the loose rocks cost, with pebbles, draw calls and solid rocks.
- `ways` (E31): the net of ways, and `start` (E35): the start on foot.
- `forms`, `forms.py` and `grain` (E32): planted faults.
- `growth` (E34): plants in rings and bands.
- `stairs` (E37): stairs in the ground that nobody planted. `rows` (E38): cracks in rows.
- `grotto` (E39): the dripstone of a world, and pictures from inside its caves.
- `shade`: a piece of land from above, with light from one side.
- `look pic.png "seed,x,z,to x,to z,height,look down"`: a picture with sun and shadows, with no
  game and no graphics card. `look pic.png foot 301-310 2` looks for the feet of walls.

## Sound and motion

`sound/` tests Ballad Falls: `sound/setup.sh` makes a copy at one commit and
adds `sound/lab.patch`, whose changes the variable `LAB` turns on (1 and 17
the end of a tune, 2 the chords, 4 the mixing table, 8 the allpasses, 64
the tune that grows, 128 the end as it is heard, 256 the bars that fit their
chords, 512 the second voice where a loop asks for one, 1024 with 512 in each
loop, 2048 the last chord that lets home in; all the winners are 3008). Then `reverb.py`,
`notes.py`, `grow.py`, `ends.py`, `chain.py`, `fit.py`, `voice.py`, `together.py`, `pieces.py`, `pack.py`, and `pairs.py`, which makes sound files.
`sound/ready/` has one clean patch for each change, with `mixes.sh` (every mix against
the lab's own build) and `cost.py`; `sections.py` times loops and sections.
`sound/steps/` makes the sound of a step, and `steps.py` and `steps_bits.mjs` test it.
`ears.py` needs no setup: it holds measures against loops that Mikey judged
(`ears/answers.json`). Add new answers there, with the notes that he heard.
`motion/` has the leaves and the beat of Bent Fables and the bear's change of
limbs, the bodies of other sizes and the crawl (`motion/limbs/run.sh`, after
`setup.sh`; clean patches in `motion/limbs/ready/`), and `motion/camera.py` for a clone of Bent Fables. It also has the tests of how the
bear could move (M4 to M7), after `setup.sh`: `motion/ground` writes the land
of 24 zones and counts what a spike can hook (`--bin hooks`), and `walk`,
`legs/run.sh`, `physics` and `rope` read it. The Python tools need numpy,
some also scipy, Pillow or ffmpeg. The programs use no
Rust package, but for `motion/physics`, which uses the Rapier engine.

## Sketches

`sketches/worlds/` holds the quick tests behind the page New methods for the
generator (Broken Friends). They have no baseline and are only a start.
