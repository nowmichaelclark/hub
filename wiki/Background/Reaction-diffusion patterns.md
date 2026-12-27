# Reaction-diffusion patterns

---

A **reaction-diffusion** system makes spots, stripes and mazes out of nearly nothing. Two substances spread at different speeds and change each other, and an even mixture breaks up into a pattern with a spacing of its own. Alan Turing proposed this in 1952 as a way in which a living body might get its form. Computer graphics uses it for the coats of animals, for skin, coral and lichen.

A few lines of code with two numbers give many kinds of pattern. The pattern needs no plan, joins itself around any shape and has even gaps, but it has to be computed as a whole and takes thousands of steps. It is therefore made while loading or ahead of time and stored as a picture.

**Contents**

- 1 Why a pattern appears
  - 1.1 The condition
  - 1.2 The spacing
- 2 The Gray-Scott model
  - 2.1 In code
  - 2.2 Kinds of pattern
- 3 Coats of animals
  - 3.1 Size and shape
  - 3.2 Rosettes and sharp edges
  - 3.3 Imperfect patterns
- 4 On a surface
- 5 Agents that lay trails
- 6 Cost and use
- 7 See also
- 8 References

## Why a pattern appears

### The condition

Let `a` and `b` be the small differences of the two substances from an even mixture. Near that state each changes at a rate that depends on both, through four numbers `m11, m12, m21, m22`, and both spread with the speeds `D1` and `D2`. For a wave with wave number `k`, the growth is decided by the matrix[1]

```text
M(k) = | m11 - D1 k^2     m12         |
       | m21              m22 - D2 k^2 |
```

Without spreading the mixture must be stable: `m11 + m22 < 0` and `m11 m22 - m12 m21 > 0`. A pattern grows if the determinant is negative for some `k`. This needs one substance that promotes itself, `m11 > 0`, a second that holds it back, `m22 < 0`, and[1]

`m11 D2 + m22 D1 > 2 * sqrt(D1 D2 (m11 m22 - m12 m21))`

It follows that the second substance must spread faster than the first. A bump then feeds itself close by and starves its surroundings, so the next bump can rise only some way off.

### The spacing

The determinant is lowest at `k^2 = (m11 D2 + m22 D1) / (2 D1 D2)`, and close to the threshold this is the wave that wins.[1] The spacing is `2 pi / k`. If both spreading speeds are multiplied by 4, the whole pattern becomes twice as large and otherwise stays the same. This is the knob for the size of the spots, and it may vary from place to place.

## The Gray-Scott model

### In code

The model that is used most has a food `U` that is supplied everywhere and a substance `V` that turns it into more of itself:[2]

```text
dU/dt = Du * lap(U) - U V^2 + F (1 - U)
dV/dt = Dv * lap(V) + U V^2 - (F + k) V
```

Here `lap` is the difference between the mean of the four neighbors and the cell, times four, divided by the cell size squared. John Pearson mapped its patterns in 1993 with `Du = 0.00002`, `Dv = 0.00001`, a time step of 1 and 256 cells across a square of side 2.5.[2] In units of cells these speeds are about 0.21 and 0.105. The plain method becomes unstable if `Du` times the time step reaches 0.25.

The even state with `U = 1` and `V = 0` is stable, so nothing happens without a push.[2] Pearson set a small square to `U = 0.5`, `V = 0.25` with one percent of noise, and the pattern spread from there over the grid in 10,000 to 20,000 steps.[2] Many small seeds over the whole picture fill it sooner, and their places are the random part of the result.

A second even state exists only if `F >= 4 (F + k)^2`, which follows from setting both rates to zero. Many of the well-known patterns lie just outside this range. There the linear test above does not apply, and the pattern lives only because it was started with a strong push.

### Kinds of pattern

Pearson described twelve classes.[2] They include spots that divide until they fill the plane, a regular hexagonal order, stripes that grow at their tips and turn away from one another, mazes, and restless states that never settle.[2] The two numbers `F` and `k` can vary over the picture, so that spots on the flank pass into stripes on the leg.

## Coats of animals

### Size and shape

James Murray explained in *Scientific American* what the size of the body does to such a pattern. On a very small body no pattern fits, and on a very large one it becomes so fine that it looks even. This may be why mice and elephants are plain and leopards are not.[3] On a narrow part, spots join into rings. A spotted animal can therefore have a striped tail, but a striped animal cannot have a spotted one.[3]

### Rosettes and sharp edges

Greg Turk made complex coats in several passes. For a cheetah, large spots form first, their cells are frozen, and small spots fill the space between them.[4] If the frozen cells are also reset, small spots gather around the large ones and give the rosettes of a leopard. For a giraffe, spots are made first and then stripes between them.[4]

Marcelo de Gomensoro Malheiros, Henrique Fensterseifer and Marcelo Walter let the skin grow while the pattern forms, by dividing one randomly chosen cell in every row, and then one in every column, into two equal cells.[5] The patterns then stretch, split and refill as on a young animal. A third equation pulls each value to one of two levels, which gives sharp edges.[5] A growing pattern of 18,000 cells and 12,000 steps took 6 seconds in Python.[5]

### Imperfect patterns

Computed coats look too clean. Siamak Mirfendereski and Ankur Gupta moved small hard disks, which stand for the color cells, along the slopes of the pattern in a study from 2026.[6] The disks crowd into the spots until they are packed, so the edges are grainy, the stripes vary in width and some break.[6] A cheaper imitation for a drawn or sewn animal is to place hairs or stitches at random and give each one the color found at its root.

## On a surface

A flat pattern wrapped around a body shows seams and stretches. The equations can run on the surface itself. Turk spread points evenly over the model by letting them push each other apart, gave each its Voronoi cell, and let the substances pass through the shared borders.[4] The same works on the corners of a triangle mesh, with a matrix that describes the spreading.[7] Spreading that is faster in one direction stretches the spots, and stripes can be made to start from chosen cells.[4]

## Agents that lay trails

Slime mold patterns come from another rule. Thousands of agents move over the surface. Each smells the trail in front, to the left and to the right, turns toward the strongest, and lays down more. The trail spreads and fades. This gives nets of veins. Jeffrey Layton, Faramarz Samavati and Adam Runions published a version for curved surfaces in 2026 whose result does not change with the size of the time step, with maps that steer it by attraction, direction and density.[7] It ran for tens of seconds to several minutes on a processor with 16 cores.[7]

## Cost and use

The work is cells times steps, and the needed steps rise with the square of the size of the spots in cells, because spreading is slow. It pays to compute a pattern with spots of about ten cells and to enlarge the smooth result, and only then to cut it at a level for sharp edges.

A tile with edges that wrap repeats without a seam. The result depends on the start and on every step, so a pattern for an endless ground cannot be computed at one point alone. For stripes or spots of that kind, [[phasor noise|Background/Noise from waves and impulses]] gives a similar look from a formula. [[Neural cellular automata|Background/Neural cellular automata]] learn a local rule that grows a given picture.

## See also

- [[Neural cellular automata|Background/Neural cellular automata]]
- [[Noise from waves and impulses|Background/Noise from waves and impulses]]
- [[Self-organized ground patterns|Background/Self-organized ground patterns]]
- [[Voronoi diagrams|Background/Voronoi diagrams]]

## References

1. ["Lecture 28"](https://web.mit.edu/8.592/www/lectures/lec28/lec28.pdf). Course 8.592. *Massachusetts Institute of Technology*. Retrieved December 27, 2026.
2. Pearson, John E. (1993). ["Complex Patterns in a Simple System"](https://ar5iv.labs.arxiv.org/html/patt-sol/9304003). *Science*. Read as the author's version, arXiv:patt-sol/9304003.
3. Murray, James D. ["How the Leopard Gets Its Spots"](https://www.math.ttu.edu/~anpeace/files/Math5354Papers/murray_SciAm.pdf). *Scientific American*. pp. 80–87.
4. Turk, Greg. ["Generating Textures on Arbitrary Surfaces Using Reaction-Diffusion"](https://faculty.cc.gatech.edu/~turk/my_papers/reaction_diffusion.pdf). University of North Carolina at Chapel Hill. Retrieved December 27, 2026.
5. Malheiros, Marcelo de Gomensoro; Fensterseifer, Henrique; Walter, Marcelo (2020). ["The leopard never changes its spots: realistic pigmentation pattern formation by coupling tissue growth with reaction-diffusion"](https://doi.org/10.1145/3386569.3392478). *ACM Transactions on Graphics*. 39 (4): 63. doi:10.1145/3386569.3392478.
6. Mirfendereski, Siamak; Gupta, Ankur (2026). ["Imperfect Turing patterns: Diffusiophoretic assembly of hard spheres via reaction-diffusion instabilities"](https://doi.org/10.1016/j.matt.2025.102513). *Matter*. 9 (1): 102513. doi:10.1016/j.matt.2025.102513.
7. Layton, Jeffrey; Samavati, Faramarz; Runions, Adam (2026). ["Controllable Intrinsic Surface Pattern Generation Using Slime Mold Simulations"](https://doi.org/10.1111/cgf.70324). *Computer Graphics Forum*. 45 (2): e70324. doi:10.1111/cgf.70324.

*Categories: Procedural generation | Mathematics | Animals*
