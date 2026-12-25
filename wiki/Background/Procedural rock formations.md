# Procedural rock formations

---

In procedural generation, **procedural rock formations** are arches, spires, cliffs, boulders and similar shapes that a program builds from rules. They need a different description of the ground from hills and valleys, because a height field has one height at each place and cannot hold an overhang. Most methods use a volume: a grid of small cubes, stacks of material layers, or a field of distances to the surface.

The methods copy one of two things. Some copy the process, and wear a block of rock away where it is exposed or weak. Others copy the result, and combine simple shapes, layers and cracks into a form that looks worn. The second is faster and easier to control, and the first finds shapes that nobody described in advance.

**Contents**

- 1 Imitating weathering
- 2 Building from implicit shapes
  - 2.1 Features on a terrain
  - 2.2 Cliffs from blocks
- 3 Layers
- 4 Cracks and columns
- 5 Rock piles
- 6 From a field to a mesh
- 7 See also
- 8 References

## Imitating weathering

Matthew Beardall and others made the goblins of Utah in 2007 with a rule for the weathering of round shapes.[1] The rock is a grid of cubes. Around each cube at the surface the program places a ball and measures how much of it is air. A corner has more air around it than a flat face, and a hollow has less, so corners wear away first.[1] The rate also depends on the resistance of each cube, which changes from one layer to the next and within a layer.[1] Soft layers become necks and hard ones become caps.

The size of the ball sets the size of the features and the cost. With about 100,000 cubes at the surface, one step took from 33 to 1,891 milliseconds as the radius grew from one cube to seven.[1] The natural process is described in [[Rock landforms in nature|Background/Rock landforms in nature]].

Adrien Peytavie and others built erosion into the editing tools of their Arches system in 2009. One mode wears bedrock into sand step by step, and another breaks it along its joints into large pieces. The loose material then slides until it rests at a stable angle, which they set at 30 to 35 degrees for sand and 40 to 45 degrees for rocks.[2]

## Building from implicit shapes

### Features on a terrain

Axel Paris and others added three-dimensional features to height-field terrain in 2019.[3] The terrain keeps its height field where that is enough, and features are trees of implicit shapes, which are functions whose zero level is the surface. Their examples are slot canyons, sea arches, stratified cliffs, hoodoos and karst caves.[3] The positions come from Poisson sampling, and the shapes grow by rules that follow the erosion of layers and the paths of water through rock.[3] The authors chose this form because grids of cubes take too much memory in large scenes.[3]

The operators are the same as in [[Smooth blending of distance fields|Background/Smooth blending of distance fields]]. A union with a soft joint connects the pillars of an arch to its span, and a soft difference cuts the opening.

### Cliffs from blocks

A second method by Paris and others, from 2020, covers steep walls such as cliffs and crags.[4] It spreads fractures through a piece of bedrock and turns the space between them into blocks, each of which is an implicit volume. The set of blocks is repeated over the vertical parts of the terrain and combined with unions and blends. The user can prescribe certain blocks, change their shape, or let them follow the layers of the rock.[4]

## Layers

In real rock, layers run through a whole landscape, so two spires beside each other show the same bands. A generator gets this effect if hardness is a function of the height in the world and not of the height in the single form. Adding a tilt or a slow wave to that height gives sloping or folded layers.

The layers can act on the shape, the color or both. In the shape they push the surface back where the rock is soft, by a small amount that fits the size of the grid. Layers thinner than a grid cell cannot appear in the shape at all, and are better left to the color.

## Cracks and columns

Joints give rock its blocks. In the method of Peytavie and others, fractured pieces follow the cells of a [[Voronoi diagram|Background/Voronoi diagrams]], the regions closest to each of a set of points.[2] The same pattern can lower a surface along the borders between cells, which draws grooves without splitting the rock.

Basalt columns are prisms with flat faces and sharp edges. A grid of cubes or a distance field rounds such edges, unless the grid is very fine. Building each column directly as a prism over a Voronoi cell keeps the edges and needs fewer triangles.

## Rock piles

A pile of loose rocks is too costly to simulate one stone at a time. Peytavie and others fill a cubic tile with evenly spread points, turn the region of each point into a stone, wear its corners, and repeat the tile through space.[2] Stones are placed only where the material layers contain rock. The stones touch each other, but the authors cannot guarantee that a pile would be stable.[2] A tile of 50 stones took about 19 to 30 seconds to prepare, and placing nearly 3,000 stones took less than half a second.[2] They note that a repeated tile can show recurring patterns.[2]

## From a field to a mesh

A field becomes a mesh by one of the methods in [[Marching squares and marching cubes|Background/Marching squares and marching cubes]] or by [[surface nets|Background/Surface nets]]. Rock makes three problems visible. Noise can cut a thin neck and leave the top floating, which a check for separate parts can find. Sharp edges turn into small steps unless the vertices are moved onto the true surface. Long thin triangles at a steep foot catch the light in stripes.

The place where a form meets the ground needs a decision as well. A form that ends exactly at ground level shows gaps where the ground is uneven, so the usual solution is to continue it some way below the surface. The line where the rock enters the ground stays visible unless the color or the shape changes gradually across it.

## See also

- [[Procedural caves|Background/Procedural caves]]
- [[Art without imported files in 3D|Background/Art without imported files in 3D]]
- [[Cracks and seams in generated meshes|Background/Cracks and seams in generated meshes]]
- [[Gyroids|Background/Gyroids]]

## References

1. Beardall, M.; Farley, M.; Ouderkirk, D.; et al. (2007). ["Goblins by Spheroidal Weathering"](https://students.cs.byu.edu/~jones/cgnp/papers/goblins.pdf). *Eurographics Workshop on Natural Phenomena*.
2. Peytavie, A.; Galin, E.; Grosjean, J.; et al. (2009). ["Arches: a Framework for Modeling Complex Terrains"](https://perso.liris.cnrs.fr/egalin/Articles/2009-arches.pdf). *Computer Graphics Forum*. 28 (2): 457–467.
3. Paris, A.; Galin, E.; Peytavie, A.; et al. (2019). ["Terrain Amplification with Implicit 3D Features"](https://perso.liris.cnrs.fr/aparis/public_html/projects/paris2019_3D.html). *ACM Transactions on Graphics*. 38 (5): 147:1–147:15.
4. Paris, A.; Peytavie, A.; Guérin, E.; et al. (2020). ["Modeling Rocky Scenery using Implicit Blocks"](https://perso.liris.cnrs.fr/aparis/public_html/projects/paris2020_Blocks.html). *The Visual Computer*. 36 (10): 2251–2261.

*Categories: Procedural generation | Terrain algorithms | Computer graphics*
