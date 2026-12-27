# Falling leaves and paper

---

**Falling leaves and paper** do not drop straight down. Depending on their size, weight and shape, they swing from side to side, turn over and over while gliding off to one side, or change between the two without a pattern. A very simple object thus shows chaotic behavior, and physicists have filmed and modeled it in detail.

A model of 2005 with six numbers reproduces the main ways of falling. It treats the leaf as a thin flat strip seen from the side and gives the lift and drag of the air by short formulas in place of a flow simulation. One number, the moment of inertia compared with that of the air, decides which way the strip falls. This is cheap enough to run for hundreds of leaves, and it repeats exactly from the same start.

| **Falling leaves and paper** | |
|---|---|
| Type | Motion of a thin plate in air |
| Main ways of falling | Fluttering, tumbling, a mixture, chaos, steady |
| Deciding number | `I* = (density ratio) x (thickness / width)` |
| State | Two speeds, spin, angle and place |
| Fluttering | `I*` below about 1.2 in the model |
| Tumbling | From about 1.2 to 1.5 |

**Contents**

- 1 Ways of falling
- 2 A model in six numbers
  - 2.1 The equations
  - 2.2 What each `I*` gives
  - 2.3 From the model to a real leaf
- 3 What the eye sees
- 4 In animation
- 5 Limits
- 6 See also
- 7 References

## Ways of falling

Anders Andersen, Umberto Pesavento and Jane Wang filmed thin aluminum strips falling in water, and published measurements, simulations and a model in the Journal of Fluid Mechanics in 2005. A strip that was thin for its width fluttered: it swung from side to side while it sank. A thicker one tumbled, turning over always in the same direction and moving off to the side.[1] Between them lay strips that did both, with no fixed pattern.[1]

Disks and real leaves have more ways, because they can also move in circles. A master's thesis on animation at the Japan Advanced Institute of Science and Technology sorts them into six: steady, fluttering, chaotic, tumbling, and two kinds of spiral.[2]

## A model in six numbers

### The equations

The model follows the strip in its own frame. `vx` is the speed along the strip, `vy` the speed across it, `w` the spin and `a` the angle to the ground. All are pure numbers: lengths are measured in half widths of the strip, and speeds in units of `U = sqrt((density ratio - 1) x g x half thickness)`.[3]

*The model for a very thin strip, in pseudocode[3]*

```text
V = sqrt(vx^2 + vy^2) + tiny
G = 2/pi * (-1.2*vx*vy/V + pi*w)                           lift
D = 1/pi * (1.4 - (vx^2 - vy^2)/(V^2)) * V                 drag
dvx = ((I+1)*w*vy - G*vy - sin(a) - D*vx) / I
dvy = (  -I*w*vx  + G*vx - cos(a) - D*vy) / (I+1)
dw  = (-vx*vy - (0.2 + 0.2*|w|)*w) / (I/4 + 1/8)
da  = w
dx  = vx*cos(a) - vy*sin(a)          place on the screen, y up
dy  = vx*sin(a) + vy*cos(a)
```

`I` is the number `I*`. The first part of the lift is that of a wing, and the second comes from the spin. The `1` that is added to `I` is the air that the strip must push out of its way when it moves flat side first.[3] The values 0.2 set how fast the spin dies away; the authors chose them by hand, and the others come from earlier experiments and theory.[3]

The equations should be stepped with a method of the fourth order (Runge-Kutta). A step of 0.1 to 0.2 units is short enough, because one swing takes about 16.

### What each `I*` gives

With these constants the authors found the following.[3]

| `I*` | Way of falling |
|---|---|
| 1.1 | Regular fluttering |
| 1.4 | Regular tumbling |
| 1.45 | Tumbling, where every second turn is the same |
| 1.6 | Fluttering and tumbling in a regular mixture |
| 1.8 to 2.8 | Chaos: small differences at the start grow |
| 3.0 | Small swings, nearly flat |

The change from fluttering to tumbling comes at 1.219. Just below it, each swing takes longer and longer, because the strip almost stands on its edge before it falls back.[3]

### From the model to a real leaf

`I*` is the density of the leaf divided by that of the air, times its thickness divided by its width.[3] A sheet of paper with 800 kg per cubic meter, 0.1 mm thick and 5 cm wide, in air of 1.2 kg per cubic meter, has `I* = 667 x 0.002 = 1.3`, close to the border. Its unit of speed `U` is about 0.57 m/s and its unit of time, half the width divided by `U`, about 0.044 seconds, so that one swing takes about 0.7 seconds. Small changes of size or of dampness decide between fluttering and tumbling, and leaves from one tree do both.

## What the eye sees

The main mark of fluttering is its uneven speed. In the experiment the strip glided down fast in the middle of each swing. At the turning points it nearly stopped, its center rose a little, and it turned quickly; the path has sharp corners there and not the round ones of a pendulum.[1] A tumbling strip also rises for a moment after a long glide.[1] A sine wave added to a steady fall has none of this.

## In animation

The thesis from Japan built an animation system on these findings. It stores about 1,200 short pieces of path that were made with the equations and with simple waves, and picks the next piece with a table of chances for going from one way of falling to another. Wind is added as noise. It ran at about 50 frames a second on a desktop computer of its time.[2] Student work is cited here only as an example of a design.

With today's machines the pieces are not needed: each leaf can solve its own equations. For a scene with a fixed length, the paths can also be computed once and stored as a few key positions for each swing. Leaves should differ in `I*` and in the starting angle, so that some flutter and some tumble. A slow turn around the vertical axis and a drift with the wind give the third dimension.

## Limits

- **Two dimensions.** The model has no spirals. Disks, seeds with wings and curled leaves need more.
- **Constants fitted to one case.** The spin constants depend on size and speed.[3]
- **The mixed range.** Between the pure ways, the simulated strips and the real ones agree in kind but not path by path.[1]
- **Stiff plates only.** A soft leaf bends as it falls.

## See also

- [[Timing of natural movement|Background/Timing of natural movement]]
- [[Buoyancy and drag in game physics|Background/Buoyancy and drag in game physics]]
- [[Cutout animation|Background/Cutout animation]]
- [[Fixed timesteps|Background/Fixed timesteps]]
- [[Pink noise and smooth randomness|Background/Pink noise and smooth randomness]]
- [[Divergence-free noise|Background/Divergence-free noise]]

## References

1. Andersen, A.; Pesavento, U.; Wang, Z. J. (2005). ["Unsteady aerodynamics of fluttering and tumbling plates"](https://doi.org/10.1017/S002211200500594X). *Journal of Fluid Mechanics*. 541: 65–90. doi:10.1017/S002211200500594X. Authors' copy read.
2. Xie, H. (2012). ["Realistic Motion Synthesis of Free Falling Behaviours"](http://hdl.handle.net/10119/10472). Master's thesis. Japan Advanced Institute of Science and Technology.
3. Andersen, A.; Pesavento, U.; Wang, Z. J. (2005). ["Analysis of transitions between fluttering, tumbling and steady descent of falling cards"](https://doi.org/10.1017/S0022112005005847). *Journal of Fluid Mechanics*. 541: 91–104. doi:10.1017/S0022112005005847. Authors' copy read.
