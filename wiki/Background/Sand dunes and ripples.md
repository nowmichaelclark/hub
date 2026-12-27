# Sand dunes and ripples

---

**Sand dunes and ripples** are wave-like forms that the wind builds from loose sand. Ripples are about as long as a hand is wide, and dunes measure from about ten meters to a kilometer. Sizes between the two are seldom seen, except where fine and coarse grains are mixed.

The shape of a dune depends mostly on the directions of the wind, and its steep side on the angle at which sand slides. Both can be imitated on a grid with a few rules. Computer graphics has had methods for dunes since at least 2000.

**Contents**

- 1 Ripples
- 2 Kinds of dune
- 3 The steep side
  - 3.1 Two angles
  - 3.2 Sound
- 4 Simulating dunes
  - 4.1 Slabs of sand
  - 4.2 Deserts for computer graphics
  - 4.3 Obstacles
  - 4.4 On a graphics card
- 5 See also
- 6 References

## Ripples

Wind lifts a grain, and when the grain comes down it knocks others loose, which hop about 10 centimeters (4 in). They collect at small bumps, and an even pattern appears whose spacing matches the length of the hops.[1]

Larger ripples, called megaripples, are from 30 centimeters (1 ft) to several meters long. They form where fine grains bounce and kick coarse ones forward a little at a time. The sand does not have to consist of two sizes from the start: K. Tholen and colleagues found in 2022 that the two sizes separate while the megaripples form.[2] A steady wind carries the fine sand away and leaves the coarse grains on top. A storm that is strong enough to make the coarse grains jump soon destroys the pattern. Other waves of sand that are longer than the hops but shorter than about 10 meters (33 ft) wear away fast, so sizes between ripples and dunes are seldom seen.[1]

## Kinds of dune

The U.S. Geological Survey lists five basic shapes.[3]

- **Crescentic:** wider than long, with a steep inner side. The wind blows from one direction. One group in China moved more than 100 meters (330 ft) a year between 1954 and 1959.
- **Linear:** long, nearly straight ridges, some more than 160 kilometers (100 mi) long. Many form where the wind comes from two directions.
- **Star:** a pyramid with three or more arms. The wind comes from many directions, and the dune grows upward and not sideways. Some in China are up to 500 meters (1,600 ft) high.
- **Dome:** round, usually without a steep side. This kind is rare.
- **Parabolic:** shaped like a U, with arms that are held in place by plants.

Desert dunes range in size from about 10 meters (33 ft) to 1 kilometer (0.6 mi). A high dune moves more slowly than a low one, because the speed is inversely proportional to the height.[4]

## The steep side

### Two angles

Sand that is blown over the crest piles up at the top of the sheltered side until the slope is too steep. Then a tongue of sand slides down and comes to rest at a lower angle. In one laboratory study the slope failed at 34 degrees on average and came to rest at 32.[5] The sand therefore moves in separate slides: the slope fails where it is too steep, the wind builds it up again, and another slide can follow.[6]

### Sound

Some large dunes boom when sand slides down the steep side, by itself or under people. A team at the California Institute of Technology measured one main tone between 70 and 105 hertz. They concluded that the dune acts as a guide for the sound. The depth of its loose, dry top layer sets the pitch, and the size of the grains does not.[7]

## Simulating dunes

### Slabs of sand

In 1995 B. T. Werner published a model that uses a grid with a pile of thin slabs in each cell. The rules are short:[8]

1. Choose a slab at random from the surface.
2. Move it a fixed number of cells downwind, for example five.
3. Let it come to rest there with a certain probability, for example 0.6 on a cell with sand and 0.4 on bare ground. If it does not rest, move it on by the same distance.
4. Treat the zone behind a dune as sheltered from the wind, so that slabs come to rest there. The edge of this shadow slopes at 15 degrees.
5. Where a slope is steeper than 30 degrees, let slabs slide down until it is not.

With one wind direction, crescents appear first, and with enough sand they join into long cross ridges. A wind that switches between two directions gives linear dunes, and one that turns through all directions gives stars.[8]

### Deserts for computer graphics

Axel Paris and colleagues extended this approach in 2019. The terrain bends and shelters the wind, sand hops and creeps, and avalanches bring slopes back to 30 degrees, or up to 45 degrees where plants hold the sand. Sand that bounces over bare rock wears it down and carves streamlined ridges called yardangs.[9]

One cell of their grid is 1 to 10 meters wide, so ripples are too small for it. They are added afterward as detail. A scene of 500 by 500 meters took 36 seconds, and a mountain area of 4 by 4 kilometers took five minutes, in a program that did not run the simulation on the graphics card.[9]

### Obstacles

A paper by Bedřich Beneš and Toney Roa from 2004 adds objects to a method for dunes and wind ripples that K. Onoue and T. Nishita published in 2000. Sand cannot enter an object, so it piles up on the side that faces the wind. Right behind the object the wind is zero, and it grows evenly with distance. The examples show sand heaped against cactuses and tongues of sand on a highway.[10]

### On a graphics card

Werner's rules pick one slab at a time, which a graphics card cannot do. Alexander Nilles, Lars Günther and Stefan Müller changed them in 2024 so that all cells act at once. Where the older method moves a slab with a chance `p`, theirs always moves the share `p` of it, so the step has no random part.[11] Their rules for each step and cell are:[11]

- **Wind on hills:** the speed is `w * (1 + 0.005 * h)` for a height `h` in meters, and the direction is bent by the slope of a copy of the ground smoothed over 50 and 200 m.
- **Shelter:** the shadow is the largest angle to any point upwind, from no effect at 10 degrees to full at 15.
- **Slides:** each cell sends part of the sand above the angle of rest to the neighbors that lie too far below it. This is repeated 13 to 125 times in each step, more often on finer grids.

On a large card (RTX 4080), 1,000 steps took 0.46 seconds for 512 by 512 cells of 2 m and about 1 second for 1,024 by 1,024 cells of 1 m.[11] Because every step is an exact rule, the only randomness left is the first layer of sand. With little sand the dunes did not merge into one as in the offline method, a weakness that earlier real-time work shares.[11]

## See also

- [[Terrain erosion|Background/Terrain erosion]]
- [[Noise for terrain and placement|Background/Noise for terrain and placement]]
- [[Terrain texturing by slope and height|Background/Terrain texturing by slope and height]]
- [[Quicksand|Background/Quicksand]]
- [[Dry lakes and salt flats|Background/Dry lakes and salt flats]]
- [[Divergence-free noise|Background/Divergence-free noise]]
- [[Self-organized ground patterns|Background/Self-organized ground patterns]]

## References

1. Berkowitz, Rachel (May 30, 2018). ["How to build megaripples of sand"](https://physicstoday.aip.org/news/how-to-build-megaripples-of-sand). *Physics Today*. Retrieved December 26, 2026.
2. Tholen, K.; Pähtz, T.; Yizhaq, H., et al. (2022). ["Megaripple mechanics: bimodal transport ingrained in bimodal sands"](https://doi.org/10.1038/s41467-021-26985-3). *Nature Communications*. 13: 162. doi:10.1038/s41467-021-26985-3.
3. ["Types of Dunes"](https://pubs.usgs.gov/gip/deserts/dunes). *U.S. Geological Survey*. October 29, 1997. Retrieved December 26, 2026.
4. Charru, François; Andreotti, Bruno; Claudin, Philippe (2013). ["Sand Ripples and Dunes"](https://sseh.uchicago.edu/doc/Charru_et_al_2013.pdf). *Annual Review of Fluid Mechanics*. 45: 469–493.
5. Pelletier, J. D.; Sherman, D. J.; Ellis, J. T., et al. (2015). ["Dynamics of sediment storage and release on aeolian dune slip faces: A field study in Jericoacoara, Brazil"](https://openaccess.city.ac.uk/id/eprint/12538/). *Journal of Geophysical Research: Earth Surface*. 120 (9): 1911–1934. doi:10.1002/2015JF003636.
6. Cornwall, Carin; Jackson, Derek; Bourke, Mary C., et al. (2018). ["Morphometric analysis of slipface processes of an aeolian dune: Implications for grain-flow dynamics"](https://core.ac.uk/download/287022224.pdf). *Sedimentology*. 65 (6): 2034–2054. doi:10.1111/sed.12456.
7. Vriend, Nathalie M.; Hunt, Melany L.; Clayton, Robert W., et al. (2007). ["Solving the mystery of booming sand dunes"](https://authors.library.caltech.edu/28368). *Geophysical Research Letters*. 34: L16306. doi:10.1029/2007GL030276.
8. Werner, B. T. (1995). ["Eolian dunes: Computer simulations and attractor interpretation"](https://planetarygeoscience.uchicago.edu/doc/Werner_1995.pdf). *Geology*. 23 (12): 1107–1110.
9. Paris, Axel; Peytavie, Adrien; Guérin, Eric, et al. (2019). ["Desertscape Simulation"](https://core.ac.uk/download/227315594.pdf). *Computer Graphics Forum*. doi:10.1111/cgf.13815.
10. Beneš, Bedřich, and Toney Roa (2004). ["Simulating Desert Scenery"](https://www.cs.purdue.edu/cgvlab/www/resources/papers/Benes-2004-Simulating_desert_scenery.pdf). *WSCG 2004*. Retrieved December 26, 2026.
11. Nilles, Alexander Maximilian; Günther, Lars; Müller, Stefan (2024). ["Real-Time Desertscapes Simulation with CUDA"](https://doi.org/10.5220/0012315600003660). *Proceedings of VISIGRAPP 2024*. pp. 34–45. doi:10.5220/0012315600003660.
