# Procedural rock formations

---

In procedural generation, **procedural rock formations** are arches, spires, cliffs, boulders and similar shapes that a program builds from rules. They need a different description of the ground from hills and valleys, because a height field has one height at each place and cannot hold an overhang. The methods described here use a volume: a grid of small cubes, stacks of material layers, or functions that define the surface.

The methods copy one of two things. Some copy the process, and wear a block of rock away where it is exposed or weak. Others copy the result, and combine simple shapes, layers and cracks into a form that looks worn.

**Contents**

- 1 Imitating weathering
  - 1.1 Rock that carries its own weight
- 2 Building from implicit shapes
  - 2.1 Features on a terrain
  - 2.2 Cliffs from blocks
- 3 Joints and rock piles
- 4 See also
- 5 References

## Imitating weathering

Matthew Beardall and others made the goblins of Utah in 2007 with a rule for the weathering of round shapes.[1] The rock is a grid of cubes. Around each cube at the surface the program places a ball and measures how much of it is air. A corner has more air around it than a flat face, so corners wear away first.[1] The rate also depends on the resistance of each cube, which changes from one layer to the next and within a layer.[1]

Balls of different sizes and shapes give different weathered forms, and a larger ball costs more time. With 100,000 to 110,000 active cubes, one step took 33 milliseconds with a radius of one and 1,891 milliseconds with a radius of seven.[1] The natural process is described in [[Rock landforms in nature|Background/Rock landforms in nature]].

Adrien Peytavie and others noted in 2009 that a height field cannot represent overhangs, arches or caves. In their Arches system, a terrain is a grid of stacks, and each stack holds layers of bedrock, sand, rocks, water or air.[2]

The editing tools of the system include erosion. One mode turns bedrock at the surface into sand, and another cracks it along its joints into large pieces. The loose material then slides until it rests at a stable angle, which they set at 30 to 35 degrees for sand and 40 to 45 degrees for rocks.[2]

### Rock that carries its own weight

Sandstone gets harder where it is pressed. The grains lock together, so the parts that carry a load wear slowly, and those that carry nothing crumble. This explains why arches and mushroom rocks stand.[3] Z. Yang and others simulated it in 2025 with a program called Arenite.[3] The rock is a cloud of particles. At each step the stress in each particle is computed from the weight, with the help of a grid, and each particle at the surface gets one of two erodibilities, which scale the wear by wind and water:

```text
erodibility = weak rock   (0.0001 a year)   if the pressure is below a threshold
              strong rock (0.000001 a year) if it is above
```

Wind wears faces that it hits, running water wears channels, and loose grains slide down and settle.[3] From simple starting blocks, with layers, wind and water sources set by the user, these rules give arches, mushroom rocks, alcoves and buttes. Caves grow from a water course painted inside the block.[3] A run used 1 to 3 million particles, took about 0.2 seconds for each step of 1,000 years, and stayed under five minutes on a graphics card for workstations.[3] A block that is worn loose does fall, but the growth of cracks is not simulated.[3]

A cheap imitation needs no stress solver. For each solid cell, the weight above it divided by the solid area around it at its height gives a rough pressure. Cells with a low value at the surface are removed first. Whether this gives good arches has to be tried.

## Building from implicit shapes

### Features on a terrain

Axel Paris and others added three-dimensional features to height-field terrain in 2019.[4] The method can import an existing height field and add features to it. The features are trees of implicit shapes, which are defined by functions instead of a stored surface. Their examples are slot canyons, sea arches, stratified cliffs, hoodoos and karst caves.[4] The positions come from Poisson sampling, and the shapes grow by rules guided by the erosion of rock layers and by a process called invasion percolation.[4] The authors state that earlier structures that store a volume in memory need too much of it for large scenes.[4] Ways to join implicit shapes are described in [[Smooth blending of distance fields|Background/Smooth blending of distance fields]].

### Cliffs from blocks

A second method by Paris and others, from 2020, covers steep walls such as cliffs and crags.[5] It spreads fractures through the bedrock to make a set of blocks that fit together, each of which is an implicit volume. The set of blocks is repeated over the vertical parts of the terrain and combined with unions and blends. The user can prescribe certain blocks, change their shape, or let them follow the layers of the rock.[5]

## Joints and rock piles

Peytavie and others build piles of loose rock from a cubic tile instead of simulating collisions. The points in the tile keep a minimum distance from one another, and each gets a [[Voronoi cell|Background/Voronoi diagrams]], the region closest to that point. Each cell is eroded once in advance into a worn stone, less so near the points where it touches its neighbors, and the tile repeats through space.[2] Stones are placed only where the material layers contain rock. The stones touch each other, but the authors cannot guarantee that a pile would be stable.[2] A tile of 50 stones took about 19 to 30 seconds to prepare, and placing nearly 3,000 stones took less than half a second.[2] They note that recurring patterns of rocks may appear, as with any repeating tile, but they saw no disturbing ones in their own results.[2]

## See also

- [[Procedural caves|Background/Procedural caves]]
- [[Art without imported files in 3D|Background/Art without imported files in 3D]]
- [[Cracks and seams in generated meshes|Background/Cracks and seams in generated meshes]]
- [[Marching squares and marching cubes|Background/Marching squares and marching cubes]]
- [[Gyroids|Background/Gyroids]]
- [[Cracks, fragments and soft cells|Background/Cracks, fragments and soft cells]]

## References

1. Beardall, M.; Farley, M.; Ouderkirk, D.; et al. (2007). ["Goblins by Spheroidal Weathering"](https://students.cs.byu.edu/~jones/cgnp/papers/goblins.pdf). *Eurographics Workshop on Natural Phenomena*.
2. Peytavie, A.; Galin, E.; Grosjean, J.; et al. (2009). ["Arches: a Framework for Modeling Complex Terrains"](https://perso.liris.cnrs.fr/egalin/Articles/2009-arches.pdf). *Computer Graphics Forum*. 28 (2): 457–467.
3. Yang, Z.; Jain, A.; Cordonnier, G.; et al. (2025). ["Arenite: A Physics-based Sandstone Simulator"](https://doi.org/10.1145/3731201). *ACM Transactions on Graphics*. 44 (4). doi:10.1145/3731201.
4. Paris, A.; Galin, E.; Peytavie, A.; et al. (2019). ["Terrain Amplification with Implicit 3D Features"](https://perso.liris.cnrs.fr/aparis/public_html/projects/paris2019_3D.html). *ACM Transactions on Graphics*. 38 (5): 147:1–147:15.
5. Paris, A.; Peytavie, A.; Guérin, E.; et al. (2020). ["Modeling Rocky Scenery using Implicit Blocks"](https://perso.liris.cnrs.fr/aparis/public_html/projects/paris2020_Blocks.html). *The Visual Computer*. 36 (10): 2251–2261.

*Categories: Procedural generation | Terrain algorithms | Computer graphics*
