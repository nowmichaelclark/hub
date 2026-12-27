# Cameras that glide

**Cameras that glide** is an experiment on the scenes of Bent Fables (December 28, 2026). A note in the project says that a moving camera must glide, with no pulse, because Mikey sees each shake. A camera with linear keys changes its speed at each key in one moment. The question was how often that shows, and if a smooth curve through the same keys cures it. The answer is no: most scenes glide already, so a new tool is not worth it.

## The test

All 119 scenes with the name `quiet-` at commit a07dc0d. The speed of the picture on the screen was compared just before and just after each inner key of the camera. A jump counts if the speed changes by more than a fifth and by more than 10 pixels a second, in a frame 2,880 pixels wide.

It was worth it if a third of the scenes with a moving camera had such jumps, and if the cure took away nine in ten of them. The cure was a monotone cubic curve through the same keys, written as plain linear keys again.

## Results

| | |
|---|---|
| Scenes with a camera that moves | 78 of 119 |
| With a jump of speed | 13 (17%), goal a third |
| With a full stop between two moves | 10 |
| Jumps left after the cure | 217 of 242, goal a tenth |

- **The scenes of the last weeks are smooth.** Their scripts write a key many times a second along a curve, so each change is small.
- **The cure failed too.** This curve keeps the speed whole but not the change of speed, and keys rounded to a tenth of a pixel add small steps of their own.
- **The scenes to look at by hand:** `quiet-snow-story` has 136 jumps, up to 178 pixels a second. After it come `under-leaves`, `lily-eye`, `snow-wood` and `hollow-log`, with small ones of 21 to 45. If the camera of the snow story is meant to walk, its shake may be wanted.
- **Stops between two moves** are in ten older scenes with smooth keys, such as `attic`, `bee`, `kettle` and `quay`. They may be pauses on purpose.

The test counted the camera alone. The skunk film moves its rows of leaves and not its camera, so it is not in these numbers. How a scene feels was not judged.

## Repeat it

`python3 lab/motion/camera.py` with the folder of a clone of Bent Fables. The output is in `lab/results/m10-camera.txt`.

## Related pages

- [[Lab]]
- [[New methods for motion|Bent Fables/New methods for motion]]
- [[Landings on the beat|Lab/Landings on the beat]]

## Sources

- The run of December 28, 2026, with Bent Fables at commit a07dc0d, and `tools/shots/README.md` there.
