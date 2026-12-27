# Meshes from distance samples

---

In geometry processing, making **meshes from distance samples** means building a triangle surface from a grid, or a loose set, of points that each store the distance to the shape. The classic methods look only at the cells where the sign changes, and guess the surface there. Since 2023, a line of research has used the fact that a distance says much more: around each sample lies an empty ball that the surface must touch and may not enter. The same samples then give sharper edges and finer detail.

Another recent method gives up the sign and counts how often the surface crosses each edge of the grid, so that sheets thinner than a cell survive. These methods, from 2023 to 2026, differ widely in cost. The fast ones suit a program that builds its shapes while it runs, and the slow ones suit work done in advance.

**Contents**

- 1 What a sample says
- 2 What a grid loses
- 3 Touching balls
- 4 Points of contact from estimated slopes
- 5 Dual contouring without normals
- 6 Counting the crossings
- 7 Comparison
- 8 See also
- 9 References

## What a sample says

A sample is a point `p` with the signed distance `s`, negative inside the shape. Marching cubes and [[surface nets|Background/Surface nets]] use the signs to find the cells with a surface and the size of `s` to place the crossing on each edge. Values farther away are ignored.

Silvia Sellán, Christopher Batty and Oded Stein pointed out in 2023 that each sample constrains the whole shape.[1] The ball around `p` with the radius `|s|` must lie fully on one side of the surface, and the surface must touch it at least once.[1] If the slope of the distance is known too, the touching point follows at once. It is `c = p - s * n`, where `n` is the direction in which the distance grows, and `n` is also the direction of the surface there.[2]

This holds only for true distances. Fields that are blended, roughened with noise or cut off at a limit still have the right sign, but their balls are too small or too large ([[Lipschitz bounds for distance fields|Background/Lipschitz bounds for distance fields]]).

## What a grid loses

A surface feature is lost if no grid point lies on its other side. A ball that sits in the middle of a cell of side `h` can have a radius of up to `h * sqrt(3) / 2`, or 0.87 cells, and still touch none of the corners. The same limit appears in a proof by Alec Jacobson, published as a preprint in 2026. It states how far the level has to be moved so that marching cubes encloses every shape, and that no smaller shift is safe.[3] Moving the level in this way saves thin walls or thin tunnels, but it makes everything else thicker by the same amount.

Marching cubes also rounds off edges and corners, because its vertices lie only on the edges of the grid. Dual methods put a vertex inside the cell, where a corner can be, but dual contouring needs the direction of the surface at each crossing to find it.[6]

## Touching balls

The first two methods work with the balls directly. *Reach for the Spheres* (2023) starts from a mesh around the shape, such as a sphere, and pulls it until it touches every ball. Each step solves a system of linear equations. The mesh keeps the number of holes that it started with, so a shape with tunnels needs a better start, for example from marching cubes.[1]

*Reach for the Arcs* (2024) by Sellán and others looks for the touching points themselves. The part of a ball's surface that no other ball covers, which the authors call an arc, is where the shape can touch it. The method picks a point on each arc, builds a surface through the points, and improves both in turn.[4] It handles any number of holes. The authors write that its running time is still orders of magnitude worse than that of marching cubes, and that it rounds off sharp features.[4]

Maximilian Kohlbrenner and Marc Alexa showed in 2025 how to choose new samples where they help most, with a division of space that is weighted by the distances.[5]

## Points of contact from estimated slopes

The same two authors found a faster way in 2026.[2] They do not need the slopes to be given, because a rough slope can be estimated from the neighboring samples.

```text
join the samples into tetrahedra, weighted by s^2
for each sample p with distance s:
    g = weighted mean of the slopes of the tetrahedra around p
    n = g / |g|
    c = p - s * n                      (the likely point of contact)
    drop c if it lies inside the ball of a neighbor:
        |c - q|^2 < s_q^2  for a neighbor q
build a surface through the points c with the directions n
```

The test in the loop throws out wrong points, which arise near the middle of a shape, where the distance has a kink.[2] The surface is then built with a standard method for points with directions, screened Poisson reconstruction.[2] In the authors' tests on about 100 shapes the method was much faster than those that search for the balls and about as accurate, and it was better than marching cubes on coarse grids.[2] Thin parts remain hard to recover on a coarse grid with all these methods.[2]

## Dual contouring without normals

Xiana Carrera and others kept the simple structure of dual contouring, one vertex for each cell and one quad for each crossed edge, and replaced the missing directions with the balls.[6] The method was shown at SIGGRAPH 2026.

The first guess comes from the crossings and rough slopes. Then each sample is assigned to the cell whose part of the mesh is nearest. Each cell moves its vertex so that its part of the surface touches the balls that belong to it, with a small extra weight that keeps it near the planes of its crossings. This is a small least squares problem for each cell, so all cells can be solved side by side. Then the crossings are updated, and the round is repeated, up to 100 times.[6]

On 55 mechanical parts the mean error was 2.6 times smaller than with marching cubes on a grid of 50 points on each side, and 3.4 times smaller at 100, with the same number of vertices. The error along sharp edges was about 10 and 16 times smaller.[6] The paper also names the price. The best results need vertices that leave their cells, which can make the mesh cut itself. Like classic dual contouring it is sensitive to noise in the distances: at the strongest noise tested, its largest error was the highest of the compared methods, though its mean error was not. Dents can also appear along edges.[6]

## Counting the crossings

Hossein Baktash, Mark Gillespie and Keenan Crane changed the input in 2026.[7] A sign at each grid point can only say whether the surface crosses an edge an odd number of times. Their method asks for every crossing on every edge. Two sheets that pass through one cell, such as the sides of a thin wall, then stay two sheets.

Space is divided into tetrahedra. How the crossings are joined on each face follows from its three edge counts by simple sums, an idea from the mathematics of surfaces in space. The joined lines form loops around the tetrahedron, and each loop is filled with a piece of surface. Most pieces cut off a corner or pass between two pairs of corners. Larger counts can give loops with eight or more sides, which are filled with extra points or by cutting the tetrahedron.[7] Each tetrahedron is solved alone and still agrees with its neighbors. The authors prove that the basic version never cuts itself and is a proper surface when the counts on each face are even.[7]

For a shape given as a distance function, the crossings on an edge can be found by sphere tracing along it.[7] The authors report a computing time close to that of the classic method on the same grid, and in one example the same accuracy with seven times fewer triangles.[7] Thin tubes that pass between all edges are still missed.[7]

## Comparison

*Methods for making a mesh from distances, from the papers cited in the sections above.*

| Method | Input | Strength | Cost |
|---|---|---|---|
| Marching cubes, surface nets | samples near the surface | simple, fast | lowest |
| Subgrid marching (2026) | all crossings of each edge | thin sheets | near marching methods |
| Contact points (2026) | samples, true distances | detail on coarse grids | below the methods that search for balls |
| Dual contouring of distances (2026) | samples, true distances | sharp edges | many rounds for each cell |
| Spheres (2023) | samples, true distances | detail from few samples | about 1 to 9 seconds for up to 50 points on each side |
| Arcs (2024) | samples, true distances | detail from few samples | highest |

## See also

- [[Marching squares and marching cubes|Background/Marching squares and marching cubes]]
- [[Cracks and seams in generated meshes|Background/Cracks and seams in generated meshes]]
- [[Smooth blending of distance fields|Background/Smooth blending of distance fields]]
- [[Procedural meshes in Godot|Background/Procedural meshes in Godot]]

## References

1. Sellán, Silvia; Batty, Christopher; Stein, Oded (2023). ["Reach For the Spheres: Tangency-Aware Surface Reconstruction of SDFs"](https://arxiv.org/abs/2308.09813). *SIGGRAPH Asia 2023 Conference Papers*. Read as the authors' version.
2. Kohlbrenner, Maximilian; Alexa, Marc (2026). ["Contouring Signed Distance Fields by Approximating Gradients"](https://diglib.eg.org/bitstream/handle/10.1111/cgf70373/cgf70373.pdf). *Computer Graphics Forum*. 45 (2): e70373. doi:10.1111/cgf.70373.
3. Jacobson, Alec (2026). ["A Sharp Conservative Offset for Marching Cubes"](https://arxiv.org/abs/2609.13430). Preprint, not yet reviewed. arXiv:2609.13430.
4. Sellán, S.; Ren, Y.; Batty, C.; et al. (2024). ["Reach for the Arcs: Reconstructing Surfaces from SDFs via Tangent Points"](https://cs.uwaterloo.ca/~c2batty/papers/Sellan2024/reach-for-the-arcs.pdf). *SIGGRAPH Conference Papers '24*. doi:10.1145/3641519.3657419.
5. Kohlbrenner, Maximilian; Alexa, Marc (2025). ["Isosurface Extraction for Signed Distance Functions using Power Diagrams"](https://diglib.eg.org/handle/10.1111/cgf70037). *Computer Graphics Forum*. doi:10.1111/cgf.70037.
6. Carrera, X.; Wang, N.; Batty, C.; et al. (2026). ["Dual Contouring of Signed Distance Data"](https://xianacarrera.github.io/assets/pdf/dcsdd.pdf). *SIGGRAPH 2026 Conference Papers*. doi:10.1145/3799902.3811116.
7. Baktash, Hossein; Gillespie, Mark; Crane, Keenan (2026). ["Subgrid Marching Tetrahedra"](https://markjgillespie.com/Research/SubgridMarchingTets/index.html). *ACM Transactions on Graphics*. doi:10.1145/3811358.

*Categories: Geometry processing | Computer graphics | Procedural generation*
