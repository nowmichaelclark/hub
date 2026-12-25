# Procedural rock formations

---

In procedural generation, **procedural rock formations** are arches, spires, cliffs, boulders and similar shapes that a program builds from rules. They need a different description of the ground from hills and valleys, because a height field has one height at each place and cannot hold an overhang. Most methods use a volume: a grid of small cubes, stacks of material layers, or a field of distances to the surface.

The methods copy one of two things. Some copy the process, and wear a block of rock away where it is exposed or weak. Others copy the result, and combine simple shapes, layers and cracks into a form that looks worn.

**Contents**

- 1 Imitating weathering
- 2 Building from implicit shapes
  - 2.1 Features on a terrain
  - 2.2 Cliffs from blocks
- 3 Joints and rock piles
- 4 See also
- 5 References

## Imitating weathering

Matthew Beardall and others made the goblins of Utah in 2007 with a rule for the weathering of round shapes.[1] The rock is a grid of cubes. Around each cube at the surface the program places a ball and measures how much of it is air. A corner has more air around it than a flat face, and a hollow has less, so corners wear away first.[1] The rate also depends on the resistance of each cube, which changes from one layer to the next and within a layer.[1]

The size of the ball sets the size of the features and the cost. With about 100,000 cubes at the surface, one step took from 33 to 1,891 milliseconds as the radius grew from one cube to seven.[1] The natural process is described in [[Rock landforms in nature|Background/Rock landforms in nature]].

Adrien Peytavie and others built erosion into the editing tools of their Arches system in 2009. One mode wears bedrock into sand step by step, and another breaks it along its joints into large pieces. The loose material then slides until it rests at a stable angle, which they set at 30 to 35 degrees for sand and 40 to 45 degrees for rocks.[2]

## Building from implicit shapes

### Features on a terrain

Axel Paris and others added three-dimensional features to height-field terrain in 2019.[3] The terrain keeps its height field where that is enough, and features are trees of implicit shapes, which are functions whose zero level is the surface. Their examples are slot canyons, sea arches, stratified cliffs, hoodoos and karst caves.[3] The positions come from Poisson sampling, and the shapes grow by rules that follow the erosion of layers and the paths of water through rock.[3] The authors chose this form because grids of cubes take too much memory in large scenes.[3]

The operators are the same as in [[Smooth blending of distance fields|Background/Smooth blending of distance fields]].

### Cliffs from blocks

A second method by Paris and others, from 2020, covers steep walls such as cliffs and crags.[4] It spreads fractures through a piece of bedrock and turns the space between them into blocks, each of which is an implicit volume. The set of blocks is repeated over the vertical parts of the terrain and combined with unions and blends. The user can prescribe certain blocks, change their shape, or let them follow the layers of the rock.[4]

## Joints and rock piles

To avoid the cost of a physical simulation, Peytavie and others build piles of loose rock from a cubic tile. Evenly spread points in the tile each get a [[Voronoi cell|Background/Voronoi diagrams]], the region closest to that point. Each cell becomes a stone with worn corners, and the tile repeats through space.[2] Stones are placed only where the material layers contain rock. The stones touch each other, but the authors cannot guarantee that a pile would be stable.[2] A tile of 50 stones took about 19 to 30 seconds to prepare, and placing nearly 3,000 stones took less than half a second.[2] They note that a repeated tile can show recurring patterns.[2]

## See also

- [[Procedural caves|Background/Procedural caves]]
- [[Art without imported files in 3D|Background/Art without imported files in 3D]]
- [[Cracks and seams in generated meshes|Background/Cracks and seams in generated meshes]]
- [[Marching squares and marching cubes|Background/Marching squares and marching cubes]]
- [[Gyroids|Background/Gyroids]]

## References

1. Beardall, M.; Farley, M.; Ouderkirk, D.; et al. (2007). ["Goblins by Spheroidal Weathering"](https://students.cs.byu.edu/~jones/cgnp/papers/goblins.pdf). *Eurographics Workshop on Natural Phenomena*.
2. Peytavie, A.; Galin, E.; Grosjean, J.; et al. (2009). ["Arches: a Framework for Modeling Complex Terrains"](https://perso.liris.cnrs.fr/egalin/Articles/2009-arches.pdf). *Computer Graphics Forum*. 28 (2): 457–467.
3. Paris, A.; Galin, E.; Peytavie, A.; et al. (2019). ["Terrain Amplification with Implicit 3D Features"](https://perso.liris.cnrs.fr/aparis/public_html/projects/paris2019_3D.html). *ACM Transactions on Graphics*. 38 (5): 147:1–147:15.
4. Paris, A.; Peytavie, A.; Guérin, E.; et al. (2020). ["Modeling Rocky Scenery using Implicit Blocks"](https://perso.liris.cnrs.fr/aparis/public_html/projects/paris2020_Blocks.html). *The Visual Computer*. 36 (10): 2251–2261.

*Categories: Procedural generation | Terrain algorithms | Computer graphics*
