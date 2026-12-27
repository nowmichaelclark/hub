# Percolation in random fields

---

In probability theory, **percolation** is the sudden appearance of one connected region that runs through a whole space as more and more of it is filled. If the hollow part of a random pattern is small, it consists of many separate pockets. Above a sharp threshold, most of the hollow space belongs to a single system, and one can cross from side to side. Caves, sponges and mazes made from noise all follow this rule: whether they can be walked through depends mostly on one number, the share of open space.

In three dimensions the threshold is low. For smooth random fields it lies near 16 percent, so rock and open space can both be connected at the same time over a wide range. In two dimensions this cannot happen. A formula from geometry predicts where the pattern changes its character, and the exact threshold of a given pattern can be found in a single pass over its cells.

**Contents**

- 1 The threshold
- 2 Two and three dimensions
- 3 Smooth random fields
- 4 The shape of the pattern
- 5 Finding the threshold of one pattern
- 6 Directed patterns
- 7 Limits of the grid
- 8 See also
- 9 References

## The threshold

The simplest model is a grid of cubes, each open with the same chance and independent of the others. Two open cubes are connected if they share a face. On an endless grid there is no endless open cluster below a chance of about 0.3116, and there is one above it.[1] For squares in the plane the value is about 0.5927.[1] Near the threshold, small changes have large effects. The largest cluster grows from a small part to nearly all of the open space within a narrow range.

On a finite grid the change is less sharp. Some random patterns connect two opposite sides a little below the threshold, and some do not do so a little above it. The larger the grid is in relation to the features of the pattern, the narrower this range becomes. Newman and Ziff estimate the threshold from exactly these chances on finite grids.[1]

## Two and three dimensions

In the plane, a path of open cells from left to right cuts every path of closed cells from top to bottom. At most one of the two can be connected through the whole pattern. For random fields that treat high and low values alike, this puts the threshold at one half: the set above a level connects only if the level is below the mean.[2]

In space, a tunnel can pass under another, so both parts can be connected at once. Hugo Duminil-Copin and others proved in 2023, for a large family of smooth random fields in three or more dimensions, that the threshold lies strictly on the side where less than half of the space is open.[3] At a level near the mean, open space, solid space and the surface between them each have an endless connected part.[3] For fields with no negative correlations that also fade fast enough, it is proven that clusters below the threshold are small, with a chance of reaching far that falls exponentially, and that there is never more than one endless cluster.[2] The value of the threshold itself is known only from computation.

## Smooth random fields

A Gaussian random field gives each point a value from a bell curve, with neighbors that vary together. Layered noise is close to such a field. Cutting it at a level gives a pattern of two parts, and the share of the open part follows from the bell curve.

Sergei Shandarin, Jatush Sheth and Varun Sahni give a threshold of about 16 percent for Gaussian fields in space, the same for the high and the low parts.[4] Between 16 and 84 percent both parts are connected, a range that they call sponge-like. Below it the open part forms separate pockets, like meatballs, and above it the solid part does.[4] The number depends on the pattern. In a simulated universe in which gravity has drawn matter into threads, the dense part already connects at 7 percent, and the empty part only at 22.[4]

Engineers use the same limit. Siddhant Kumar and others build light materials from cut random fields, called spinodoids. They state that the structure without a preferred direction needs a solid share of more than 15.9 percent for both parts to hang together.[5]

## The shape of the pattern

The Euler characteristic is a count that describes the form of a body: the number of separate pieces, minus the number of tunnels, plus the number of enclosed bubbles. It is positive for a cloud of drops and strongly negative for a sponge.

For a Gaussian field there is an exact formula for its mean in a unit of volume. If the field is cut at `u` standard deviations above the mean, it is[6]

`E(u) = (l^3 / sqrt(2 pi)) * (u^2 - 1) * exp(-u^2 / 2)`

where `l` is a constant for the fineness of the field. One sixth of the surface area in a unit of volume is `(2/3) * (l / sqrt(2 pi)) * exp(-u^2 / 2)`, so the surface is largest at the mean level.[6]

The sign changes at `u = 1` and `u = -1`. About 15.9 percent of a bell curve lies more than one standard deviation above the mean. The formula therefore puts the change from drops to sponge at the same share that the simulations and the engineers give for the threshold. This is not a proof. Richard Neher, Klaus Mecke and Herbert Wagner studied how close the zero of the Euler characteristic lies to the threshold and found it to be near in many patterns, and exact in a few, but in three dimensions only a rough guide.[7]

On a grid, the Euler characteristic is easy to compute. For a set of cubes it is the number of corners, minus edges, plus faces, minus cubes.[6] This counts two cubes as joined even if they touch only at a corner. [[Persistent homology|Background/Persistent homology]] gives the sum for cubes that are joined only across faces.

## Finding the threshold of one pattern

A world generator needs the threshold of the pattern at hand and not the average over all patterns. Mark Newman and Robert Ziff published the fitting algorithm in 2001.[1] Cells are opened one after the other, and a list of clusters is kept up to date with the union-find method, in which each cell points to a parent and each cluster has one root. For a field of values, the order of opening is simply the order of the values.

```text
sort all cells by value, the most open first
make one extra cell S joined to the start side, and one T to the goal side
for each cell c in this order:
    open c
    for each open neighbor q of c:   join the clusters of c and q
    if S and T are now in one cluster:
        the value of c is the threshold for this pattern;  stop
```

After the sort, the time grows almost in proportion to the number of cells.[1] `S` and `T` can also be two rooms or two cave mouths. The result is then the lowest level at which these two places connect, and the last cell opened is the narrowest point of the best path between them. [[Persistent homology|Background/Persistent homology]] extends the same pass to all pairs of places at once.

## Directed patterns

Kumar and others make their fields as a sum of `N` waves with the same length and random directions and phases, `sqrt(2 / N) * sum of cos(b * (n . x) + phase)`.[5] The part below the level `sqrt(2) * erfinv(2 r - 1)` fills the share `r`.[5] If the directions `n` are drawn only from narrow cones around chosen axes, the pattern gets a grain: sheets for one axis, columns for two, and a cubic lattice for three.[5] Making such a pattern takes seconds, against hours for a simulation of two liquids that separate, which it imitates.[5] The method needs no grid, since each point can be computed alone. [[Gyroids|Background/Gyroids]] are the regular relative of such patterns.

## Limits of the grid

The threshold describes endless, smooth patterns. A generated map has an end and a smallest cell, and both matter. If only a few features of the noise fit across the map, each seed has its own threshold, and the pass above is the way to find it. If a passage is thinner than the cells of the grid, the grid cuts it, and the connection is lost although the formula has it ([[Lipschitz bounds for distance fields|Background/Lipschitz bounds for distance fields]]). Both effects are the reason why simulations on finite grids give slightly different numbers.

## See also

- [[Procedural caves|Background/Procedural caves]]
- [[Noise for terrain and placement|Background/Noise for terrain and placement]]
- [[Checking generated worlds|Background/Checking generated worlds]]
- [[Constraint-based generation|Background/Constraint-based generation]]

## References

1. Newman, M. E. J.; Ziff, R. M. (2001). ["A fast Monte Carlo algorithm for site or bond percolation"](https://arxiv.org/abs/cond-mat/0101295). *Physical Review E*. 64: 016706. doi:10.1103/PhysRevE.64.016706.
2. Severo, Franco (2024). ["Level set percolation of smooth Gaussian fields: an overview"](https://geosto24.sciencesconf.org/data/pages/Severo.pdf). Lecture at the conference *GeoSto 2024*.
3. Duminil-Copin, H.; Rivera, A.; Rodriguez, P.-F.; et al. (January 2023). ["Existence of an unbounded nodal hypersurface for smooth Gaussian fields in dimension d ≥ 3"](https://www.projecteuclid.org/journals/annals-of-probability/volume-51/issue-1/Existence-of-an-unbounded-nodal-hypersurface-for-smooth-Gaussian-fields/10.1214/22-AOP1594.full). *The Annals of Probability*. 51 (1). doi:10.1214/22-AOP1594.
4. Shandarin, S. F.; Sheth, J. V.; Sahni, V. (2004). ["Morphology of the supercluster–void network in ΛCDM cosmology"](https://academic.oup.com/mnras/article/353/1/162/1039896). *Monthly Notices of the Royal Astronomical Society*. 353 (1): 162–178.
5. Kumar, S.; Tan, S.; Zheng, L.; et al. (June 5, 2020). ["Inverse-designed spinodoid metamaterials"](https://doi.org/10.1038/s41524-020-0341-6). *npj Computational Materials*. 6: 73. doi:10.1038/s41524-020-0341-6.
6. Schmalzing, Jens; Buchert, Thomas (1997). ["Beyond genus statistics: a unifying approach to the morphology of cosmic structure"](https://arxiv.org/abs/astro-ph/9702130). *The Astrophysical Journal*. doi:10.1086/310680.
7. Neher, Richard A.; Mecke, Klaus; Wagner, Herbert (2007). ["Topological estimation of percolation thresholds"](https://arxiv.org/abs/0708.3250). Read as the authors' version, arXiv:0708.3250.

*Categories: Probability theory | Geometry | Procedural generation*
