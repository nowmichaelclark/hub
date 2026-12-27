# Persistent homology

---

In computational topology, **persistent homology** measures which features of a shape or a landscape are large and which are only noise. It raises a level step by step and records when each separate piece, tunnel or hollow appears and when it merges or closes. The difference between the two levels is the persistence of the feature. For the peaks of a landscape, this number is the prominence that mountaineers use: how far one must descend before one can climb to something higher.

The method gives a short list of numbers that does not depend on where things are or how they are turned. It is proven that small changes of the input change the list only a little. For generated worlds it offers three things: a count of real peaks, lakes and cave loops that ignores bumps, a way to remove small features without touching the rest, and a check that a map or a cave is joined in the way it should be.

**Contents**

- 1 Pieces, tunnels and hollows
- 2 Birth and death
  - 2.1 The rule of the elder
  - 2.2 Diagrams and stability
- 3 Computing it on a grid
- 4 Counting loops with sums
- 5 Removing small features
- 6 Mountains from peaks and passes
- 7 Speed
- 8 See also
- 9 References

## Pieces, tunnels and hollows

Topology describes a body by three counts, called Betti numbers: `b0`, the number of separate pieces, `b1`, the number of independent loops, and `b2`, the number of closed hollows inside.[1] A ring has one piece and one loop. A figure eight has two loops, and a hollow ball has one hollow. Bending and stretching change none of them.

For a cave, `b0` of the open space is the number of systems that are not joined. The number `b1` counts how many tunnels could be blocked, one after the other, before no round trip is left. A cave that branches like a tree has `b1 = 0`, and every way back is the way in.

## Birth and death

Counts at a single level are fragile, because one bump adds a piece. Persistence watches all levels. Take a height map and lower a water surface from above the highest peak. Each peak that comes out of the water starts a new island. When two islands join at a pass, one of them ends.

### The rule of the elder

At the join, the island with the higher peak lives on, and the one with the lower peak ends there. Its persistence is the height of its peak minus the height of the pass.[2] Stefan Huber notes that topography knows this value as the prominence of a mountain.[2] With the water rising instead, the same steps pair each hollow with the pass over which it would spill, and the persistence is the depth of the lake that it can hold. Loops and closed hollows are born and die in the same way, though finding the partner needs more work.

### Diagrams and stability

Each feature is a point with its birth level on one axis and its death level on the other. Points near the diagonal live only for a moment and are mostly noise. Points far from it are the main features.[2]

The central theorem says that if no value of the input changes by more than `e`, then the points can be matched so that none moves by more than `e`, where points may also appear or vanish within that distance of the diagonal.[2][3] A list of the features with a persistence of more than a few times the roughness of the ground is thus a reliable description of a landscape.

## Computing it on a grid

For pieces, sorting and a union-find structure are enough, in a time that is nearly proportional to the number of cells after the sort.[2]

```text
sort the cells from high to low
for each cell c in this order:
    look at the neighbors that are already out of the water
    none:   c is a new peak;  peak[c] = c
    some:   join c to the island with the highest peak H
            for each other island with peak P next to c:
                record  (P, pass c, persistence = height P - height c)
                join it to the island of H
```

The highest peak of all is never paired. Run on the negative heights, the same code lists the hollows with their depths and spill points. The record of which island joined which, and where, is called the merge tree, and programs such as the Topology ToolKit use it to cut a terrain into its mountains.[4]

In space, hollows can be found with the same code on the opposite set, since a closed hollow in the air is an island of rock. Only the loops are left, and they need the general method, which reduces a large table of cells and their borders and takes a time of up to the third power of the number of cells in the worst case.[3]

## Counting loops with sums

At a single level there is a shortcut for the loops. The Euler characteristic `X` of a set of grid cells is a plain sum over small patterns, and it is also equal to `b0 - b1 + b2`. So the loops follow from two counts of pieces and one sum: `b1 = b0 + b2 - X`.

If two open cells are joined when they share a face, the sum is `X = V - E + F - C`. Here `V` is the number of open cells, `E` the number of open pairs side by side, `F` the number of open squares of two by two cells, and `C` the number of open blocks of two by two by two.[5] The islands of rock for `b2` must then be counted as joined also over edges and corners, and those that touch the edge of the grid are left out. Since `X` is a sum, it can be computed for separate blocks of a world and added up, with care at the shared borders.

## Removing small features

Ulrich Bauer, Carsten Lange and Max Wardetzky showed for surfaces that small features can be removed at the lowest possible price.[6] For any `d` there is a new height function that differs from the old one by at most `d` everywhere and has lost every pair of features with a persistence of up to `2 * d`, while all others stay. Less change cannot do it, by the theorem above.[6]

The two usual ways each do half of this. Filling raises hollows and leaves flat areas, and carving cuts thin channels through the passes.[6] The new method does both at once by meeting in the middle, and its time after the sort is proportional to the number of cells. The authors report about 15 seconds for a surface with four million cells.[6] The statement is false in three or more dimensions, where some small features cannot be removed without others.[6] For drainage, filling all hollows below a depth is the same as removing the pairs of hollows and passes below that persistence ([[Depression filling|Background/Depression filling]]).

## Mountains from peaks and passes

Oscar Argudo and others turned the measure into a generator in 2019.[7] They describe a mountain range by its peaks, the passes between them and the statistics of both, and showed that these numbers tell ranges apart. Given a coarse map drawn by a user, their program places peaks and joins them by passes until the numbers match those of a chosen real range. It then builds rivers and slopes around this graph. In a study with users, the results were judged more plausible than those of earlier methods.[7]

## Speed

A program published in 2026 as a preprint, Flash Cubical, computes all features of an image in three dimensions with a few shortcuts: pieces and hollows with union-find, and tables for the patterns around a cell.[8] A volume of 128 by 128 by 128 values took between 0.3 and 2.2 seconds on one thread of a laptop processor. Two older programs, Cubical Ripser and GUDHI, needed about 4 to 22 times as long. Without the loops, a volume that had taken 2.2 seconds took 0.7.[8]

For height maps, Marc Glisse presented a method for graphics cards in 2026. An elevation map of the Alps with 10,801 by 10,800 points took 9 milliseconds on an Nvidia A100, against 2.9 seconds on one processor core.[9] On a laptop graphics chip, images of 4,096 by 4,096 points gained between 17 and 59 times.[9]

## See also

- [[Percolation in random fields|Background/Percolation in random fields]]
- [[Checking generated worlds|Background/Checking generated worlds]]
- [[Procedural caves|Background/Procedural caves]]
- [[Flow accumulation|Background/Flow accumulation]]

## References

1. Otter, N.; Porter, M. A.; Tillmann, U.; et al. (2017). ["A roadmap for the computation of persistent homology"](https://arxiv.org/abs/1506.08903). *EPJ Data Science*. 6: 17.
2. Huber, Stefan (2020). ["Persistent Homology in Data Science"](https://www.sthu.org/research/publications/files/Hub20.pdf). Salzburg University of Applied Sciences.
3. Edelsbrunner, Herbert; Harer, John (2008). ["Persistent homology: a survey"](https://webhomes.maths.ed.ac.uk/~v1ranick/papers/edelhare.pdf). *Surveys on Discrete and Computational Geometry*. American Mathematical Society.
4. ["Persistent homology for dummies"](https://topology-tool-kit.github.io/persistentHomologyDummies.html). *Topology ToolKit*. Retrieved December 27, 2026.
5. Schmalzing, Jens; Buchert, Thomas (1997). ["Beyond genus statistics: a unifying approach to the morphology of cosmic structure"](https://arxiv.org/abs/astro-ph/9702130). *The Astrophysical Journal*. doi:10.1086/310680.
6. Bauer, Ulrich; Lange, Carsten; Wardetzky, Max (2012). ["Optimal topological simplification of discrete functions on surfaces"](https://link.springer.com/article/10.1007/s00454-011-9350-z). *Discrete & Computational Geometry*. 47: 347–377. doi:10.1007/s00454-011-9350-z.
7. Argudo, O.; Galin, E.; Peytavie, A.; et al. (2019). ["Orometry-based Terrain Analysis and Synthesis"](https://perso.liris.cnrs.fr/aparis/public_html/projects/argudo2019_Orometry.html). *ACM Transactions on Graphics*. 38 (6).
8. Le Breton, Titouan; Szustakowski, Karol; Piraud, Marie (June 2026). ["Fast Cubical Persistent Homology on 2D and 3D Images via Union-Find, Pruning, and Lookup Tables"](https://arxiv.org/abs/2606.04801). Preprint, not yet reviewed. arXiv:2606.04801.
9. Glisse, Marc (2026). ["Persistent Homology on GPU for 1d and 2d Cubical Filtrations"](https://doi.org/10.4230/LIPIcs.ESA.2026.5). *34th Annual European Symposium on Algorithms (ESA 2026)*. LIPIcs 388: 5:1–5:16. doi:10.4230/LIPIcs.ESA.2026.5.

*Categories: Topology | Algorithms | Procedural generation*
