# Automatic anticipation and follow-through

---

**Automatic anticipation and follow-through** are produced by formulas that take a plain movement and add what an animator would draw around it: a small move the wrong way before the start, a swing past the end, and loose parts that arrive late. Animators use these effects to make a movement clear and to show weight. Several of them can be computed from the movement alone.

Three kinds of formula are in use. A filter exaggerates the changes of speed in a finished curve. A spline built from the equation of a spring swings between the poses that the animator has set. And springs or simple offsets drive hair, tails and ears from the motion of the body. The filter and the spline need to know what comes next, so they suit planned scenes. The springs need only the past and suit games.

| **Automatic anticipation and follow-through** | |
|---|---|
| Cartoon animation filter | 2006, one filter for all effects, needs the future |
| Wiggly splines | 2008, a spline that swings like a spring |
| Follow and collision rigs | 2017, springs for layered 2D figures |
| Velocity skinning | 2021, bends a surface from its speed alone |
| Cost | From a few operations a value to a small linear system |

**Contents**

- 1 The cartoon animation filter
  - 1.1 The formula
  - 1.2 Squash and stretch from the same filter
  - 1.3 Contacts
- 2 Splines that swing
- 3 Parts that arrive late
  - 3.1 A chain with a delay
  - 3.2 Springs for layered figures
  - 3.3 Offsets from speed
- 4 Bending a flat picture
- 5 Choosing a method
- 6 See also
- 7 References

## The cartoon animation filter

### The formula

Jue Wang, Steven Drucker, Maneesh Agrawala and Michael Cohen presented the filter at SIGGRAPH in 2006. It subtracts from a motion a smoothed copy of its own acceleration.[1] Before a start the acceleration points forward, so the result first moves back. At a stop the acceleration points backward, so the result runs past the end and returns.

A form that is easy to set uses a width `s` in seconds and a strength `A` without a unit:

```text
G(u)  = exp(-u^2 / (2*s^2)), scaled so that the sum over all samples is 1
K(u)  = (u^2/s^2 - 1) * G(u)          the second derivative of G, times s^2
K     = K - average of K              so that a still value stays still
y(t)  = x(t) - A * sum over u of K(u) * x(t - u)       u from -4s to 4s
```

In the paper, the width is chosen for each moment from the main frequency of the motion within a window of 32 frames, so that slow and fast parts are both exaggerated, and only the strength is left to the user.[1] For recorded human motion the authors filtered each of 43 joint angles separately.[1]

### Squash and stretch from the same filter

If the filter is applied a little earlier to the front of an object and a little later to its back, the object stretches as it speeds up and is squashed as it stops. The shift of each point is the product of its place along the acceleration and the size of the acceleration. A scale at right angles to it keeps the area about the same.[1]

### Contacts

A filter knows nothing about the floor. A foot that stood still begins to slide, because the body above it now moves differently. The authors moved the whole figure so that the standing foot stays in place, and note that an inverse kinematics step after the filter would do better.[1] They call the filter not satisfactory for careful hand-made animation and suggest it for quick previews and for games.[1]

## Splines that swing

An ordinary smooth curve through key poses is the one that bends least: it makes the sum of the squared acceleration as small as possible. Michael Kass and John Anderson of Pixar put the equation of a damped spring in the place of the acceleration:[2]

```text
make the sum over time of (x'' + g*x' + k*x)^2 as small as possible,
with x fixed at the key poses
```

With `g = 0` and `k = 0` this is the ordinary spline. With a spring constant the curve swings between the keys at its own frequency, and still passes exactly through each of them.[2] For a series of `n` samples the best curve comes from a linear system with only five numbers in each row, so the time grows with `n` and not faster.[2]

The second idea is to use complex numbers. The solution then has a size and an angle at each moment, and turning the angle gives the same swing, shifted in time. The parts of a tail take the same curve, each with a little more shift than the one before, and the tail follows through as a wave.[2] The amount of the shift sets the character: with none a belly looks stiff, and with much it seems full of water.[2]

## Parts that arrive late

### A chain with a delay

The simplest follow-through gives each part of a chain the angle that its parent had a moment ago, made smaller or larger by a factor. A delay is not a true phase shift; Kass and Anderson note that it would have to change with the speed of the motion.[2] For a swing at one steady rate the two are the same.

### Springs for layered figures

Nora Willett and colleagues built a system for puppets made of 2D layers, shown at UIST in 2017. A person moves the main part live, and springs move the rest. A trailing part follows the path that its root has taken, held to it by springs so loose that it can drift, because a part that kept exactly to the path looked wrong.[3] Other rigs pull a part back to its rest shape, or keep a skirt outside of a leg with a chain of thin plates. Eight people tried it and rated it well, but found the names and ranges of the settings confusing.[3]

### Offsets from speed

Velocity skinning, by Damien Rohmer and colleagues in 2021, keeps no memory at all. Each point of a surface is pushed against the speed of its bone, `-c x speed`, and turned back by an angle that grows with the speed of rotation. A point farther from the joint moves farther, so an ear or a tail bends in a curve.[4] A second formula stretches a part along its speed and narrows it across. The method runs in one pass on the graphics card and took about twice the time of plain skinning in the authors' tests. It ignores acceleration, so nothing swings after a stop.[4]

## Bending a flat picture

A paper part that should bend, such as a tail or a blade of grass, needs a map from the straight picture to the bent one. Scott Schaefer, Travis McPhail and Joe Warren gave a closed formula for this. Each point of the picture is turned and moved like a rigid body, by the turn and shift that best fit nearby control points, where near points count more.[5] For a point `v`, control points `p[i]` and their new places `q[i]`, in two dimensions with complex numbers:

```text
w[i] = 1 / |p[i] - v|^2
pm   = sum(w*p) / sum(w);   qm = sum(w*q) / sum(w)
r    = sum over i of w[i] * (q[i] - qm) * conj(p[i] - pm)
new place of v = qm + (v - pm) * r / |r|
```

A grid of 100 by 100 points took about 3 ms on a processor of 3 GHz.[5] The formula does not know which parts of the picture belong together, so two legs that stand close pull on each other, and strong bends fold the picture over itself.[5]

## Choosing a method

- **A planned scene, with keys.** The filter or the swinging spline. The result can be written back as ordinary keys, so the player needs nothing new, and the same input gives the same keys.
- **A live character.** Springs for loose parts. True anticipation is not possible without a delay, because the program does not know the next command. Games hide a short delay in the first frames of a jump or a blow.
- **Quiet scenes.** Low strength, or none. Overshoot reads as comic or elastic, and a heavy or calm figure does not have it.

## See also

- [[Plush squish and secondary motion|Background/Plush squish and secondary motion]]
- [[Timing of natural movement|Background/Timing of natural movement]]
- [[Springs and smoothing|Background/Springs and smoothing]]
- [[Cutout animation|Background/Cutout animation]]
- [[Game feel and juice|Background/Game feel and juice]]

## References

1. Wang, J.; Drucker, S. M.; Agrawala, M.; et al. (2006). ["The Cartoon Animation Filter"](https://doi.org/10.1145/1141911.1142010). *ACM Transactions on Graphics (SIGGRAPH 2006)*. doi:10.1145/1141911.1142010. Authors' copy read.
2. Kass, M.; Anderson, J. (2008). ["Animating Oscillatory Motion With Overlap: Wiggly Splines"](https://graphics.pixar.com/library/WigglySplinesA). *Pixar Technical Memo* 06-06a. Pixar Animation Studios.
3. Willett, N. S.; Li, W.; Popović, J.; et al. (2017). ["Secondary Motion for Performed 2D Animation"](https://doi.org/10.1145/3126594.3126641). *UIST 2017*. doi:10.1145/3126594.3126641. Authors' copy read.
4. Rohmer, D.; Tarini, M.; Kalyanasundaram, N.; et al. (2021). ["Velocity Skinning for Real-time Stylized Skeletal Animation"](https://arxiv.org/abs/2104.04934). *Computer Graphics Forum*. 40 (2). Authors' copy.
5. Schaefer, S.; McPhail, T.; Warren, J. (2006). ["Image Deformation Using Moving Least Squares"](https://doi.org/10.1145/1141911.1141920). *ACM Transactions on Graphics (SIGGRAPH 2006)*. doi:10.1145/1141911.1141920. Authors' copy read.
