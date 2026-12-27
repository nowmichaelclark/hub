# River network laws

---

In geomorphology, **river network laws** are statistical rules that nearly all branching rivers follow, whatever their size, climate or rock. The length of a river grows with a fixed power of the area that it drains. The number of streams falls by a nearly constant factor from each order of size to the next. The slope falls as the area grows, and small drainage areas outnumber large ones by a power law. Because the exponents vary so little, they work as a test: a generated river system that misses them does not look or behave like a real one.

The same laws can also be used to build landscapes. Optimal channel networks are made by changing a random tree of streams until it loses as little energy as possible. Random trees with the right branching can be drawn directly from a simple recipe. With a slope for each stream, either kind can be turned into land with heights.

**Contents**

- 1 The laws
  - 1.1 Hack's law
  - 1.2 Areas and slopes
  - 1.3 Orders and side branches
- 2 Optimal channel networks
- 3 Random trees with the right branching
- 4 From a network to a landscape
- 5 Testing a generated network
- 6 See also
- 7 References

## The laws

### Hack's law

The length `L` of the main stream of a basin and its area `A` are linked by `L = C * A^h`. If basins of all sizes had the same shape, `h` would be 0.5. Measured values lie between about 0.5 and 0.7 in river systems around the world, according to Peter Dodds and Daniel Rothman.[1] An exponent above 0.5 generally means that basins grow longer and narrower with size.[1] Riccardo Rigon and others tied the exponent to the shape of the basins and to the distribution of the drained areas in 1996.[2]

### Areas and slopes

Choose a random place in a river basin. The chance that it drains more than some area falls as a power of that area, `P(A > a) ~ a^(-b)`, until the size of the whole basin is reached. For the Tanaro basin in Italy, about 3,000 square kilometers (1,160 sq mi), Andrea Rinaldo and others give `b` as about 0.44.[3] The exponents are not independent. In the notation of Dodds and Rothman, the density of areas falls with the exponent `2 - h`, which gives `b = 1 - h`.[1]

The slope of a stream falls as the area grows, roughly as `S ~ A^(-0.5)` in many river landscapes.[4] This is the same rule that the stream power law gives for land in balance, with the exponent `m/n` ([[Landscape evolution solvers|Background/Landscape evolution solvers]]).

### Orders and side branches

Streams without tributaries have order one. Where two streams of the same order meet, a stream of the next order begins. In river basins, each order has 4.1 to 4.8 times as many streams as the next, and streams of the next order are 2.1 to 2.7 times as long.[5] These are the Horton ratios for number and length.

Most tributaries do not meet a stream of their own size. They join a larger one from the side. The Tokunaga numbers count them: `T1` is the mean number of side branches one order smaller than the stream that they join, `T2` of those two orders smaller, and so on.[5] In a self-similar network each number is a fixed multiple of the one before, `Tk = a * c^(k-1)`.[5]

## Optimal channel networks

A river network can be seen as the answer to a task: drain every point of an area with the least loss of energy. Each cell of a grid sends its water to one neighbor, and the links together form a tree without loops. The loss is `E = sum of A^g` over all cells, with `g` near 0.5, where `A` is the area that drains through the cell.[4] An exponent below one rewards streams that join early, since one large river costs less than two half as large.[4]

The search is short.[4]

```text
start with any tree that joins all cells to the outlet
repeat:
    pick a random cell and point it to another random neighbor
    if this makes a loop: undo it and go on
    update A along the old and the new path downstream
    accept if E became smaller, otherwise accept with the chance
        exp(-(E_new - E_old) / T),   while T falls slowly
```

Rinaldo and his coauthors compare the ends of this search. If only changes that lower the energy are accepted, the search stops at a good but not perfect network, and its statistics match real rivers. Averaged over 128 such networks, the exponent of the areas was 0.43.[3] The best possible network, reached by very slow cooling, matches worse.[3][4] The authors take this as a sign that nature also finds only the nearest good solution.[4]

Two extremes show what the exponent does. With `g = 1`, the best networks are the most direct ones, and with `g = 0` every tree is equally good.[3] The same authors proved that the networks with locally smallest energy are also steady landscapes of the erosion equation, so the two views of a river system agree.[3][4]

A free package for the language R, OCNet, makes such networks for studies of river life.[6]

## Random trees with the right branching

Yevgeniy Kovchegov, Ilya Zaliapin and Efi Foufoula-Georgiou described a random tree with a single main parameter `c`, the critical Tokunaga model.[5] Its side branches follow `Tk = (c - 1) * c^(k-1)`. The Horton ratio for number is then `2c`, the one for length is `c`, and Hack's exponent is `log(c) / log(2c)`.[5] With `c = 2.3` the ratios are 4.6 and 2.3 and Hack's exponent is 0.55, all inside the measured ranges.[5]

A tree of order `K` is drawn from the outlet upward. Its lowest link gets a random length. At the upper end two trees begin. With the chance `1 / S`, where `S = 1 + T1 + ... + T(K-1)`, both have the order `K - 1`. With the chance `Ti / S`, one keeps the order `K` and the other is a side branch of the order `K - i`. The same is repeated for each of them, down to single links of order one.[5] The authors report trees with a million links within seconds.[5] The recipe gives the tree and its lengths but not a place on a map.

## From a network to a landscape

Given a network with the drained area at every cell, heights follow from the outlet upward: add the slope that belongs to the area, times the length of the step. OCNet uses the rule `S ~ A^(g - 1)` for this.[6]

Li Zhang and others published a fuller version in May 2026.[7] They grew random networks on a grid of about 350 by 300 pixels, set the river flow in proportion to the area, and took width, depth and slope from relations measured in gravel rivers. The slope falls with the flow to the power of 0.344. Each point of the hills gets its height from the nearest channel, with a slope of 0.10 over the distance to it.[7] The networks had a Hack exponent of 0.55 and an area exponent of 0.43.[7]

The authors compared how the heights are shared out, a curve called the hypsometric curve, with five British river basins. The generated curves were close to the mean but a little below it. They name the length and slope of the hills as values that were fitted and not derived, and say that landslides and finer gravel downstream are missing.[7] They also applied the method to imagined basins on Mars and Titan with the same network, to show how gravity and the sediment change the relief.[7]

## Testing a generated network

The laws are quick to compute once the [[flow accumulation|Background/Flow accumulation]] of a height map is known. A sum along each drainage path gives the longest stream above each cell, and a sort gives the share of cells above each area.

*Values of real river networks for a test, from the sources cited above.*

| Measure | How | Real networks |
|---|---|---|
| Hack's exponent `h` | slope of log length against log area | 0.5 to 0.7 [1] |
| Exponent of the areas `b` | minus the slope of log share against log area | 0.44 in the Tanaro basin [3] |
| Slope and area | slope of log slope against log area | about -0.5 [4] |
| Number ratio | streams of one order to the next | 4.1 to 4.8 [5] |
| Length ratio | mean length of one order to the one before | 2.1 to 2.7 [5] |

The limits of the grid need care. The smallest areas belong to hillslopes and not to rivers, and the largest are cut off by the edge of the map, so tests use the middle of each curve. Passing the test is also not proof of a good network. James Kirchner showed in 1993 that nearly all possible networks follow Horton's ratios, so that these ratios alone say little about how a network formed.[8] The areas and Hack's exponent are the sharper tests, because the most direct networks miss them.[3]

## See also

- [[Procedural rivers and lakes|Background/Procedural rivers and lakes]]
- [[River channel patterns|Background/River channel patterns]]
- [[Checking generated worlds|Background/Checking generated worlds]]
- [[Terrain erosion|Background/Terrain erosion]]
- [[Paths and trails on terrain|Background/Paths and trails on terrain]]
- [[Measuring terrain realism|Background/Measuring terrain realism]]

## References

1. Dodds, Peter Sheridan; Rothman, Daniel H. (2001). ["Geometry of river networks. I. Scaling, fluctuations, and deviations"](https://doi.org/10.1103/PhysRevE.63.016115). *Physical Review E*. 63: 016115.
2. Rigon, R.; Rodriguez-Iturbe, I.; Maritan, A.; et al. (1996). ["On Hack's law"](https://infoscience.epfl.ch/record/141478). *Water Resources Research*. 32 (11): 3367–3374. doi:10.1029/96WR02397.
3. Rinaldo, A.; Rigon, R.; Banavar, J. R.; et al. (2014). ["Evolution and selection of river networks: Statics, dynamics, and complexity"](https://pmc.ncbi.nlm.nih.gov/articles/PMC3932906/). *Proceedings of the National Academy of Sciences*. 111 (7): 2417–2424.
4. Rinaldo, A.; Banavar, J. R.; Maritan, A. (2006). ["Trees, networks, and hydrology"](https://doi.org/10.1029/2005WR004108). *Water Resources Research*. 42: W06D07. doi:10.1029/2005WR004108.
5. Kovchegov, Y.; Zaliapin, I.; Foufoula-Georgiou, E. (2022). ["Critical Tokunaga model for river networks"](https://arxiv.org/abs/2106.02991). *Physical Review E*. 105: 014301. doi:10.1103/PhysRevE.105.014301.
6. Carraro, L.; Bertuzzo, E.; Fronhofer, E. A.; et al. (2020). ["Generation and application of river network analogues for use in ecology and evolution"](https://pmc.ncbi.nlm.nih.gov/articles/PMC7391543/). *Ecology and Evolution*. 10: 7537–7550. doi:10.1002/ece3.6479.
7. Zhang, L.; Borse, D.; Singh, A.; et al. (May 20, 2026). ["Hydraulic geometry hypothesis allows reverse engineering of 3D quasi-equilibrium landscapes from 2D channel networks: Earth, Mars, Titan"](https://pmc.ncbi.nlm.nih.gov/articles/PMC13214052/). *Proceedings of the National Academy of Sciences*. 123 (21): e2513733123. doi:10.1073/pnas.2513733123.
8. Kirchner, James W. (1993). ["Statistical inevitability of Horton's laws and the apparent randomness of stream channel networks"](https://bibbase.org/network/publication/kirchner-statisticalinevitabilityofhortonslawsandtheapparentrandomnessofstreamchannelnetworks-1993). *Geology*. 21 (7): 591–594.

*Categories: Geomorphology | Networks | Procedural generation*
