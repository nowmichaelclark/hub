# Smooth blending of distance fields

---

In computer graphics, **smooth blending** joins shapes that are described by functions so that they flow into each other instead of meeting at a sharp crease. The shapes are usually signed distance fields, functions that give the distance from any point to the nearest surface, negative on one side and positive on the other. The blend replaces the crease along the joint with a rounded transition.

A blend is a small change to an ordinary union. The union takes the smaller of two distances, and the blend takes a little less than that wherever the two are close. The change has side effects: shapes swell where they join, they blend before they touch, and thin details are smoothed away. Functions made by such operations are in general no longer exact distances.

**Contents**

- 1 Combining shapes
- 2 The smooth union
- 3 The tree of shapes
- 4 Side effects of blending
- 5 What happens to the distance
  - 5.1 Distance bounds
  - 5.2 Warps and noise
- 6 Gradient-based blending
- 7 See also
- 8 References

## Combining shapes

With negative values inside, the union of two shapes A and B is the minimum of their fields, the intersection is the maximum, and the difference is `max(A, -B)`.[1] The minimum and the maximum are continuous, but their slope jumps where the two values are equal, so the surface has a crease along that line.[1]

Another way to a smooth joint is to add fields together. It uses fields of another kind, which are positive and grow smaller with the distance from the shape. The sum that James Blinn used in 1982 is a standard operator for smooth blends. Ricci's operator of 1973 replaces the sum with a formula whose exponent controls how sharp the blend is.[2]

## The smooth union

The smooth union of two distance fields is the minimum less a correction:

```text
h = max(r - |a - b|, 0) / r
smooth union = min(a, b) - (r / 6) * h^3
```

Here `a` and `b` are the two distances and `r` is the blending radius. The correction is greatest where the distances are equal, at one sixth of `r`, and it falls to zero where they differ by `r` or more.[1] Outside that band the result is exactly the ordinary union, so a shape far from the joint keeps its form. Inside the band the blend adds material to the union, because it only lowers the value.

## The tree of shapes

A scene of many shapes is a tree. The leaves are simple shapes and the inner nodes are operations. The BlobTree, published by Brian Wyvill, Andrew Guy and Eric Galin in 1999, treats blending and warping in the same way as union, difference and intersection, as nodes of one tree.[3] A joint between two shapes can be set anywhere between a full blend and a plain union.[3]

Each leaf and each node has a box around the space that it can affect. When a ray is followed through the scene, it is tested against the boxes first, and a branch whose box it misses is not searched further.[3]

## Side effects of blending

Olivier Gourmel and others listed four known problems of blended shapes in 2013. The first is bulging, an unwanted swelling at the joint. The second is that shapes blend at a distance, before they touch. The third is absorption: sharp and thin details are smoothed and swell when they join a larger shape. The fourth concerns topology, since the added material can fill a hole that the designer meant to keep.[2]

## What happens to the distance

### Distance bounds

A true distance changes by at most 1 meter for each meter of movement. Such a function is called 1-Lipschitz, and the number is its Lipschitz constant.[1] If the constant of a function is known to be some number L, then the value divided by L is never more than the true distance, and it can be used as a safe lower bound.[1]

Sphere tracing uses this property. It draws such shapes without a mesh, and John Hart described it in a paper of 1996.[4] At each step, a point on the ray moves forward by the value of the function divided by its Lipschitz constant, a distance within which there can be no surface.[5]

### Warps and noise

A warp moves the point before the shape reads it, which bends straight shapes. The gradient is multiplied by a matrix that describes how the warp changes space.[1] Noise added to the position is one such warp.[1] The course notes of Eric Galin state that a signed function of this kind is in general not the exact distance to the surface.[1]

## Gradient-based blending

Gourmel and others proposed an operator that looks at the gradients of the two fields as well as their values.[2] Where the gradients are at right angles it blends fully, and where they point the same way it acts as a plain union. The authors reported that this prevents bulging and blending at a distance, and that sharp details can be added without swelling.[2] Their fields are not signed distances: a value above 0.5 means inside, and the value falls with the distance.[2] The operator is stored in a precomputed three-dimensional table of 128 values on each side, which took 600 milliseconds to fill on the authors' processor.[2]

## See also

- [[Art without imported files in 3D|Background/Art without imported files in 3D]]
- [[Marching squares and marching cubes|Background/Marching squares and marching cubes]]
- [[Procedural caves|Background/Procedural caves]]
- [[Procedural rock formations|Background/Procedural rock formations]]
- [[Surface nets|Background/Surface nets]]
- [[Lipschitz bounds for distance fields|Background/Lipschitz bounds for distance fields]]

## References

1. Galin, Eric (September 5, 2024). ["Implicit Surfaces"](https://perso.liris.cnrs.fr/egalin/M2/Implicits/1-modeling.pdf). Computer Graphics course. Université Lyon 1.
2. Gourmel, O.; Barthe, L.; Cani, M.-P.; et al. (2013). ["A Gradient-Based Implicit Blend"](https://core.ac.uk/download/50538578.pdf). *ACM Transactions on Graphics*. 32 (2): article 12. doi:10.1145/2451236.2451238.
3. Wyvill, Brian; Guy, Andrew; Galin, Eric (1999). ["Extending the CSG Tree: Warping, Blending and Boolean Operations in an Implicit Surface Modeling System"](https://perso.liris.cnrs.fr/eric.galin/Articles/1999-blobtree-model.pdf). *Computer Graphics Forum*. 18 (2): 149–158.
4. Hart, John C. (1996). ["Sphere tracing: a geometric method for the antialiased ray tracing of implicit surfaces"](https://doi.org/10.1007/s003710050084). *The Visual Computer*. 12 (10): 527–545. doi:10.1007/s003710050084.
5. Galin, Eric (September 4, 2024). ["Signed Distance Fields"](https://perso.liris.cnrs.fr/egalin/M2/Implicits/2-ray-tracing.pdf). Computer Graphics course. Université Lyon 1.

*Categories: Computer graphics | Implicit surfaces | Procedural generation*
