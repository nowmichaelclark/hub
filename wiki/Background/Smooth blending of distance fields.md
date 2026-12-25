# Smooth blending of distance fields

---

In computer graphics, **smooth blending** joins shapes that are described by functions so that they flow into each other instead of meeting at a sharp crease. The shapes are usually signed distance fields, functions that give the distance from any point to the nearest surface, negative on one side and positive on the other. Smooth blending gives a cave tunnel a rounded entry into a chamber, and it lets a rock arch grow out of its two pillars.

A blend is a small change to an ordinary union. The union takes the smaller of two distances, and the blend takes a little less than that wherever the two are close. The change has side effects: shapes swell where they overlap, they attract each other before they touch, thin details can vanish, and the result is no longer an exact distance.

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

With negative values inside, the union of two shapes A and B is the minimum of their fields, the intersection is the maximum, and the difference is `max(A, -B)`.[1] The minimum and the maximum are continuous, but their slope jumps where the two values are equal, so the surface has a crease along that line.[1] For rock that broke along a flat joint this crease is wanted. For soft or water-worn shapes it is not.

Smooth joints came first from another family of shapes. James Blinn's method of 1982 gives each shape a bump of influence and adds the bumps together, which joins neighboring shapes smoothly.[2] Ricci's operator of 1973 can be set anywhere between such a sum and a sharp union.[2]

## The smooth union

The smooth union of two distance fields is the minimum less a correction:

```text
h = max(r - |a - b|, 0) / r
smooth union = min(a, b) - (r / 6) * h^3
```

Here `a` and `b` are the two distances and `r` is the blending radius. The correction is greatest where the distances are equal, at one sixth of `r`, and it falls to zero where they differ by `r` or more.[1] Outside that band the result is exactly the ordinary union, so a shape far from the joint keeps its form. A smooth intersection or difference follows from the same formula with the signs changed.

The blend always adds material to a union, because it only lowers the value. In a cave, where the shapes are pieces of air, the same formula makes the open space larger at each joint.

## The tree of shapes

A scene of many shapes is a tree. The leaves are simple shapes and the inner nodes are operations. The BlobTree, published by Brian Wyvill, Andrew Guy and Eric Galin in 1999, treats blending and warping in the same way as union, difference and intersection, as nodes of one tree.[3] A joint between two shapes can be set anywhere between a full blend and a plain union.[3]

Each leaf and each node has a box around the space that it can affect. A point outside the box skips the whole branch.[3] This is what makes large scenes possible, since a query reads only the shapes near it. The box must include the blending radius, because a blend changes the field outside the shape itself.

The order of the nodes matters. A smooth union of three shapes gives slightly different values when the pairs are joined in another order, because the correction of the first joint feeds into the second. A program that computes the same place from two lists, such as two neighboring blocks of a cave, must join the shapes in one fixed order to get the same surface.

## Side effects of blending

Olivier Gourmel and others listed four known problems of blended shapes in 2013.[2]

- **Bulging:** the joint swells where shapes overlap, for example where two rods of equal thickness cross.
- **Blending at a distance:** shapes deform toward each other before they touch.
- **Absorption:** a small or thin shape is smoothed and swollen when it joins a large one, and its detail is lost.
- **Unwanted closing:** the added material can fill a hole that was meant to stay open.

The last two matter for generated places. A narrow tunnel beside a big chamber can merge into it over a long distance, and a rock pillar in a narrow passage can close the way.

## What happens to the distance

### Distance bounds

A true distance changes by at most 1 meter for each meter of movement. Such a function is called 1-Lipschitz, and the number is its Lipschitz constant.[1] If the constant of a function is known to be some number L, then the value divided by L is never more than the true distance, and it can be used as a safe lower bound.[1]

This property supports two common shortcuts. Sphere tracing, a way to draw such shapes without a mesh that John Hart described in 1996, steps along a ray by the bound and cannot pass through a surface.[4][5] A mesher can also test the center of a block: if the bound there is greater than the distance to the corners, the block has no surface and can be skipped. Both fail if the bound is too optimistic, and then leave holes or missing blocks.

### Warps and noise

A warp moves the point before the shape reads it, which bends straight shapes. The gradient is multiplied by the change that the warp makes to space, so the field is no longer an exact distance.[1] Noise added to the position acts in the same way.[1] The Lipschitz constant must then be estimated again, and it rises with the height of the noise and with its frequency.

A program that only needs a mesh can accept a rough distance, since the mesh depends on where the value is zero. Tests that use the size of the value, such as the thickness of rock over a cave or the space for a camera, need a margin.

## Gradient-based blending

Gourmel and others proposed an operator that looks at the gradients of the two fields as well as their values.[2] Where the surfaces meet at a clear angle it blends fully, and where they run nearly parallel it acts as a plain union. This limits bulging, blending at a distance and the loss of small details.[2] The operator is stored in a precomputed three-dimensional table of 128 values on each side, which took 600 milliseconds to fill on the authors' processor.[2]

## See also

- [[Art without imported files in 3D|Background/Art without imported files in 3D]]
- [[Marching squares and marching cubes|Background/Marching squares and marching cubes]]
- [[Procedural caves|Background/Procedural caves]]
- [[Procedural rock formations|Background/Procedural rock formations]]

## References

1. Galin, Eric (September 5, 2024). ["Implicit Surfaces"](https://perso.liris.cnrs.fr/egalin/M2/Implicits/1-modeling.pdf). Computer Graphics course. Université Lyon 1.
2. Gourmel, O.; Barthe, L.; Cani, M.-P.; et al. (2013). ["A Gradient-Based Implicit Blend"](https://core.ac.uk/download/50538578.pdf). *ACM Transactions on Graphics*. 32 (2): article 12. doi:10.1145/2451236.2451238.
3. Wyvill, Brian; Guy, Andrew; Galin, Eric (1999). ["Extending the CSG Tree: Warping, Blending and Boolean Operations in an Implicit Surface Modeling System"](https://perso.liris.cnrs.fr/eric.galin/Articles/1999-blobtree-model.pdf). *Computer Graphics Forum*. 18 (2): 149–158.
4. Hart, John C. (1996). ["Sphere tracing: a geometric method for the antialiased ray tracing of implicit surfaces"](https://doi.org/10.1007/s003710050084). *The Visual Computer*. 12: 527–545. doi:10.1007/s003710050084.
5. Galin, Eric (September 4, 2024). ["Signed Distance Fields"](https://perso.liris.cnrs.fr/egalin/M2/Implicits/2-ray-tracing.pdf). Computer Graphics course. Université Lyon 1.

*Categories: Computer graphics | Implicit surfaces | Procedural generation*
