# Procedural caves

---

In procedural generation, **procedural caves** are cave systems that a program makes from rules and random values instead of a hand-built model. The methods differ mainly in what they decide first. Some fill a volume with noise and keep whatever holes appear. Others lay out a network of rooms and passages, and only then give the passages a shape.

A network made first lets the generator decide which places are connected. The shape can then be stored as a field of values in space, positive on one side of the rock wall and negative on the other, from which a mesh is extracted. Research systems have used cellular automata, grammars, material layers and shortest paths through a model of the rock, and games such as Minecraft and Deep Rock Galactic have each published parts of their own approach.

**Contents**

- 1 Representing the rock
- 2 Caves from noise
- 3 Cellular automata
- 4 Networks first
  - 4.1 Grammars and moving shapes
  - 4.2 Paths through a geological model
- 5 Passage and chamber shapes
- 6 Cave formations
- 7 Meeting the ground surface
- 8 Caves in games
- 9 See also
- 10 References

## Representing the rock

A height field, which stores one ground height for each point of a map, cannot hold a cave, an arch or an overhang.[1] Voxel methods can, but Adrien Peytavie and others wrote in 2009 that they demand much computing and suit only features of a limited size.[1] Their own system, Arches, stores a two-dimensional grid of stacks, where each stack is a list of layers of material such as bedrock, sand, water or air. A cave is an air layer between two bedrock layers.[1] The authors reported a cave scene with an effective resolution of more than 1,000 by 750 by 8,000 cells that took less than 21 megabytes.[1]

A signed distance function is a second compact form. It gives, for any point, the distance to the nearest surface, with a sign that tells rock from air. Axel Paris and others described cave conduits in 2021 as a tree of such functions, in which simple shapes are joined by Boolean, blending and warping operators.[2] In their system a straight tunnel of 10 meters (33 ft) takes less than one kilobyte.[2]

## Caves from noise

Noise can make a cave through a density function. Ryan Geiss described the method for the GPU in 2007: the function starts as a flat ground plane, and octaves of [[three-dimensional noise|Background/Noise for terrain and placement]] are added to it, each with half the amplitude of the one before.[3] The surface lies where the density is zero.[3] Bending the coordinates with a strong low-frequency noise before the lookup can make caves, tunnels and arches more frequent.[3] A sudden rise of the density below a chosen height gives a hard floor.[3]

A test version of Minecraft of February 10, 2021 added noise caves in two kinds.[4] Mojang compared the first kind, called cheese caves, to the holes in Swiss cheese, which often form caverns of different sizes. The second kind, spaghetti caves, are long and winding tunnels.[4] The older carvers and canyons stayed in the game, except the underwater ones, and combine with the noise caves, and an entrance forms where a noise cave reaches the surface.[4] The same version added aquifers, areas whose water level does not depend on the sea level, which can fill noise caves and make underground lakes. In that version they were used only below a height of 31 blocks.[4]

## Cellular automata

A cellular automaton is a grid of cells that all change in steps by the same rule. Lawrence Johnson, Georgios Yannakakis and Julian Togelius used one for endless two-dimensional cave levels in 2010.[5] Each grid of 50 by 50 cells starts as floor, and half of the cells become rock at random. In each step a cell becomes rock if at least five of its eight neighbors are rock, and floor if not.[5]

The rule alone does not connect neighboring grids. When two grids do not meet, the algorithm picks the two floor cells closest to the shared border, digs a tunnel of fixed width between them, and runs two more steps to smooth it.[5] A map of three by three grids took 349 milliseconds on a laptop with a 1.73 GHz processor.[5] The authors named three dimensions as the obvious next step.[5]

## Networks first

### Grammars and moving shapes

Benjamin Mark, Tudor Berechet, Tobias Mahlmann and Julian Togelius presented a three-dimensional method in 2015 that decides the structure before the shape.[6] An L-system, a grammar that rewrites a string of symbols, drives a virtual turtle and leaves behind a set of structural points. Macros stand for a curve, a straight line or a room, and a part of the dead ends is joined together.[6] The connections follow a curl noise, so that they wind.[6]

A noise-distorted ball then jumps from point to point through the voxels and carves them. The points are never farther apart than the smallest diameter of the ball, which keeps the way open.[6] Respondents in a survey of 30 people missed very tight passages, and the authors traced this to the minimum radius of the ball, which is there to prevent blockages.[6] Marching cubes turns the voxels into a mesh, and triplanar projection, which maps a texture along three axes, covers a surface that has no texture coordinates.[6]

### Paths through a geological model

Paris and others aimed at networks that agree with the geology.[2] The user gives a terrain, geological parameters and key points such as sinks, where water enters, and springs, where it leaves. Sample points are scattered with a Poisson-sphere distribution through the rock, more closely along the horizons, the water table and permeable zones. Each point is linked to its 40 nearest neighbors.[2]

The passages are cheapest paths through this graph, found with the A* search. The cost of an edge falls near a horizon, in permeable rock and in directions parallel to a fracture.[2]

```text
cost of a step in direction p at the place x, summed along the edge:
    distance
  + horizon part:   g(d / r), with g(t) = 3 t^2 - 2 t^3 up to t = 1, then 1
                    d = height above or below the nearest horizon
  + fracture part:  sum over fractures of w * (n . p)^2
                    n = direction across the fracture, p of length 1
  + permeability:   higher in tight rock
```

The paper prints the fracture part as `1 - (n . p)^2`, which does the opposite of what its own text says; the form above follows the text.

A proximity test then removes surplus edges, and its one parameter `y` controls how dense the network is.[2] With `d` as the cost of the cheapest path, the link between the key points `a` and `b` is dropped if some other key point `k` satisfies `d(a, k)^y + d(k, b)^y < d(a, b)^y`. A small `y` keeps many links and gives loops, and a large one gives a tree-like cave. A second stage adds side branches and bends each path by up to 4 meters (13 ft).[2] The skeletons of the example networks each took less than a second to compute. Linking the sample points to their neighbors took up to three seconds in the most complex cases, and turning a volume of 1 by 1 by 0.4 kilometers into a mesh at half-meter precision took up to two minutes.[2]

The authors also collected the numbers of 34 real caves, which a generator can be held to.[2] The mean length of a branch was 8 to 331 m, and a junction or an end had 1.8 to 2.6 passages on average, so real caves are mostly long tubes with few loops. The directions of the passages were spread nearly evenly, with an entropy of 0.8 to 1.0 where 1 is fully even. The mean way between two points was 2.3 to 55.7 branches.[2]

## Passage and chamber shapes

Paris and others label each edge of their network from its slope and its distance to the water table.[2] They call this a simple strategy, because geomorphology gives no precise criteria for the shapes of [[real passages|Background/Caves in nature]].[2] Shafts and pits are roughly round tubes. Level passages above the water table become canyons or keyholes, and passages below it follow a soluble bed.[2] Each shape is a closed curve swept along a line, and very winding passages are unions of spheres instead.[2] A chamber forms where a passage crosses a zone of weakened rock.[2]

Small irregularities of the wall come from noise. The operators that combine the shapes include [[blending|Background/Smooth blending of distance fields]], which rounds the edge where two shapes meet.[2]

## Cave formations

Mark and others placed stalactites after the cave was carved. A low-frequency noise chose the regions, a high-frequency noise chose the points inside them, and a cellular automaton found the floor and the ceiling and grew the shapes over several frames.[6] The authors wrote that they used the method only for stalactites.[6] Paris and others left stalactites and stalagmites to future work.[2] The Arches system makes rock piles from a repeating tile of [[Voronoi cells|Background/Voronoi diagrams]] that are eroded once in advance. Its large cave scene has such piles in the tunnels and at the bottom of a chasm.[1]

## Meeting the ground surface

A cave that is modeled on its own must still be [[joined to the terrain|Background/Cracks and seams in generated meshes]]. Paris and others convert the terrain to a distance function and define the final model as the difference between the terrain and the caves.[2] The documentation of Terrain3D, a terrain system for the Godot engine, says that its holes work for the picture and for collision, and that tunnels and caves need meshes of the user's own or a voxel terrain.[7]

## Caves in games

Ghost Ship Games described the caves of Deep Rock Galactic to *PCGamesN*. Lead programmer Jonas Møller said that the team first tried to let the computer generate everything, and then moved to a mixed method: the developers put up simple shapes by hand and generate the level from them.[8] The tunnels are drilled during generation with the same operation that players use to dig.[8] Where the designed parts of a level intersect, they can create entirely new caves, with drops of 100 meters (330 ft), which Møller called the most spectacular results.[8]

## See also

- [[Surface nets|Background/Surface nets]]
- [[Terrain erosion|Background/Terrain erosion]]
- [[Procedural rock formations|Background/Procedural rock formations]]
- [[2D level generation|Background/2D level generation]]
- [[Lipschitz bounds for distance fields|Background/Lipschitz bounds for distance fields]]
- [[Percolation in random fields|Background/Percolation in random fields]]
- [[Persistent homology|Background/Persistent homology]]

## References

1. Peytavie, A.; Galin, E.; Grosjean, J.; et al. (2009). ["Arches: a Framework for Modeling Complex Terrains"](https://perso.liris.cnrs.fr/egalin/Articles/2009-arches.pdf). *Computer Graphics Forum*. 28 (2): 457–467.
2. Paris, A.; Guérin, E.; Peytavie, A.; et al. (2021). ["Synthesizing Geologically Coherent Cave Networks"](https://diglib.eg.org/handle/10.1111/cgf14420). *Computer Graphics Forum*. 40 (7): 277–287. doi:10.1111/cgf.14420.
3. Geiss, Ryan (2007). ["Chapter 1. Generating Complex Procedural Terrains Using the GPU"](https://developer.nvidia.com/gpugems/GPUGems3/gpugems3_ch01.html). *GPU Gems 3*. NVIDIA. Retrieved December 26, 2026.
4. ["Minecraft Snapshot 21w06a"](https://minecraft.net/en-us/article/minecraft-snapshot-21w06a). *Minecraft*. Mojang Studios. February 10, 2021. Retrieved December 26, 2026.
5. Johnson, L.; Yannakakis, G. N.; Togelius, J. (2010). ["Cellular automata for real-time generation of infinite cave levels"](https://www.um.edu.mt/library/oar/bitstream/123456789/22895/1/Cellular_automata_for_real-time_generation_of.pdf). *PCGames 2010*. Monterey, California.
6. Mark, B.; Berechet, T.; Mahlmann, T.; et al. (2015). ["Procedural Generation of 3D Caves for Games on the GPU"](https://core.ac.uk/download/83789683.pdf). *Foundations of Digital Games*. Pacific Grove, California.
7. ["Tips"](https://terrain3d.readthedocs.io/en/latest/docs/tips.html). *Terrain3D documentation*. Retrieved December 26, 2026.
8. ["Making it in Unreal: how Minecraft met Left 4 Dead in the caves of Deep Rock Galactic"](https://www.pcgamesn.com/deep-rock-galactic/deep-rock-galactic-unreal-engine-4). *PCGamesN*. Retrieved December 26, 2026.

*Categories: Procedural generation | Terrain algorithms | Computer graphics*
