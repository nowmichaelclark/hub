# Procedural rivers and lakes

---

In procedural generation, **procedural rivers and lakes** are bodies of water that a program places on a terrain by rule. The central difficulty is agreement: a river must run downhill, a lake must be level and full to its lowest rim, and the ground must lie below the water inside the banks and above it outside. A river that is drawn onto a finished terrain without changing the ground usually breaks at least one of these rules.

There are two orders of work. One starts from the terrain, finds where rain would collect, and cuts the channels there. The other starts from the river network and builds a terrain around it. In both, the size of a channel follows from the area that drains into it, and the ground and the water surface are shaped from the same line.

**Contents**

- 1 Rivers from a terrain
- 2 Terrain from a river network
- 3 Size of the channel
- 4 Shaping the bed and the banks
- 5 The water surface
- 6 Where bodies of water meet
- 7 Tools in game production
- 8 See also
- 9 References

## Rivers from a terrain

The usual start is a map of where water flows. Each cell of the terrain passes its rain to a lower neighbor, and the sum of the arriving cells gives the drainage area (see [[Flow accumulation|Background/Flow accumulation]]). Adrien Peytavie and others describe a river network in 2019 as the set of cells whose drainage area is above a value that the user chooses.[1] A lower value gives more and smaller streams.

A generated terrain has many hollows with no way out, and flow that ends in each one would break the network into pieces. Peytavie and others fill the hollows first, so that a channel for the flow stays open across them.[1] The method is described in [[Depression filling|Background/Depression filling]]. A filled hollow is also a natural place for a lake, because the fill level is the height at which water would run over the lowest point of its rim.

The cells of such a network lie on a grid and turn only in fixed directions, so a river drawn along them zigzags. The network is therefore treated as a graph whose lines are then refined and smoothed.[1]

## Terrain from a river network

Jean-David Génevaux and others reversed the order in 2013.[2] The user draws the outline of a landmass, and river mouths are placed on it. The river tree grows inland from the mouths, branch by branch, with a numbering of the branches that measures how complex the tree is.[2] The land is divided into cells, the [[Voronoi cells|Background/Voronoi diagrams]] of the river nodes, and the crest between two valleys is raised above the rivers on both sides.[2]

The result has no hollows to repair, because every slope was made to lead to a river. The authors name the limits as well. The method can make only terrain that running water shaped, and since the network divides only upstream, it has no deltas or oxbow lakes.[2] A terrain of 3,368 square kilometers (1,300 sq mi) needed 81,853 primitives and about 8 megabytes.[2]

## Size of the channel

Luna Leopold and Thomas Maddock of the U.S. Geological Survey showed in 1953 that the width, the depth and the speed of a river are each a power function of its discharge, the volume of water that passes in a second.[3] Along a river, from small tributaries to the main stem, their average exponents are 0.5 for width, 0.4 for depth and 0.1 for speed.[4] A river with four times the discharge is therefore about twice as wide, 1.7 times as deep and only slightly faster.

Generators estimate the discharge from the drainage area. Génevaux and others use `0.42 * A^0.69`, where `A` is the area of the watershed and the result is in cubic meters per second.[2] Peytavie and others choose the profile of the bed by the Rosgen classification, which sorts rivers by slope and shape, and scale the profile so that its area carries the flow at the given speed.[1] Steep rivers of type A become a chain of falls and basins, gentle ones of type C curve strongly and have a deeper outer bank, and type D is wide, shallow and split into several channels.[1] The natural forms are described in [[River channel patterns|Background/River channel patterns]].

## Shaping the bed and the banks

A river primitive is a curve with a cross-section that changes along it. In the terrain model that Génevaux and others published in 2015, a terrain is a tree whose leaves are such primitives and whose inner nodes combine them.[5] A blend mixes two shapes and does not depend on their order. A replacement does depend on it: the river takes over from the mountain where it has weight, which is how a water course is carved.[5] Lakes are primitives as well, made from a closed outline with a set of growing cross-sections.[5]

Carving along a smooth curve avoids the staircase that appears when each grid cell cuts its own flat piece. The height of the bed must also fall along the curve without a rise. Arnaud Emilien and others enforce this in a stream network by lowering any point that lies too high, and then the points downstream of it.[6]

The banks need the same care as the bed. If the ground beside the water is lower than the water, the surface appears to hang in the air. Raising the ground outside the shoreline and lowering it inside, with both taken from the distance to the same curve, makes the shoreline the place where ground and water cross.

## The water surface

A lake is level, so one height describes it. A river surface falls along its length and is nearly level across it. Peytavie and others define the surface as a function of position and time, built from small animated pieces for calm, rippled and turbulent water, waves, cascades and vortices, which are merged by weight.[1] They estimate that this takes one hour of authoring work where a fluid simulation needed 165 hours of computing.[1] The method does not cover breaking waves, waterfalls or splashes in three dimensions.[1]

If the water level and the ground height are both stored on the same grid, the shoreline is the contour where their difference is zero, and [[marching squares|Background/Marching squares and marching cubes]] can cut the mesh there. The shore then follows a smooth line rather than the squares of the grid.

## Where bodies of water meet

Confluences follow their own rule. Génevaux and others make streams of very different size meet nearly at a right angle, and streams of equal size at a small angle.[2] The water levels must be equal at the point where they join, which means that the smaller stream has to come down to the larger one before they meet.

The mouth of a river in a lake is a second such place, since the river must arrive at the level of the lake. In the Water system of Unreal Engine, all bodies share one mesh, so their surfaces join without a gap, and special materials blend the look of a river into a lake or an ocean.[7] That mesh is a set of tiles chosen from a quadtree in each frame, with half as many vertices at each coarser level.[7]

## Tools in game production

Unreal Engine describes a water body by a spline. A lake is a closed loop whose points share one height. A river is an open line whose points may differ in height, and each point has its own width, depth and speed.[8] A brush carves the landscape beneath them, and the slope beside the water continues either at a set angle until it meets the ground or over a fixed width.[8]

Ubisoft Montreal used a chain of procedural tools for the landscapes of Far Cry 5, released in 2018. The tools set up freshwater networks and generated cliff rocks.[9]

## See also

- [[Terrain erosion|Background/Terrain erosion]]
- [[Procedural waterfalls|Background/Procedural waterfalls]]
- [[Real-time water rendering|Background/Real-time water rendering]]

## References

1. Peytavie, A.; Dupont, T.; Guérin, E.; et al. (2019). ["Procedural Riverscapes"](https://www.cs.purdue.edu/homes/bbenes/papers/Peytavie19CGF.pdf). *Computer Graphics Forum*. 38 (7). doi:10.1111/cgf.13814.
2. Génevaux, J.-D.; Galin, É.; Guérin, É.; et al. (2013). ["Terrain Generation Using Procedural Models Based on Hydrology"](https://www.cs.purdue.edu/homes/bbenes/papers/Genevaux13ToG.pdf). *ACM Transactions on Graphics*. 32 (4): article 143. doi:10.1145/2461912.2461996.
3. Leopold, Luna B.; Maddock, Thomas (1953). ["The hydraulic geometry of stream channels and some physiographic implications"](https://pubs.usgs.gov/publication/pp252). *U.S. Geological Survey Professional Paper 252*. doi:10.3133/pp252.
4. Eschner, T. R. (1982). ["At-a-Station Hydraulic Geometry of the Platte River in South-Central Nebraska"](https://pubs.usgs.gov/of/1982/0436/report.pdf). *U.S. Geological Survey Open-File Report 82-436*.
5. Génevaux, J.-D.; Galin, E.; Peytavie, A.; et al. (2015). ["Terrain Modelling from Feature Primitives"](https://www.cs.purdue.edu/homes/bbenes/papers/Genevaux15CGF.pdf). *Computer Graphics Forum*. 34 (6): 198–210. doi:10.1111/cgf.12530.
6. Emilien, A.; Poulin, P.; Cani, M.-P.; et al. (2015). ["Interactive Procedural Modelling of Coherent Waterfall Scenes"](https://core.ac.uk/download/49486211.pdf). *Computer Graphics Forum*. 34 (6): 22–35. doi:10.1111/cgf.12515.
7. ["Water Meshing System and Surface Rendering"](https://dev.epicgames.com/documentation/unreal-engine/water-meshing-system-and-surface-rendering-in-unreal-engine). *Unreal Engine documentation*. Epic Games. Retrieved December 26, 2026.
8. ["Water Body Actors"](https://dev.epicgames.com/documentation/unreal-engine/water-body-actors-in-unreal-engine). *Unreal Engine documentation*. Epic Games. Retrieved December 26, 2026.
9. ["Houdini: Procedural World Generation of Far Cry 5"](https://80.lv/articles/houdini-procedural-world-generation-of-far-cry-5/). *80 Level*. Retrieved December 26, 2026.

*Categories: Procedural generation | Terrain algorithms | Water*
