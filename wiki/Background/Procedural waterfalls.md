# Procedural waterfalls

---

In procedural generation, **procedural waterfalls** are waterfalls whose place, shape and moving water a program derives from the terrain and the flow of a river. A convincing fall needs several parts to agree: the river above the lip, the edge of the rock, the falling sheet, the pool at the foot and the river that leaves it. If each part takes its position from different data, water ends in the air, pools do not fit their falls, and rock shows through the sheet.

Research on the subject treats a waterfall as a network of running water, free falls and pools with a constant flow through it, and bends the ground to fit. Formulas from dam engineering give plausible sizes: how far a thrown sheet of water travels, how deep it digs its pool, and after what height it breaks into drops.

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

A fall appears where a river drops steeply. Arnaud Emilien, Pierre Poulin, Marie-Paule Cani and Ulysse Vimont published an interactive system in 2015 that selects the kind of water from two numbers, the slope and the flow.[1] A diagram with these two axes is divided into ten kinds: stream, river, rapid, cascade, horsetail, block, ribbon, plunge, ledge and cataract. Each kind has its own amounts of foam, rocks, disturbance and particles.[1] The names follow the common classes of real falls, which are described in [[Waterfalls in nature|Background/Waterfalls in nature]].

A river network that comes from a terrain has falls of its own. In the river model of Adrien Peytavie and others, steep rivers become a sequence of falls and basins, and a cascade piece brings its own plunge pool with it.[2]

## A network with constant flow

Emilien and others describe a scene with three kinds of element. Contact segments run on the ground, free-fall segments pass through the air, and pools are level.[1] They form a graph, and the water in it obeys two rules. Every segment must lead downhill, so a point that lies too high is lowered together with the points below it. At each node, the water that arrives must equal the water that leaves.[1] Where a stream divides, more of the water follows the branch that continues in the direction of the flow.[1]

The size of the segment follows from the flow. In their model each segment is a channel with a triangular cross-section, the speed grows in a straight line with the slope, and the depth is taken from the flow, which leaves the width as the last unknown.[1] A steeper segment thus becomes faster and narrower without a separate rule. The path of a segment is refined by moving midpoints, and the smallest piece is proportional to the flow, so small streams wind more than rivers.[1]

## The path of the falling water

Water that leaves an edge keeps its forward speed and accelerates downward, which gives a parabola. Emilien and others define each free fall by such a curve between its start point and its end point.[1] The horizontal distance that the water travels is its speed at the lip multiplied by the time of the fall. Without air resistance, that time is `sqrt(2 * H / g)`, where `H` is the height and `g` is 9.8 meters per second squared. Water that leaves a lip at 2 meters per second and falls 20 meters lands about 4 meters from the wall.

The same reasoning shows where water leaves the rock at all. On a slope that falls away more gently than the parabola, the water stays on the ground and slides. Where the ground drops faster, the water flies until it meets a ledge or the pool. A simulation of small steps along the bed can make this choice by itself, with no separate rule for slides and free falls.

## Breaking up into drops

A sheet of falling water does not stay whole. It thins as it speeds up, takes in air, and at some height is a cloud of drops. Engineers who design dams that may overflow call this height the break-up length. Luis Castillo and José Carrillo cite a formula by Horeni, `L = 6 * q^0.32`, where `q` is the flow in square meters per second (cubic meters per second for each meter of width) and `L` is in meters.[3] They state that it applies to flows below 0.25 square meters per second.[3] A thin stream of 0.01 square meters per second would break up after about 1.4 meters, and one of 0.25 after about 3.8 meters.

For a generated fall the formula answers when the sheet should turn from clear water to white spray. The U.S. Bureau of Reclamation gives a relation by Ervine and others for the same height that also uses the thickness of the jet, its Froude number and the strength of its turbulence.[4]

## The plunge pool

A jet that strikes loose ground digs a hole. The Bureau of Reclamation quotes a formula that Veronese published in 1937:[4]

```text
D = 1.90 * H^0.225 * q^0.54
```

`D` is the depth of the hole below the water surface downstream in meters, `H` is the height from the upper to the lower water surface in meters, and `q` is the flow for each meter of width in square meters per second.[4] A fall of 20 meters with 1 square meter per second gives a pool about 3.7 meters deep. The height matters much less than the flow: ten times the height deepens the pool by about 1.7 times, and ten times the flow by about 3.5 times.

The Bureau describes the limits. The formula comes from model tests with sand and small gravel, has no term for the strength of the rock, and is meant as a cautious first estimate.[4] A generator can therefore use it for proportion rather than as a fact about a given place.

## Fitting the ground to the water

A sheet and a pool that are added to an unchanged terrain rarely fit it. Emilien and others change the ground instead. The outline of the water mesh sets the wanted height differences along its border, and a diffusion process spreads them outward, so that the terrain bends smoothly toward the water.[1] The bed is set from the distance to the bank.[1] At the top of a free fall the ground is pushed forward over the edge, and at the receiving pool it is pushed back, which gives an overhang even in a height field.[1]

The authors name the limits of this approach: the terrain changes only near the water, caves and underground falls are not supported, and a change in flow needs the terrain to be fitted again.[1] In their example with 36 control elements, fitting the terrain took 758 milliseconds, more than any other step.[1]

## Drawing the water

Meshes for running water are strips along the path, and free-fall meshes continue them from the border of the segment above.[1] Because the falling mesh starts from the border of the water that feeds it, the joint at the lip has no gap. Textures of waves and foam move in the direction of the flow, and particles mark the place where a fall lands.[1]

The [[flow maps|Background/Real-time water rendering]] that move the texture of a river work on a fall as well, with one difference. The water speeds up as it falls, so a pattern that moves at a constant rate looks wrong. If the pattern is placed by the time that the water has traveled instead of the distance, it stretches as the water gets faster.

Mist, splashes and the sheet itself are transparent layers, and a player who stands close can see many of them at once. Their cost is described in [[Depth testing and overdraw|Background/Depth testing and overdraw]] and in [[Particles on a budget|Background/Particles on a budget]].

## See also

- [[Procedural rivers and lakes|Background/Procedural rivers and lakes]]
- [[River channel patterns|Background/River channel patterns]]
- [[Cracks and seams in generated meshes|Background/Cracks and seams in generated meshes]]

## References

1. Emilien, A.; Poulin, P.; Cani, M.-P.; et al. (2015). ["Interactive Procedural Modelling of Coherent Waterfall Scenes"](https://core.ac.uk/download/49486211.pdf). *Computer Graphics Forum*. 34 (6): 22–35. doi:10.1111/cgf.12515.
2. Peytavie, A.; Dupont, T.; Guérin, E.; et al. (2019). ["Procedural Riverscapes"](https://www.cs.purdue.edu/homes/bbenes/papers/Peytavie19CGF.pdf). *Computer Graphics Forum*. 38 (7). doi:10.1111/cgf.13814.
3. Castillo, Luis G.; Carrillo, José M. (2015). ["Experimental and numerical analysis of velocities in plunge pools of free falling spillways"](https://www.upct.es/hidrom/publicaciones/congresos/CI13.pdf). *36th IAHR World Congress*. The Hague.
4. ["D-1 Erosion of Rock and Soil"](https://www.usbr.gov/damsafety/risk/BestPractices/Chapters/D1-ErosionOfRockAndSoil.pdf). *Best Practices in Dam and Levee Safety Risk Analysis*. U.S. Bureau of Reclamation. July 2019. Retrieved December 26, 2026.

*Categories: Procedural generation | Terrain algorithms | Water*
