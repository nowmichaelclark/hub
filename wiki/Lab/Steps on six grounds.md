# Steps on six grounds

**Steps on six grounds** is an experiment on sound made by code for Broken Friends (December 28, 2026). The game has no sound yet, but its plan names sounds for the moment a foot is planted. A program of about 300 lines makes the sound of a felt paw on rock, sand, gravel, salt crust, snow or ash, and shallow water. No two steps are alike, no sound file is needed, and a second of running costs well under a thousandth of a second of work. Nobody has heard the steps yet, so nothing here says that they sound right.

## The idea

A step is two things at once:

1. **The paw.** A soft, low tone that is gone after a twentieth of a second.
2. **The ground.** Grains that jump and land for a moment. Each grain that lands is a small tone that dies away. When it lands and how high it sounds is chance. Their energy runs down, so they come thinner and softer. This is Perry Cook's model of particles ([[Procedural sound effects|Background/Procedural sound effects]]). What is too fine to hear grain by grain is a soft hiss.

Six grounds are six sets of 14 numbers. Sand has thousands of dull, high grains a second. Gravel has few and loud ones. Salt crust rings longer and higher. In water the tones rise while they ring, as bubbles do. The speed of the foot sets the loudness and the length, and the weight sets the loudness and the tone of the paw. So a small friend can sound lighter with the same code.

## The test

The yes was fixed beforehand.

| | Result | Goal |
|---|---|---|
| New steps that a simple judge names right | **99.8%** of 1,200 | 95% |
| How much two steps on one ground differ, against the way to the nearest other ground | **0.25 to 0.70** | 0.1 |
| A run against a walk | **4 to 5 dB louder** | 3 to 10 dB |
| First and last sample | **69 dB or more under the peak** | no click |
| The same bits native and in WebAssembly | **3,000 of 3,000 steps** | all |
| Time for a step | 0.05 to 0.18 ms on four grounds, **0.24 on snow, 0.28 on water** | 0.2 ms |

The judge knows 50 steps of each ground by their loudness in 20 bands and 8 slices of time. It is an easy exam, because the six sets of numbers were written to differ. It shows that the grounds do not run into each other when chance plays, and no more.

**The cost.** The times are for a slow walk, where a step is longest, on one core of the cloud computer. At a run a step takes 0.04 to 0.20 ms. Snow and water miss the goal, and single steps on them take up to 0.4 ms. They last longest, up to two thirds of a second. Even so, a bear that runs through water uses less than a thousandth of a core. Nothing asks for memory while a step plays.

**What made it slow at first.** The first version took up to 17 ms a step. A tone that dies away ends in numbers so near to zero that the processor handles them many times slower. Setting a tone to zero once nobody can hear it took that away. Adding the tones four at a time did the rest.

## For the game

- The game already knows when a foot is planted, where, and how soft the ground is (`plant` in `anim.rs`). The plan wants an event from that moment for dust as well.
- Godot can play samples that code pushes to it. The step can also be made whole when the foot lands, since it takes less time than one frame allows.
- The numbers for the grounds are guesses. Someone has to turn them by ear, on the speakers that people use.
- Water, wind and the sounds of obstacles are not tested.

Whether the game wants sound now, and how it should sound, is for Mikey.

## Repeat it

`cargo build --release` in `lab/sound/steps`, then `python3 lab/sound/steps.py` and `lab/sound/steps/target/release/steps cost`. `python3 lab/sound/steps.py --files FOLDER` writes six sound files with eight walking and twelve running steps each. The output is in `lab/results/s12-steps.txt`.

## Related pages

- [[Lab]]
- [[Procedural sound effects|Background/Procedural sound effects]]
- [[Sounds from physics|Background/Sounds from physics]]
- [[The bear|Broken Friends/The bear]]

## Sources

- The runs of December 28, 2026.
- `plan/inbox.md` in the repo `nowmichaelclark/brokenfriends` at commit d218014, for the planned sounds.
