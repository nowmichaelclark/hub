# Landscape evolution solvers

---

In geomorphology and computer graphics, **landscape evolution solvers** are numerical methods that compute how land changes shape over thousands to millions of years, as it rises and as rivers, landslides and creeping soil wear it down. Most of them solve one short equation, the stream power law, on a grid of heights. The plain way takes many small steps. Work since 2013 has replaced those steps with a formula that is solved once per cell, in the right order, however long the time step is.

For generated terrain this matters because the result has what noise lacks: valleys that branch, rivers that all reach the edge, and slopes that flatten downstream. The newest methods, from 2024 to 2026, jump to any chosen time with a closed formula, find the drainage on a graphics card in milliseconds, or carry water, sediment and debris with random particles so that rivers also meander and braid. This page gives the formulas and the order of the work. The processes themselves are described in [[Terrain erosion|Background/Terrain erosion]].

**Contents**

- 1 The equation
- 2 The steady state in one pass
  - 2.1 The chi coordinate
- 3 The implicit step
  - 3.1 Order of the cells
  - 3.2 The update
  - 3.3 Closed hollows
- 4 Any time in one formula
- 5 Slopes between the rivers
- 6 From coarse to fine
- 7 Graphics cards
- 8 Random particles with momentum
- 9 Ice
- 10 Choosing a method
- 11 See also
- 12 References

## The equation

The height `z` of a point changes by uplift minus river erosion: `dz/dt = U - K * A^m * S^n`. Here `U` is the speed at which the ground rises, `K` says how easily the rock wears, `A` is the area that drains through the point, `S` is the slope along the flow, and `m` and `n` are exponents.[1] The slope can be written as the height difference to the receiver, the neighbor that takes the water, divided by the distance to it.

Solvers for graphics set `n = 1`, because the equation is then linear in the height.[2][3] Petros Tzathas and others used `m = 0.4`, an uplift of 0.001 meters per year and a `K` of 0.00002 in units of meters and years.[2] Only the ratio of `U` to `K` and the exponents decide the final shape.[1] With `n = 1`, the value of `K` and the drained areas set how long it takes to form.[4]

## The steady state in one pass

If uplift and erosion balance everywhere, the height stops changing and the slope follows from the area alone: `S = (U / K)^(1/n) * A^(-m/n)`.[1] Rivers are therefore steep near their source, where the area is small, and flat near the mouth. The height of any point is the sum of these slopes along the path from the outlet up to the point.[1]

With `n = 1` the sum can be done in one pass over the cells, from the outlets upward: `z(c) = z(r) + U(c) * d / (K * A(c)^m)`, where `r` is the receiver of the cell `c` and `d` the distance between them.[4] Philippe Steer built a two-dimensional solver on this idea in 2021. One pass is not enough, because the new heights send the water along new paths. The drainage is found again and the pass repeated until the ridges stop moving.[4] In his example of about 40,000 points the shape was stable after 127 rounds, and the number of rounds grew with the square root of the number of points.[4]

### The chi coordinate

J. Taylor Perron and Leigh Royden introduced a stretched distance along a river, written with the Greek letter chi: the sum over the path of `(A0 / A)^(m/n) * d`, where `A0` is any fixed area.[1] Plotted against chi, a river in balance is a straight line, and its slope gives the steepness `(U / (K * A0^m))^(1/n)`.[1] Side streams with the same uplift and rock fall on the same line.[1] A bend in the line can show a change of rock or uplift, or a river that is not yet in balance.[1]

## The implicit step

A plain time step uses the old slopes, and it must be short or the heights start to swing. An implicit step uses the new, still unknown height of the receiver instead. Jean Braun and Sean Willett published a scheme of this kind in 2013, known as FastScape, whose cost grows only in proportion to the number of cells.[5]

### Order of the cells

The trick is the order. Each cell depends only on its receiver, so the receiver has to be finished first. Braun and Willett sort the cells into a stack, which visits each drainage tree from its outlet upward.[6] Richard Barnes instead builds levels: first all outlets, then the cells that drain into them, then the next.[6] The cells of one level do not depend on each other, so many processor threads can work on a level at once. On a grid of 10,000 by 10,000 cells his version for a graphics card was 43 times as fast as the older method on one processor thread, and his best processor version 13 times.[6]

### The update

With `n = 1` each cell needs one line. The factor is `k = K * dt * A^m / d`, and the new height is a weighted mean of the raised old height and the new height of the receiver:[3]

```text
repeat for each time step:
    find the receiver r[c] and distance d[c] of each cell
    order the cells so that r[c] comes before c
    A[c] = cell area, for all c
    for c in reverse order:   A[r[c]] += A[c]
    for c in order:
        if r[c] == c:  keep z[c]          (an outlet)
        else:
            k    = K * dt * A[c]^m / d[c]
            z[c] = (z[c] + U*dt + k * z[r[c]]) / (1 + k)
```

While the drainage stays fixed, the result always lies between the two heights, so the heights do not swing. The documentation of Landlab, a library for such models, says that the steady state is right at any length of step and that the land on the way there depends on it. It still warns that very long steps can become unstable.[5] For a slope exponent other than one, the cell needs a few rounds of Newton's method.[6] The accumulation of the area is the same step as in [[flow accumulation|Background/Flow accumulation]].

### Closed hollows

The order breaks down where water has no way out. Guillaume Cordonnier, Benoît Bovy and Jean Braun solved this in 2019 without filling the ground.[7] They treat each hollow as one node of a graph, link neighboring hollows through their lowest passes, and keep only the links of the cheapest tree that joins all of them. The flow inside a hollow is then turned around, so that it runs from the bottom over the pass.[7] Its cost also grows in proportion to the number of cells.[7] [[Depression filling|Background/Depression filling]] describes the older way.

## Any time in one formula

Tzathas, Boris Gailleton, Steer and Cordonnier solved the equation for a chosen time in 2024.[2] A change at the mouth of a river moves upstream as a wave with the speed `a = K * A^m`. The time that it needs from the outlet to a point is the response time `tau`, the sum of `d / a` along the path.[2][4]

If more time than `tau` has passed, the point has reached its steady height. If less has passed, the wave from the outlet has not arrived. The point then remembers the old land at the place where a wave that reaches it now would have started, plus the uplift gathered on the way:[2]

`z(x, t) = z0(D) + sum from D to x of (U / a) * d`

Here `z0` is the starting terrain and `D` is the place downstream for which the wave time from `D` to `x` is exactly `t`. If there is no such place, `D` is the outlet.[2] A single number thus chooses the age of the land.[2]

The drainage still changes with the heights, so rounds are needed. The authors start on a coarse grid and refine it, with four or five levels and five or six rounds on each.[2] A terrain of 512 by 512 points took 1.8 seconds on a processor, in Python, against 55.5 seconds for a step-by-step simulation. At 2,048 by 2,048 points it was 34 seconds against about 80 minutes.[2] The authors warn that valleys can jump when the time changes a little, and that deposits of sediment and an exponent `n` other than one do not fit the formula.[2]

## Slopes between the rivers

The stream power law has no smallest valley. On a fine grid it cuts a channel into every cell unless another process takes over on small areas. Soil creep does this in nature. Tzathas and others fold it into the same solver through the speed: `a = K * A^m + (Kh / C) * A^(-h)`, with `h = 0.6` and `C` about 1.5.[2] The second part is large where the area is small, so hills stay smooth there, and it fades as the area grows. The exponent comes from Hack's law, which links the length of a river to its area ([[River network laws|Background/River network laws]]).

Landslides are a limit on the slope. Where the ground is steeper than a critical slope, about 0.57 (30 degrees), the speed gets another constant part.[2] Steer uses simpler zones, with separate values of `K` and `m` for rivers, small valleys and hillslopes, split by area.[4]

## From coarse to fine

Water needs many rounds to find its way across a large grid, because a change travels only from cell to neighbor. A coarse grid has few cells, so its main rivers settle in little time. The coarse land is then enlarged and only corrected on the next finer grid. Tzathas and others shift the points by up to a quarter of a cell as they enlarge, which hides the coarse steps.[2] They also choose the receiver at random, with a higher chance for a steeper drop, to avoid straight rivers along the axes of the grid. The random numbers are drawn once and kept, so the result can be repeated.[2]

Hugo Schott and others built a tool on the same principle in 2024. It enlarges a coarse terrain drawn by an artist and applies stream power, thermal erosion and deposition at each scale, so the fine valleys agree with the coarse ones.[8]

## Graphics cards

The order from outlet to source looks impossible to split into parallel work. Aryamaan Jain and others found a way in 2024, with a method called FastFlow.[3] Every leaf of the drainage tree hands its water to its receiver and leaves the tree, and a cell with a single donor is skipped over by joining its neighbors directly. The number of rounds then grows with the logarithm of the number of cells instead of the length of the longest river.[3] The heights are solved with the same trick, since a chain of updates of the form `z = p * z(receiver) + q` can be merged in pairs.[3]

On an Nvidia RTX A6000, a workstation card, ten rounds of erosion on 512 by 512 cells took 0.1 seconds, against 2.6 seconds for an earlier processor method, and 200 rounds on 2,048 by 2,048 cells took less than 10 seconds.[3] The method handles one receiver for each cell and `n = 1` only.[3]

## Random particles with momentum

All methods above let water follow the slope. Nicholas McDonald and Cordonnier dropped that rule in a paper of July 2026.[9] They treat water, sediment, debris and even the speed of the flow as quantities that are carried along and lost at some rate on the way. The amount that passes a point is then a sum over everything upstream, each part weakened by the loss since it started. Such a sum can be estimated with random samples.[9]

A particle starts at a random place. Its load is the local source divided by the chance of starting there. It moves in steps along the current velocity, adds its load to each cell that it crosses, and multiplies the load by `exp(-R * step / speed)`, where `R` is the rate of loss. It stops when the load is negligible. At the end, each cell divides its sum by the number of particles and by the flow out across its edges.[9] Because the speed is itself carried by the flow, water has momentum and does not turn at once with the ground.[9]

The authors show meanders, braided rivers, deltas and the scars of debris flows. They say that earlier methods for large areas miss meanders and braided channels.[9] One round took 51 milliseconds on 1,024 by 1,024 cells with a GeForce RTX 5070 Ti, and whole scenes took between 41 and 204 seconds.[9] They also name limits. The noise of the sampling has to be smoothed over time, lakes are not modeled, short time steps are needed because the heights are updated explicitly, and flat rivers keep shifting and never fully settle.[9]

## Ice

Rivers cut valleys shaped like a V, and glaciers widen them to a U. The river equation cannot do this, because ice fills the valley and grinds its walls. Guillaume Cordonnier and others added glaciers in 2023.[10] Snow gathers above a certain height, the ice flows downhill as a very thick fluid, and rock is worn away by a power of the speed at which the ice slides over it. A second term removes blocks where the slope faces along the flow.[10] Ice comes first in each step, then the slopes that are free of it, then rivers and debris.[10]

Computing the speed of the ice is the expensive part. A small neural network learns it during the simulation by lowering the energy that the true flow would have, without any training data, which was about 50 times faster than lowering the same energy directly.[10] A terrain of 512 by 512 cells still took 3.7 minutes and one of 1,024 by 1,024 cells 9.8 minutes.[10] The results have valleys that hang above others, bowls below the peaks, sharp crests, and lakes in hollows that the ice dug.[10] Moraines, the walls of rubble at the ends of glaciers, are missing because the rubble is not tracked.[10]

## Choosing a method

*Solvers for stream power landscapes, with figures from the papers cited in the sections above.*

| Method | Needs | Gives | Main limit |
|---|---|---|---|
| Steady state in one pass | a processor | mature ranges; tests with chi | many rounds for the drainage |
| Implicit step | a processor | any start, uplift or rock map | the drainage is found again at each step |
| Closed formula in time | a processor | a time slider | valleys jump; no deposits |
| Tree contraction (FastFlow) | a graphics card | the same as the implicit step, faster | one receiver; `n = 1` |
| Particles with momentum | a graphics card | meanders, braids, debris | sampling noise; 40 seconds to several minutes |

The papers on the last two do not say whether two runs, or two graphics cards, agree in every bit.[3][9] [[Floating-point determinism|Background/Floating-point determinism]] explains why that is not a given.

## See also

- [[Erosion-like noise|Background/Erosion-like noise]]
- [[Procedural rivers and lakes|Background/Procedural rivers and lakes]]
- [[Checking generated worlds|Background/Checking generated worlds]]
- [[Landscape types and their sizes|Background/Landscape types and their sizes]]

## References

1. Perron, J. Taylor; Royden, Leigh (2012). ["An integral approach to bedrock river profile analysis"](https://dspace.mit.edu/handle/1721.1/75359). *Earth Surface Processes and Landforms*. doi:10.1002/esp.3302.
2. Tzathas, P.; Gailleton, B.; Steer, P.; et al. (2024). ["Physically-based Analytical Erosion for fast Terrain Generation"](https://diglib.eg.org/items/0a412929-2e29-4bcb-a597-1a4b2cc558e2). *Computer Graphics Forum*. 43 (2): e15033. doi:10.1111/cgf.15033.
3. Jain, A.; Kerbl, B.; Gain, J.; et al. (2024). ["FastFlow: GPU Acceleration of Flow and Depression Routing for Landscape Simulation"](https://diglib.eg.org/handle/10.1111/cgf15243). *Computer Graphics Forum*. doi:10.1111/cgf.15243.
4. Steer, Philippe (2021). ["Short communication: Analytical models for 2D landscape evolution"](https://esurf.copernicus.org/articles/9/1239/2021/). *Earth Surface Dynamics*. 9: 1239–1250. doi:10.5194/esurf-9-1239-2021.
5. ["FastscapeEroder"](https://landlab.readthedocs.io/en/latest/generated/api/landlab.components.stream_power.fastscape_stream_power.html). *Landlab documentation*. Retrieved December 27, 2026.
6. Barnes, Richard (2019). ["Accelerating a fluvial incision and landscape evolution model with parallelism"](https://doi.org/10.1016/j.geomorph.2019.01.002). *Geomorphology*. doi:10.1016/j.geomorph.2019.01.002.
7. Cordonnier, G.; Bovy, B.; Braun, J. (2019). ["A versatile, linear complexity algorithm for flow routing in topographies with depressions"](https://esurf.copernicus.org/articles/7/549/2019/). *Earth Surface Dynamics*. 7: 549–562. doi:10.5194/esurf-7-549-2019.
8. Schott, H.; Galin, E.; Guérin, E.; et al. (2024). ["Terrain Amplification using Multi-Scale Erosion"](https://h-schott.github.io/p/mserosion). *ACM Transactions on Graphics*. 43 (4): 145. doi:10.1145/3658200.
9. McDonald, Nicholas; Cordonnier, Guillaume (July 2026). ["Stochastic Geomorphological Transport for Terrain Erosion Simulation"](https://doi.org/10.1145/3811336). *ACM Transactions on Graphics*. 45 (4): 78. doi:10.1145/3811336.
10. Cordonnier, Guillaume; Jouvet, Guillaume; Peytavie, Adrien, et al. (2023). ["Forming Terrains by Glacial Erosion"](https://doi.org/10.1145/3592422). *ACM Transactions on Graphics*. 42 (4): 61. doi:10.1145/3592422.

*Categories: Procedural generation | Terrain algorithms | Geomorphology*
