# Leaves that flutter

**Leaves that flutter** is an experiment on the falling leaves of Bent Fables (December 27, 2026). Leaves that follow the physics of a falling strip swing, stop, rise a little and swing back, where today's leaves slide down a smooth wave at one speed. The look changes much. The price is four times as many keys in the scene file, more than the limit set beforehand.

## The question

The yes was fixed beforehand: the speed varies as in a real fall, a leaf rises for part of the time, at most three times the keys of today, and no time worth naming to make them.

## How it was made

A small Rust program holds a copy of the rule in `effects.rs` and beside it the model of [[Falling leaves and paper|Background/Falling leaves and paper]]. Each leaf draws its kind from the seed: three in four flutter (`I` from 1.02 to 1.15), the others tumble (1.24 to 1.32). Lighter kinds than that swing too fast once they fall at the pace of a scene, which only a look at the pictures showed. The unit of length is half a leaf. The time is set so that a fall lasts as long as today. A path is then thinned to straight keys, no farther than 20 pixels from the true one on a picture 2,880 pixels wide.

## Results

12 seeds with 16 leaves for 20 s at 30 drawings a second.

| | Now | Falling strip |
|---|---|---|
| Fast against slow moments (95th to 5th percentile of the speed) | 1.3 times | 6 times |
| Part of the time a leaf rises | 0 | 30% |
| Largest turn between two drawings | 3° | 12° |
| Keys a leaf a second, 12 px off at most | 2.1 | 10.6 |
| 20 px | 2.1 | 9.1 |
| 30 px | 2.1 | 7.3 |
| Time to make 16 leaves for 20 s | 8 µs | 3.3 ms |

The time is spent once, when the effect is added. The keys stay in the file: a scene with 16 leaves for 20 s gets about 2,900 instead of 670. At 15 drawings a second the largest turn is 24° a drawing, so such a scene looks better at 30.

## For the app

Worth it if Mikey likes the look: a clip with both kinds side by side, and a sheet that follows single leaves, went to him. The way around the keys is to write one path for each kind of leaf and let many leaves share it, which needs a change of the scene format. That was not tried.

## Repeat it

`cargo build --release` in `lab/motion/leaves`, then `python3 lab/motion/leaves.py`, or with the path of the Bent Fables repo and a folder for the clip. The output is in `lab/results/m1-leaves.txt`.

## Related pages

- [[Lab]]
- [[New methods for motion|Bent Fables/New methods for motion]]
- [[Falling leaves and paper|Background/Falling leaves and paper]]

## Sources

- Bent Fables at commit 50ce9c1: `src/effects.rs` and the leaves in `assets/`.
