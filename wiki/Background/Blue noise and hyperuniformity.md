# Blue noise and hyperuniformity

---

**Blue noise** is a random pattern without clumps and without large gaps, in which neighbors keep apart but no grid can be seen. **Hyperuniformity** is a related, exact property: over large areas the number of points varies far less than it does for random points. Crystals have it, and so do some patterns that look random up close. Generators use such patterns to scatter plants and stones, to choose which places keep an object, and to spread the error of a picture.

There are three practical routes. Points can be thrown with a minimum distance, pushed apart until they settle, or read from a small tile that was made once and gives an even pattern at every density. The last route costs one table lookup for each candidate and works in any order from a seed. A preprint from 2026 describes a fourth, in which every tile of an endless plane is computed alone and still fits its neighbors.

**Contents**

- 1 Measuring evenness
  - 1.1 The structure factor
  - 1.2 Classes
- 2 Where it occurs
- 3 A tile that holds every density
  - 3.1 Void and cluster
  - 3.2 Masks for moving pictures
- 4 Pushing points apart
- 5 Tiles that fit
  - 5.1 Corner tiles
  - 5.2 A local rule for an endless plane
- 6 Choosing a method
- 7 See also
- 8 References

## Measuring evenness

### The structure factor

For `N` points `p1 ... pN`, the structure factor compares the pattern with a wave of wave vector `k`:[1]

`S(k) = |sum over j of exp(-i k . pj)|^2 / N`

Independent random points give 1 on average for every wave. A pattern is hyperuniform if `S(k)` goes to zero as the waves become long.[1] In a pattern called blue noise, the small wave numbers are weak and the larger ones carry the energy. The same property can be read from counts. In windows of radius `R`, the variance of the number of points grows with the area `R^2` for independent points, and more slowly for a hyperuniform pattern.[1]

A test for a scatter program therefore needs only two numbers: the mean of `S(k)` over the few longest waves that fit in the area, and the spread of the count in windows.[1] The nearest distance alone does not show the difference. Disks that are thrown at random and kept if they do not overlap never touch, yet when no more fit, their `S` for long waves is still 0.059 and not zero.[1]

### Classes

Salvatore Torquato sorts hyperuniform patterns by the growth of the variance in `d` dimensions.[1]

- **Class I:** like `R^(d-1)`, the surface of the window. Crystals, many quasicrystals and many disordered patterns belong here.
- **Class II:** like `R^(d-1) * ln(R)`.
- **Class III:** like `R^(d-a)`, with `a` between 0 and 1.

A pattern is called stealthy if `S(k)` is exactly zero for all waves longer than some length.[1]

## Where it occurs

The light-sensing cells in the eye of a chicken come in five types. Each type alone is spread in a hyperuniform way, and so are all of them together.[2] The authors call this multi-hyperuniform and explain it by two forces: cells of any type keep a short distance, and cells of the same type keep a longer one.[2] A scatter of several kinds of plants can follow the same plan.

Plants in dry land do it too. Among 425 areas with spots of vegetation, about one in ten was disordered and hyperuniform at distances of roughly 50 to 500 m.[3]

## A tile that holds every density

### Void and cluster

Robert Ulichney's method makes a square table of ranks. For every number `m`, the cells with a rank below `m` form an even pattern.[4] The table wraps around at its edges, so copies of it fit side by side.[4] It works with an energy for each cell, the sum over all chosen cells `q` of[5]

`exp(-|p - q|^2 / (2 * sigma^2))`

with distances that wrap. Ulichney advised a `sigma` of 1.5 cells, and later work also uses 1.9.[5]

```text
choose about 10 percent of the cells at random
repeat: remove the chosen cell with the highest energy,
        add the free cell with the lowest energy
until both are the same cell
save this pattern

rank downward: remove the chosen cell with the highest energy,
               give it the rank (chosen cells left), until none is left
back to the saved pattern
rank upward:   add the free cell with the lowest energy,
               give it the rank (chosen cells before), until all are full
```

The original has a third phase for the upper half, in which free and chosen cells swap roles.[4][5] With a full sum over the table this is the same as the second phase, because the energies of the chosen cells and of the free cells add up to a constant at every place. The energy needs an update only for the one cell that changes, so a table of `n` cells costs about `n^2` additions. The patent on the method is listed as expired.[4]

The table turns a coin toss into an even choice. To keep a share `c` of a grid of candidates, keep a candidate if `rank / n < c`. The share can change from place to place, as in printing, for which the method was made.[4]

### Masks for moving pictures

Alan Wolfe and others extended the method in 2022 to a stack of tables, one for each frame. Two cells act on each other only if they share a frame or a place, so each frame is even across the picture and each pixel is even over time.[5] The benefit over time is lost for pixels that move across the screen.[5]

## Pushing points apart

Lloyd's algorithm moves every point to the center of its [[Voronoi cell|Background/Voronoi diagrams]] and repeats. Michael Klatt and others found in 2019 that the result is the same amorphous state from very different starts. `S` for long waves falls by up to four orders of magnitude within a few hundred steps. After 10,000 steps or more, the value for endlessly long waves is estimated at less than 0.0001 of the highest peak.[6]

Abdalla Ahmed, Jing Ren and Peter Wonka published a simpler force in 2022. Each point is the center of a bell curve as wide as the mean spacing, and gradient descent lowers the sum over all pairs of[7]

`exp(-|pi - pj|^2 / (2 * sigma^2))`

The cost grows with the square of the number of points, unless far pairs are left out. The authors report about 5 seconds for 4,096 points and 10,000 steps on a Titan graphics card.[7] Such patterns are among the most even, but they need all points at once. A game can compute them ahead of time and ship them as a tile.

## Tiles that fit

### Corner tiles

A single tile that repeats shows its period. A set of tiles with matching borders does not. In a corner tile, each corner has one of `C` colors, and tiles with all combinations are made in advance, `C^4` in the plane. At run time a hash of the lattice point gives the color of each corner, and the four colors name the tile, so that any tile can be found directly.[8] Ares Lagae filled such tiles with points that keep a minimum distance across all borders.[8] The older method with colored edges is on [[Tilemaps and autotiling|Background/Tilemaps and autotiling]].

### A local rule for an endless plane

A preprint by Zhuoran Yi from 2026 treats the cells of a grid as a model from physics. Each cell holds a point or not. With `s` as the sum of a falling function of the distance to all other points nearby, a cell is filled anew with the chance[9]

`p = 1 / (1 + exp(-(a - b * s)))`

The number `a` sets the density and `b` the repulsion. Each cell has one fixed random place in the order and a fixed random coin for each sweep, all computed from its coordinates, so the outcome does not depend on where the computation starts. To compute one tile, the program begins with a wider border, does a dozen sweeps, and drops the border.[9] If the border is wide enough, tiles made alone agree at their edges. One pattern of 256 by 256 cells that wraps around, without a border, took 13 milliseconds on a laptop graphics card.[9]

There are limits. The density holds only on average. The border that is proven to be enough is far wider than what was needed in practice: about 600 cells against 39 in a test with two sweeps.[9] In strongly ordered patterns the influence of a cell grows with the range of the repulsion and the number of sweeps, and the border must grow with it.[9] The work has not been reviewed yet.

## Choosing a method

| Need | Method | Any order from a seed |
|---|---|---|
| Keep some places of a jittered grid | Table of ranks | Yes |
| A strict minimum distance | [[Poisson disk sampling|Background/Noise for terrain and placement]] | Only with tiles, or with fewer points if each candidate has a hashed priority |
| The most even points, made ahead of time | Forces or Lloyd's algorithm | As a stored tile |
| Points on an endless plane with no visible tile | Corner tiles or the local rule | Yes |

## See also

- [[Noise for terrain and placement|Background/Noise for terrain and placement]]
- [[Voronoi diagrams|Background/Voronoi diagrams]]
- [[Seeded randomness|Background/Seeded randomness]]
- [[Tilemaps and autotiling|Background/Tilemaps and autotiling]]
- [[Balance and evenness in rhythm|Background/Balance and evenness in rhythm]]

## References

1. Torquato, Salvatore (2018). ["Hyperuniform states of matter"](https://ar5iv.labs.arxiv.org/html/1801.06924). *Physics Reports*. Author's version.
2. Jiao, Yang; Lau, Timothy; Hatzikirou, Haralampos, et al. (2014). ["Avian photoreceptor patterns represent a disordered hyperuniform solution to a multiscale packing problem"](https://pmc.ncbi.nlm.nih.gov/articles/PMC5836809/). *Physical Review E*. 89: 022721.
3. Hu, Wensi; Cui, L.; Delgado-Baquerizo, M., et al. (2025). ["Causes and consequences of disordered hyperuniformity in global drylands"](https://doi.org/10.1073/pnas.2504496122). *Proceedings of the National Academy of Sciences*. 122 (41). doi:10.1073/pnas.2504496122.
4. Ulichney, Robert A. ["Void and cluster apparatus and method for generating dither templates"](https://patents.google.com/patent/US5912745). US patent 5,912,745. *Google Patents*. Retrieved December 27, 2026.
5. Wolfe, Alan; Morrical, Nathan; Akenine-Möller, Tomas; Ramamoorthi, Ravi (2022). ["Spatiotemporal Blue Noise Masks"](https://cseweb.ucsd.edu/%7Eravir/stbn.pdf). *Eurographics Symposium on Rendering*.
6. Klatt, Michael A.; Lovrić, Jakov; Chen, Duyu, et al. (2019). ["Universal hidden order in amorphous cellular geometries"](https://doi.org/10.1038/s41467-019-08360-5). *Nature Communications*. 10: 811. doi:10.1038/s41467-019-08360-5.
7. Ahmed, Abdalla G. M.; Ren, Jing; Wonka, Peter (2022). ["Gaussian Blue Noise"](https://doi.org/10.1145/3550454.3555519). *ACM Transactions on Graphics*. 41 (6). doi:10.1145/3550454.3555519. Read as arXiv:2206.07798.
8. Lagae, Ares (2007). ["Tile-Based Methods in Computer Graphics"](https://lirias.kuleuven.be/retrieve/67304). Doctoral thesis. Katholieke Universiteit Leuven.
9. Yi, Zhuoran (2026). ["Blue Noise as a Lattice Gibbs Ensemble"](https://arxiv.org/abs/2608.13446). Preprint, not yet reviewed. arXiv:2608.13446.

*Categories: Procedural generation | Mathematics | Computer graphics*
