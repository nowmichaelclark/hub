# Terrain erosion

---

**Terrain erosion** is the wearing away of the land surface by running water, gravity and weathering. In computer graphics, the term also covers the simulations that imitate these processes so that generated landscapes look shaped by time. In nature, rivers and runoff cut channels and carry sediment downhill, where it settles in floodplains and fans, while broken rock falls and slides until slopes reach a stable angle. Over long periods, the balance between the uplift of the crust and the cutting of rivers sets the steepness of channels and the relief of mountain ranges, while the rock below shapes the branching pattern of valleys and ridges.

Terrain generators that start from fractal noise lack these features, so many of them add an erosion pass. Thermal erosion moves material down any slope steeper than a set angle and leaves talus-like slopes. Hydraulic erosion moves water over the terrain, either as many single particles or as a layer of water on a grid, and lets the water pick up and drop sediment. Stream power models work at the scale of whole mountain ranges: they compute where water drains and lower the land according to drainage area and slope, against a map of uplift. Each method trades realism, scale, speed and control in a different way.

**Contents**

- 1 Erosion in nature
  - 1.1 Running water
  - 1.2 Weathering, talus and mass wasting
  - 1.3 Uplift and the stream power law
  - 1.4 Drainage patterns
- 2 Erosion in terrain generation
  - 2.1 Early work
  - 2.2 Thermal erosion
  - 2.3 Particle-based hydraulic erosion
  - 2.4 Grid-based shallow-water erosion
  - 2.5 Stream power and uplift models
- 3 Cost and control
- 4 See also
- 5 References

## Erosion in nature

### Running water

The U.S. National Park Service describes stream erosion as possibly the most important of the agents that shape landforms.[1] Streams wear down the land, carry the loosened sediment downstream and lay it down again, and the deposits build new landforms.[1] When a flood spills over the banks of a channel, it drops sediment on the flat ground beside it, which builds a floodplain and ridges of sediment called natural levees along the channel.[1] Whether a channel winds in meanders or splits into a braided network depends on the sediment that the stream carries.[1]

Before water gathers into streams, it already erodes the slopes. The USDA Natural Resources Conservation Service calls the fairly even removal of soil from a surface sheet erosion, and it describes rill and gully erosion as the cutting of visible channels into the soil by concentrated runoff.[2] Rills, headcuts and gullies that cut downward are among the visible signs of past erosion that it lists.[2]

Where a stream leaves a canyon and flows out onto a valley floor, it is no longer held in a channel and can shift from side to side. It spreads its sediment over a wide area as an alluvial fan.[3] Seen from above, each fan opens outward from its apex at the mouth of the canyon, and the fans of neighboring canyons can merge into a continuous apron along a mountain front, called a bajada or piedmont.[3] In the Mojave Desert, the U.S. Geological Survey (USGS) notes that water flows across fans in enough volume to move material only during major storms.[3]

### Weathering, talus and mass wasting

Rock breaks apart before it moves. In frost wedging, water seeps into a crack, expands as it freezes and widens the crack, and the process works best where freezing and thawing alternate often.[4] The fragments that frost wedging pries from steep rock faces fall and gather below as a talus slope, a fan-shaped apron of broken rock.[4]

The USGS uses "landslide" as a broad term for the downward and outward movement of rock, soil or fill on a slope, by falling, toppling, sliding, spreading or flowing.[5] Falls are sudden drops of material that breaks away along fractures or bedding planes and then falls freely, bounces or rolls.[5] A debris flow is a slurry of soil, rock, plant matter, air and water that runs down a slope, while creep is a steady downslope movement of soil or rock too slow to see.[5]

In the textbook *Physical Geology*, Steven Earle writes that the stability of a slope comes down to two things: its angle and the strength of the material on it.[4] A slope fails when the shear force that pulls material downhill becomes greater than the shear strength that holds it in place.[4] Water changes the balance: dry sand stands at a slope of about 30 degrees, moist sand at about 80 degrees, and saturated sand at only a few degrees, and a rise in water content is the most common trigger of slope failure.[4]

### Uplift and the stream power law

Geomorphologists often describe the cutting of bedrock by rivers with the stream power law, which Kelin Whipple and Gregory Tucker reviewed in 1999.[6] The law says that the erosion rate grows with the water that a channel carries and with its steepness. It is written `E = K * A^m * S^n`, where `E` is the rate at which the bed is lowered, `A` is the upstream drainage area (a stand-in for discharge), `S` is the slope of the channel bed, `m` and `n` are positive exponents, and `K` is a coefficient that depends on the rock, the climate and the process.[6] For typical exponents, the ratio `m/n` lies close to 0.5, roughly between 0.35 and 0.6.[6]

In a landscape at steady state, erosion everywhere equals the rate at which rock is uplifted.[6] Whipple and Tucker showed that the slope exponent `n` largely controls how steep channels become and how sensitive the relief of a mountain range is to changes in uplift, rock type and climate.[6] Their analysis treats bedrock channels as detachment-limited systems, in which `E` is the rate at which the river wears away the bedrock itself.[6]

### Drainage patterns

Streams and the ridges between them form patterns that reflect the rock below. The boundary between two drainage basins, the high ground that separates them, is called a divide.[4] A dendritic pattern branches like a tree and forms where the rock has no particular structure and erodes evenly in all directions, as in granite, gneiss, volcanic rock or sedimentary rock that has not been folded.[4]

A trellis pattern, with parallel streams joined at right angles, forms where sedimentary layers have been folded or tilted and erode at different rates.[4] A rectangular pattern forms on low ground where fractures, faults or bedding planes make a grid. Streams in a radial pattern flow outward from an isolated hill or mountain such as a volcano, and a deranged pattern, with many lakes and wetlands, is typical of flat ground covered by thick glacial sediment.[4]

## Erosion in terrain generation

### Early work

F. K. Musgrave, C. E. Kolb and R. S. Mace presented "The synthesis and rendering of eroded fractal terrains" at SIGGRAPH 1989.[7] The paper introduced a way to vary the fractal dimension of a [[noise-based|Background/Noise for terrain and placement]] height field from place to place, and it proposed a simple physical model of hydraulic and thermal erosion that forms networks of streams and valleys and talus slopes.[7] In the review of terrain modeling by Eric Galin and colleagues in 2019, the hydraulic model of Musgrave and his coauthors is described as complete: the erosive power of the water depends on its volume and on the sediment it already carries, and material is deposited once the water reaches its sediment capacity.[8]

Galin and colleagues sort hydraulic erosion methods into two families. Eulerian methods store water and sediment in the cells of a fixed grid, and Lagrangian methods move particles of water over the terrain.[8] Later grid methods added rock layers of different hardness, sediment that dissolves and settles, and full three-dimensional fluid simulation on voxel grids.[8]

### Thermal erosion

Thermal erosion in graphics was introduced by Musgrave and his coauthors as a stand-in for the erosion processes other than running water.[8] Material moves downhill under gravity wherever the slope is steeper than a talus angle, also called the angle of repose, and stops when the slope falls to that angle. As a formula, `dh/dt = -k * (s - tan(theta))` when `s > tan(theta)`, and zero otherwise, where `h` is height, `s` is the local slope, `theta` is the talus angle and `k` is a rate.[8] Galin and colleagues give the talus angle of landforms as between 30 and 45 degrees.[8] One interactive erosion system uses a talus angle of 30 degrees for dry sand.[9] Earle gives about the same slope for dry sand in nature.[4]

In practice, thermal erosion is run as an iterative scheme: wherever a slope is too steep, an amount of material in proportion to the excess is removed and spread to the neighboring cells.[8] This scheme is close to forward Euler time stepping, so it is accurate only for small steps, and the resulting slopes can look unnaturally alike. Galin and colleagues suggest hillslope diffusion, which smooths the height field, as an alternative.[8] A volumetric version of thermal erosion can form cliffs and overhangs, but Galin and colleagues note that it is limited to scenes of about one cubic kilometer (0.24 cu mi).[8] Cordonnier and colleagues also apply thermal erosion in their stream power model, limiting slopes to 30 degrees to avoid sharp, unrealistic peaks.[10]

### Particle-based hydraulic erosion

In particle-based, or Lagrangian, erosion, the simulation spreads particles over the terrain to stand for rainfall and follows how they move and wear bedrock down into sediment.[8] An early method used water particles to compute the erosive forces of flowing water, with velocity fields calculated from the motion of the water.[8] Later work used smoothed particle hydrodynamics (SPH), a fluid method in which particles erode the ground where they strike it, carry the loosened material and deposit it where they slow down.[8] Galin and colleagues note that almost all Lagrangian methods run at small scales of time and space.[8]

### Grid-based shallow-water erosion

Xing Mei, Philippe Decaudin and Bao-Gang Hu described a hydraulic erosion method in 2007 that runs entirely on the graphics processing unit (GPU).[11] Each grid cell stores the terrain height, the water height, the suspended sediment, the outflow of water to its four neighbors and the water velocity.[11] Each iteration adds water from rain or sources, moves water through virtual pipes between neighboring cells according to the difference in water surface height, erodes or deposits sediment according to the velocity, carries the sediment along with the flow, and evaporates some water.[11]

The sediment capacity of a cell is a constant times the sine of the local tilt times the speed of the water.[11] When a cell carries less sediment than its capacity, it dissolves terrain at a rate set by one constant, and when it carries more, it deposits at a rate set by another.[11] Because the capacity is very small on nearly flat ground, the tilt is held at or above a minimum chosen by the user.[11] The authors ran the method on an NVIDIA GeForce 8800 GTX and reported interactive rates on a 2,048 by 2,048 grid.[11]

*Timing of the method of Mei, Decaudin and Hu on a GeForce 8800 GTX, for one simulation step and one frame of rendering.[11]*

| Grid size | Time step | Simulation (ms) | Rendering (ms) | Cycles per second |
|---|---|---|---|---|
| 256 by 256 | 0.002 | 1.29 | 1.28 | 403 |
| 512 by 512 | 0.001 | 2.38 | 2.97 | 186 |
| 1,024 by 1,024 | 0.0005 | 6.65 | 10.31 | 59 |
| 2,048 by 2,048 | 0.00025 | 22.88 | 40.00 | 16 |

Ondřej Šťava, Bedřich Beneš, Matthew Brisbin and Jaroslav Křivánek extended this model in 2008 with several rock layers that each erode differently, slow erosion by dissolution in pools and riverbeds, and slippage of material steeper than the talus angle.[9] Users could add rain, springs and obstacles while the simulation ran, and the terrain was split into tiles so that erosion could be applied to a single selected river.[9] The authors set the sediment capacity constant between 0.0001 for rock and 0.1 for sand, and they found that 16-bit precision may cause serious problems in the water flow computation, so they used 32-bit floating point.[9] They reported about 20 frames per second for a four-layer terrain of 2,048 by 1,024 cells, and noted that rendering usually took longer than the erosion itself.[9]

### Stream power and uplift models

Guillaume Cordonnier, Jean Braun and colleagues applied the stream power law to terrain generation in 2016.[10] A user paints a map of tectonic uplift, and the method builds a stream graph over scattered points in which each point drains to its lowest neighbor.[10] The drainage area of a point is its own area plus the areas of all points that drain into it, the same idea as [[flow accumulation|Background/Flow accumulation]].[10] Lakes, the points away from the edge of the map that drain nowhere, are joined to their neighbors through the lowest passes between them, a step related to [[depression filling|Background/Depression filling]].[10]

Each step raises the land by the uplift and lowers it by `k * A^m * s^n`, with `n = 1` and `m = 0.5`.[10] As the land changes, points can switch the neighbor they drain to, so the connections of the river network change from step to step. The authors track these changes in the stream graph to tell when the simulation has settled.[10] Mountains form after about 50 iterations, and the result typically converges in 100 to 300.[10] On an Intel Core i7 at 3 GHz, one step took 0.031 seconds for 10,000 points and 1.273 seconds for 160,000 points.[10] The graph is then turned into a detailed height field by blending shapes of ridges, valleys and riverbeds whose parameters come from the graph.[10] Galin and colleagues report that this approach gives dendritic river networks over domains about 100 kilometers (62 mi) wide at a precision of about 100 meters (330 ft), but that control of small features remains hard.[8]

## Cost and control

The methods differ most in cost and scale. Galin and colleagues note that many erosion simulations need hundreds of iterations and scale poorly as the terrain becomes finer: on a grid of 2^15 by 2^15 cells, covering 16 by 16 kilometers (10 by 10 mi) at about 50 centimeters (20 in) per cell, combined thermal and hydraulic erosion typically takes several hours.[8] In the grid method of Mei, Decaudin and Hu, the time step was halved each time the side of the grid doubled, and from 512 by 512 cells upward, rendering took more time than the simulation.[11]

Erosion is also hard to steer. According to Galin and colleagues, erosion simulations are notoriously difficult to control, because users can only set the starting conditions and wait for the result.[8] They also warn that the size of the features depends on the grid that represents the terrain, and that running a simulation at a small scale and then scaling up the result is flawed in principle.[8] The hydraulic methods have several constants to tune. The grid method of Mei, Decaudin and Hu has capacity, dissolving, deposition and evaporation constants and a minimum tilt.[11] The stream power model of Cordonnier and colleagues uses an uplift map, an erosion coefficient and two exponents, and the authors chose the coefficient so that mountains peak at about 2,000 meters (6,600 ft).[10]

## See also

- [[Seeded variety that stays good|Background/Seeded variety that stays good]]
- [[River channel patterns|Background/River channel patterns]]
- [[Waterfalls in nature|Background/Waterfalls in nature]]
- [[Caves in nature|Background/Caves in nature]]
- [[Seeded randomness|Background/Seeded randomness]]
- [[Erosion-like noise|Background/Erosion-like noise]]
- [[Rock landforms in nature|Background/Rock landforms in nature]]
- [[Procedural rivers and lakes|Background/Procedural rivers and lakes]]
- [[Sand dunes and ripples|Background/Sand dunes and ripples]]
- [[Landscape evolution solvers|Background/Landscape evolution solvers]]

## References

1. ["River Systems and Fluvial Landforms"](https://www.nps.gov/subjects/geology/fluvial-landforms.htm). *Geology*. U.S. National Park Service. February 16, 2022. Retrieved December 25, 2026.
2. ["Rangeland Soil Quality: Water Erosion"](https://www.nrcs.usda.gov/sites/default/files/2024-05/NRCS_Rangeland%20Soil_Water%20Erosion_Factsheet_04092024.pdf). *USDA Natural Resources Conservation Service*. April 2024. Retrieved December 25, 2026.
3. ["Alluvial Fans and Bajadas at the Mojave Mountain Front"](https://pubs.usgs.gov/of/2004/1007/fans.html). *U.S. Geological Survey*. Retrieved December 25, 2026.
4. Earle, Steven (2019). [*Physical Geology*, 2nd edition](https://opentextbc.ca/physicalgeology2ed/). BCcampus. ISBN 978-1-77420-027-8.
5. Highland, Lynn, compiler (2004). ["Landslide Types and Processes"](https://pubs.usgs.gov/fs/2004/3072/fs-2004-3072.html). *U.S. Geological Survey Fact Sheet 2004-3072*. Retrieved December 25, 2026.
6. Whipple, Kelin X.; Tucker, Gregory E. (1999). ["Dynamics of the stream-power river incision model: Implications for height limits of mountain ranges, landscape response timescales, and research needs"](https://doi.org/10.1029/1999JB900120). *Journal of Geophysical Research*. 104 (B8): 17,661–17,674. doi:10.1029/1999JB900120.
7. Musgrave, F. K.; Kolb, C. E.; Mace, R. S. (1989). ["The synthesis and rendering of eroded fractal terrains"](https://history.siggraph.org/?p=119354). *ACM SIGGRAPH Computer Graphics*. 23 (3): 41–50.
8. Galin, E.; Guérin, E.; Peytavie, A.; et al. (2019). ["A Review of Digital Terrain Modeling"](https://doi.org/10.1111/cgf.13657). *Computer Graphics Forum*. 38 (2): 553–577. doi:10.1111/cgf.13657.
9. Šťava, O.; Beneš, B.; Brisbin, M.; et al. (2008). ["Interactive Terrain Modeling Using Hydraulic Erosion"](https://doi.org/10.2312/SCA/SCA08/201-210). *Eurographics/SIGGRAPH Symposium on Computer Animation*. pp. 201–210. doi:10.2312/SCA/SCA08/201-210.
10. Cordonnier, G.; Braun, J.; Cani, M.-P.; et al. (2016). ["Large Scale Terrain Generation from Tectonic Uplift and Fluvial Erosion"](https://doi.org/10.1111/cgf.12820). *Computer Graphics Forum*. 35 (2). doi:10.1111/cgf.12820.
11. Mei, X.; Decaudin, P.; Hu, B.-G. (2007). ["Fast Hydraulic Erosion Simulation and Visualization on GPU"](https://doi.org/10.1109/PG.2007.15). *15th Pacific Conference on Computer Graphics and Applications (PG '07)*. IEEE. pp. 47–56. doi:10.1109/PG.2007.15.

*Categories: Geomorphology | Procedural generation | Terrain algorithms*
