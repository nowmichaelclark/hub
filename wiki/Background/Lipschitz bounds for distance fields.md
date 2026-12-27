# Lipschitz bounds for distance fields

---

In computer graphics, a **Lipschitz bound** is a number that limits how fast a function can change over distance. If the function describes a shape, with its surface where the value is zero, the bound turns one value into a promise about a whole region: a value of 5 meters with a bound of 1 means that there is no surface within 5 meters. Almost every way to make shapes built from formulas fast rests on this promise.

A bound lets a program step along a ray without missing the surface, throw away whole blocks of space before looking inside, and leave out the parts of a large shape that cannot matter in a block. Work from 2020 to 2026 has made the promise more local, since a bound for a small region is often far better than one for the whole world, and has settled how far a mesh made from a grid of values can stray from the true surface.

**Contents**

- 1 Definition
- 2 Bounds of combined shapes
  - 2.1 Joining and blending
  - 2.2 Moving, scaling and bending
- 3 Testing a block
- 4 Leaving out parts of the tree
- 5 Rays with local bounds
- 6 Stand-ins for distant parts
- 7 What a mesh can miss
- 8 See also
- 9 References

## Definition

A function `f` has the Lipschitz constant `L` in a region if `|f(p) - f(q)| <= L * |p - q|` for any two points `p` and `q` in it.[1] A true distance has `L = 1`, because walking one meter changes the distance to any object by at most one meter. For a smooth function, `L` is the largest length of its gradient in the region.[1]

If the value at `p` is `f(p)`, then no point of the surface is nearer than `|f(p)| / L`. John Hart built sphere tracing on this in 1996: a point on a ray can always move forward by that distance.[2] A bound that is too large is safe but slow. A bound that is too small lets the ray jump through a wall.

## Bounds of combined shapes

Complex shapes are kept as a tree, with simple shapes at the ends and operations at the joints. The bound of the whole follows from the bounds of the parts.

*Bounds of common operations, after Galin and others.[1]*

| Operation | Formula | Bound |
|---|---|---|
| Union, intersection | min or max of `a` and `b` | the larger of `La` and `Lb` |
| Sum of two fields | `a + b` | `La + Lb` |
| Move, turn | same shape elsewhere | unchanged |
| Scale by `s` | `f(p / s)` | `L / s` |
| Bend, twist, taper | `f(w(p))` | `L` times the largest stretch of `w` |

### Joining and blending

A union takes the smaller of two values and never changes faster than its parts.[1] Adding a field adds its bound. Adding noise to a distance, which roughens a wall, is a case of this. A noise of height `h` whose waves are `w` long has slopes near `2 * pi * h / w`, so bumps of 0.5 meters with waves of 2 meters raise the bound from 1 to about 2.6. Fine, high bumps therefore give a large bound.

### Moving, scaling and bending

A warp `w` moves the point before the shape reads it. The bound of the shape is multiplied by the largest factor by which `w` stretches space. That factor is the spectral norm of the matrix of its derivatives, and where this is hard to compute, the square root of the sum of the squared entries is a simpler upper limit.[1]

## Testing a block

Put a ball around a block of space, with the center `c` and the radius `r`. Everywhere in the block, the value lies between `f(c) - L * r` and `f(c) + L * r`. If both have the same sign, the surface does not pass through the block, and one evaluation has settled all its points. For a cube of side `h`, the radius is `h * sqrt(3) / 2`, or about `0.87 * h`.[3] Blocks that remain are cut into eight and tested again.

If the values at the grid points are already known, no extra evaluation is needed: every point of a cube is within the same distance of its nearest corner, so eight corners of one sign with values beyond `0.87 * h * L` also clear the cube.

## Leaving out parts of the tree

The same idea works on the parts of a union. Let `a` and `b` be two parts with a bound of 1. If `a(c) + r < b(c) - r` at the center of a block, `a` is the smaller one in the whole block, and `b` can be left out there. A smooth union with blend size `k` changes the result only where the two values differ by less than `k`, so the gap has to be larger by `k`: leave out `b` where `b(c) - a(c) > 2 * r + k`.

Wilhem Barbier and others built a method for whole trees on this in 2025, called Lipschitz pruning.[4] Each block of a grid gets a shorter tree that gives the same result as the full one inside the block, and smaller blocks start from the short trees of the larger ones. It works for hard and smooth operations. The authors report real-time drawing of moving shapes with thousands of parts on a graphics card.[4]

## Rays with local bounds

One bound for the whole scene is set by its roughest corner, and every ray pays for it. Eric Galin and others replaced it in 2020 with a bound for the next stretch of the ray, a method called segment tracing.[1]

```text
t = start;  e = first guess for the length of the stretch
while t < end:
    v = f(point at t)
    if |v| < tolerance:  hit
    L = bound of f on the stretch from t to t + e
    s = min(|v| / L, e)          (never past the stretch that L covers)
    t = t + s
    e = 2 * s                     (try a longer stretch next)
```

Each kind of shape and each operation needs its own function that returns the bound for a stretch, computed together with the value.[1] The number of evaluations fell by factors between about 8 and 4,400 in their ten scenes, and the time by up to about 90 times, though most scenes gained less than ten times.[1] For simple shapes with an even bound, the extra work can cost more than it saves.[1]

## Stand-ins for distant parts

Pierre Hubert-Brierre and others put the shortcut into the tree itself in 2025.[5] A costly part gets a simple volume around it, such as a box or a ball. Far from the volume, the tree returns the distance to the volume and does not look at the part.[5]

The switch must not break the promise. Under a plain union, a jump in the value is harmless as long as the value is never too large. Under a smooth operation a jump would show, so the change from the part to its stand-in is spread over a shell of width `d` around the volume. The spread makes the function steeper, by the factor `1 + (gap / d) * m`, where `gap` is the largest difference between the part and its stand-in in the shell and `m` is the steepest slope of the fade.[5] The result is divided by that factor to restore a bound of 1. A thin shell saves more evaluations but makes every step shorter.[5]

The same nodes fade between a fine and a coarse version of a part with the distance to the viewer. For a castle of 3,889 nodes, the two together made drawing 439 times as fast on a graphics card, and for a scene of 500 pipes, evaluation on a processor became nearly 6,000 times as fast. A simple organic shape gained only a factor of about 2.5.[5] Volumes that fit tightly can be found by a program. Sphere carving, also from 2025, starts from a large volume and cuts it down with the empty balls that the values promise.[6]

## What a mesh can miss

A mesh is made from values on a grid, so a thin wall or a narrow tunnel between the grid points can vanish. Jacobson asked how much the shape must be thickened so that nothing is lost.[3] For marching cubes on a grid of cubes with side `h` and a bound `L`, the answer is exact: if the surface is drawn at any level above `L * h * sqrt(3) / 2` instead of at zero, the mesh always encloses the true surface. With a smaller offset there are shapes, such as a small ball in the middle of a cell, that the mesh misses.[3]

*The limit of the safe offset for some grids, computed from the formula above.*

| Cell side | Bound 1 | Bound 2 | Bound 4 |
|---|---|---|---|
| 0.25 m | 0.22 m | 0.43 m | 0.87 m |
| 0.5 m | 0.43 m | 0.87 m | 1.73 m |
| 1 m | 0.87 m | 1.73 m | 3.46 m |

The proof covers marching cubes, whose triangles stay inside their cell. Methods that place a vertex inside each cell are covered only under extra conditions.[3] [[Meshes from distance samples|Background/Meshes from distance samples]] describes newer ways to lose less in the first place.

## See also

- [[Smooth blending of distance fields|Background/Smooth blending of distance fields]]
- [[Surface nets|Background/Surface nets]]
- [[Marching squares and marching cubes|Background/Marching squares and marching cubes]]
- [[Procedural caves|Background/Procedural caves]]

## References

1. Galin, E.; Guérin, E.; Paris, A.; et al. (2020). ["Segment Tracing Using Local Lipschitz Bounds"](https://hal.archives-ouvertes.fr/hal-02507361/). *Computer Graphics Forum*. 39 (2): 545–554. doi:10.1111/cgf.13951.
2. Hart, John C. (1996). ["Sphere tracing: a geometric method for the antialiased ray tracing of implicit surfaces"](https://doi.org/10.1007/s003710050084). *The Visual Computer*. 12 (10): 527–545. doi:10.1007/s003710050084.
3. Jacobson, Alec (2026). ["A Sharp Conservative Offset for Marching Cubes"](https://arxiv.org/abs/2609.13430). Preprint, not yet reviewed. arXiv:2609.13430.
4. Barbier, W.; Sanchez, M.; Paris, A.; et al. (2025). ["Lipschitz Pruning: Hierarchical Simplification of Primitive-Based SDFs"](https://diglib.eg.org/handle/10.1111/cgf70057). *Computer Graphics Forum*. 44 (2). doi:10.1111/cgf.70057.
5. Hubert-Brierre, P.; Guérin, E.; Peytavie, A.; et al. (2025). ["Accelerating Signed Distance Functions"](https://diglib.eg.org/handle/10.1111/cgf70258). *Computer Graphics Forum*. doi:10.1111/cgf.70258.
6. Schott, H.; Thonat, T.; Lambert, T.; et al. (2025). ["Sphere Carving: Bounding Volumes for Signed Distance Fields"](https://research.adobe.com/publication/sphere-carving-bounding-volumes-for-signed-distance-fields). *ACM Transactions on Graphics*.

*Categories: Computer graphics | Implicit surfaces | Procedural generation*
