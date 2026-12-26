# Procedural waterfalls

---

In procedural generation, **procedural waterfalls** are waterfalls whose place, shape and moving water a program derives from the terrain and the flow of a river. Its parts are the river above the lip, the edge of the rock, the falling sheet, the pool at the foot and the river that leaves it.

Research on the subject treats a waterfall as a network of running water, free falls and pools with a constant flow through it, and bends the ground to fit. The laws of motion give the distance that a thrown sheet of water travels. Formulas from dam engineering estimate how deep it digs its pool and after what height it breaks into drops.

**Contents**

- 1 Finding and classifying falls
- 2 A network with constant flow
- 3 The path of the falling water
- 4 Breaking up into drops
- 5 The plunge pool
- 6 Fitting the ground to the water
- 7 Drawing the water
- 8 See also
- 9 References

## Finding and classifying falls

A fall appears where a river drops steeply. Arnaud Emilien, Pierre Poulin, Marie-Paule Cani and Ulysse Vimont published an interactive system in 2015 that selects the kind of water from two numbers, the slope and the flow.[1] A diagram with these two axes is divided into ten kinds: stream, river, rapid, cascade, horsetail, block, ribbon, plunge, ledge and cataract. Each kind has its own amounts of foam, rocks, disturbance and particles.[1] The classes build on guides to real waterfalls.[1] The natural forms are described in [[Waterfalls in nature|Background/Waterfalls in nature]].

Falls can also come from a river network. In the river model of Adrien Peytavie and others, steep rivers become a sequence of falls and basins, and a cascade piece brings its own plunge pool with it.[2]

## A network with constant flow

Emilien and others describe a scene with three kinds of element. Contact segments run on the ground, free-fall segments pass through the air, and pools are level.[1] They form a graph, and the water in it obeys two rules. Every segment must lead downhill, so a point that lies too high is lowered together with the points below it. At each node, the water that arrives must equal the water that leaves.[1] Where a stream divides, more of the water follows the branch that continues in the direction of the flow.[1]

The size of the segment follows from the flow. In their model each segment is a channel with a triangular cross-section, the speed grows in a straight line with the slope, and the depth is taken from the flow, which leaves the width as the last unknown.[1] The path of a segment is refined by moving midpoints, and the smallest piece is proportional to the flow, so small streams wind more than rivers.[1]

## The path of the falling water

Emilien and others define each free fall by a parabola between its start point and its end point.[1] The size of the curve follows from the laws of motion. When air resistance is left out, a falling body keeps its horizontal speed and accelerates downward at `g`, 9.8 meters per second squared.[3] For water that leaves the lip level, the time of the fall is then `sqrt(2 * H / g)`, where `H` is the height, and the horizontal distance is the speed at the lip multiplied by that time. Water that leaves a lip at 2 meters per second and falls 20 meters lands about 4 meters from the wall.[3]

## Breaking up into drops

A sheet of falling water does not stay whole. Gravity makes it thinner as it falls, it takes in air, and beyond a certain distance it has broken up completely. In studies of dams that overflow, this distance is called the break-up length.[4] Luis Castillo and José Carrillo cite a formula by Horeni, `L = 6 * q^0.32`, where `q` is the flow in square meters per second (cubic meters per second for each meter of width) and `L` is the length in meters.[4][5] They state that it seems correct for flows below 0.25 square meters per second, which are laboratory values.[4] A thin stream of 0.01 square meters per second would break up after about 1.4 meters, and one near 0.25 after about 3.9 meters.[4]

The U.S. Bureau of Reclamation gives a relation by Ervine and others for a round jet. It uses the thickness of the jet, its Froude number (a ratio of speed to gravity) and the strength of its turbulence.[6]

## The plunge pool

A jet that strikes loose ground digs a hole. The Bureau of Reclamation quotes a formula that Veronese published in 1937:[6]

```text
D = 1.90 * H^0.225 * q^0.54
```

`D` is the depth of the hole below the water surface downstream in meters, `H` is the height from the upper to the lower water surface in meters, and `q` is the flow for each meter of width in square meters per second.[6] A fall of 20 meters with 1 square meter per second gives a pool about 3.7 meters deep. The height matters much less than the flow: ten times the height makes the pool about 1.7 times as deep, and ten times the flow about 3.5 times.[6]

The Bureau describes the limits. Formulas of this kind come from model tests with sand and small gravel, and serve as a cautious first estimate of the erosion of rock, though the estimate may fall short where the rock breaks into slabs or small blocks. Veronese's has no term for the strength of the rock.[6]

## Fitting the ground to the water

Emilien and others change the ground to fit the water. The outline of the water mesh sets the wanted height differences along its border, and a diffusion process spreads them outward, so that the terrain bends smoothly toward the water.[1] The bed is set from the distance to the bank.[1] At the top of a free fall the ground is pushed forward over the edge, and at the receiving pool it is pushed back. This sideways displacement is added to the height field and gives an overhang.[1]

The authors name the limits of this approach: the terrain changes only near the water, caves and underground falls are not supported, and a change in flow needs the terrain to be fitted again.[1] In their example with 36 control elements, fitting the terrain on a grid of 2,048 by 2,048 points took 758 milliseconds, more than any other step.[1]

## Drawing the water

Meshes for running water are made by drawing the width of the channel along the path, and free-fall meshes continue them from the border of the segment above.[1] Textures of waves and foam move in the direction of the flow, and particles mark the place where a fall lands.[1]

## See also

- [[Procedural rivers and lakes|Background/Procedural rivers and lakes]]
- [[River channel patterns|Background/River channel patterns]]
- [[Real-time water rendering|Background/Real-time water rendering]]
- [[Particles on a budget|Background/Particles on a budget]]

## References

1. Emilien, A.; Poulin, P.; Cani, M.-P.; et al. (2015). ["Interactive Procedural Modelling of Coherent Waterfall Scenes"](https://core.ac.uk/download/49486211.pdf). *Computer Graphics Forum*. 34 (6): 22–35. doi:10.1111/cgf.12515.
2. Peytavie, A.; Dupont, T.; Guérin, E.; et al. (2019). ["Procedural Riverscapes"](https://www.cs.purdue.edu/homes/bbenes/papers/Peytavie19CGF.pdf). *Computer Graphics Forum*. 38 (7). doi:10.1111/cgf.13814.
3. Hinrichs, Roger (July 13, 2022). ["3.4 Projectile Motion"](https://openstax.org/books/college-physics-2e/pages/3-4-projectile-motion). *College Physics 2e*. OpenStax. Retrieved December 26, 2026.
4. Castillo, Luis G.; Carrillo, José M. (2015). ["Experimental and numerical analysis of velocities in plunge pools of free falling spillways"](https://www.upct.es/hidrom/publicaciones/congresos/CI13.pdf). *36th IAHR World Congress*. The Hague.
5. Castillo, Luis G.; Puertas, Jerónimo; Dolz, José (2007). ["Discussion: Scour of rock due to the impact of plunging high velocity jets"](https://www.upct.es/~minaeees/journal_iahr_n6.pdf). *Journal of Hydraulic Research*. 45 (6): 853–858. Retrieved December 26, 2026.
6. ["D-1 Erosion of Rock and Soil"](https://www.usbr.gov/damsafety/risk/BestPractices/Chapters/D1-ErosionOfRockAndSoil.pdf). *Best Practices in Dam and Levee Safety Risk Analysis*. U.S. Bureau of Reclamation and U.S. Army Corps of Engineers. July 2019. Retrieved December 26, 2026.
