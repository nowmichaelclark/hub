# Sand dunes and ripples

---

**Sand dunes and ripples** are wave-like forms that the wind builds from loose sand. Ripples are about as long as a hand is wide, and dunes measure from tens to hundreds of meters. Between the two sizes there is a gap that only a special mixture of grains can fill.

The number of wind directions decides the shape of a dune, and the angle at which sand slides decides its steep side. Both can be imitated on a grid with a few rules, and computer graphics has used such methods for deserts since at least 2004.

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
- 5 See also
- 6 References

## Ripples

Wind lifts a grain, and when the grain comes down it knocks others loose, which hop about 10 centimeters (4 in). They collect at small bumps, and an even pattern appears whose spacing matches the length of the hops.[1]

Larger ripples, called megaripples, are from 30 centimeters (1 ft) to several meters long. They need a mixture of fine and coarse grains. The fine ones bounce and kick the coarse ones forward a little at a time.[2] A steady wind carries the fine sand away and leaves the coarse grains on top. A storm that is strong enough to lift the coarse grains destroys the pattern quickly, which is one reason why sizes between ripples and dunes are seldom seen.[1]

## Kinds of dune

The U.S. Geological Survey lists five basic shapes.[3]

- **Crescentic:** wider than long, with a steep inner side. The wind blows from one direction. Some move more than 100 meters (330 ft) a year.
- **Linear:** long, nearly straight ridges, some more than 160 kilometers (100 mi) long. The wind comes from two directions.
- **Star:** a pyramid with three or more arms. The wind comes from many directions, and the dune grows upward and not sideways. Some in China are about 500 meters (1,600 ft) high.
- **Dome:** round, usually without a steep side. This kind is rare.
- **Parabolic:** shaped like a U, with arms that are held in place by plants.

A high dune moves more slowly than a low one, since the speed falls in proportion to the height.[4]

## The steep side

### Two angles

Sand that is blown over the crest piles up at the top of the sheltered side until the slope is too steep. Then a tongue of sand slides down and comes to rest at a lower angle. In one laboratory study the slope failed at 34 degrees on average and came to rest at 32.[5] The difference of about two degrees is why sand moves in separate slides and not in a steady stream.

### Sound

Some large dunes boom when sand slides down the steep side, by itself or under people. A team at the California Institute of Technology measured one main tone between 70 and 105 hertz. They concluded that the dune acts as a guide for the sound. The depth of its loose, dry top layer sets the pitch, and the size of the grains does not.[6]

## Simulating dunes

### Slabs of sand

In 1995 B. T. Werner published a model that uses a grid with a pile of thin slabs in each cell. The rules are short:[7]

1. Choose a slab at random from the surface.
2. Move it a fixed number of cells downwind, for example five.
3. Let it come to rest there with a certain probability, for example 0.6 on a cell with sand and 0.4 on bare ground. If it does not rest, move it on by the same distance.
4. Treat the zone behind a dune as sheltered from the wind. This shadow falls at 15 degrees.
5. Where a slope is steeper than 30 degrees, let slabs slide down until it is not.

With one wind direction, crescents appear when there is little sand and long cross ridges when there is much. Two winds give linear dunes, and a wind that turns gives stars.[7]

### Deserts for computer graphics

Axel Paris and colleagues extended this approach in 2019. The terrain bends and shelters the wind, sand hops and creeps, and avalanches bring slopes back to 30 degrees, or up to 45 degrees where plants hold the sand. Sand that bounces over bare rock wears it down and carves long ridges called yardangs.[8]

One cell of their grid is 1 to 10 meters wide, so ripples are too small for it. They are added afterward as detail. A scene of 500 by 500 meters took 36 seconds, and a mountain area of 4 by 4 kilometers took five minutes, with a graphics card from 2014.[8]

### Obstacles

A paper by Bedřich Beneš and Toney Roa from 2004 adds objects to a grid of wind ripples. Sand cannot enter an object, so it piles up on the side that faces the wind. Behind the object the wind is zero, and it grows evenly with distance. The model gives tongues of sand behind a cactus and drifts across a road.[9]

## See also

- [[Terrain erosion|Background/Terrain erosion]]
- [[Noise for terrain and placement|Background/Noise for terrain and placement]]
- [[Terrain texturing by slope and height|Background/Terrain texturing by slope and height]]
- [[Quicksand|Background/Quicksand]]
- [[Dry lakes and salt flats|Background/Dry lakes and salt flats]]

## References

1. Berkowitz, Rachel (May 30, 2018). ["How to build megaripples of sand"](https://physicstoday.aip.org/news/how-to-build-megaripples-of-sand). *Physics Today*. Retrieved December 26, 2026.
2. Tholen, K.; Pähtz, T.; Yizhaq, H., et al. (2022). ["Megaripple mechanics: bimodal transport ingrained in bimodal sands"](https://doi.org/10.1038/s41467-021-26985-3). *Nature Communications*. 13: 162. doi:10.1038/s41467-021-26985-3.
3. ["Types of Dunes"](https://pubs.usgs.gov/gip/deserts/dunes). *U.S. Geological Survey*. October 29, 1997. Retrieved December 26, 2026.
4. Charru, François; Andreotti, Bruno; Claudin, Philippe (2013). ["Sand Ripples and Dunes"](https://sseh.uchicago.edu/doc/Charru_et_al_2013.pdf). *Annual Review of Fluid Mechanics*. 45: 469–493.
5. Pelletier, J. D.; Sherman, D. J.; Ellis, J. T., et al. (2015). ["Dynamics of sediment storage and release on aeolian dune slip faces: A field study in Jericoacoara, Brazil"](https://openaccess.city.ac.uk/id/eprint/12538/). *Journal of Geophysical Research: Earth Surface*. 120 (9): 1911–1934. doi:10.1002/2015JF003636.
6. Vriend, Nathalie M.; Hunt, Melany L.; Clayton, Robert W., et al. (2007). ["Solving the mystery of booming sand dunes"](https://authors.library.caltech.edu/28368). *Geophysical Research Letters*. 34: L16306. doi:10.1029/2007GL030276.
7. Werner, B. T. (1995). ["Eolian dunes: Computer simulations and attractor interpretation"](https://planetarygeoscience.uchicago.edu/doc/Werner_1995.pdf). *Geology*. 23 (12): 1107–1110.
8. Paris, A.; Peytavie, A.; Guérin, E., et al. (2019). ["Desertscape Simulation"](https://core.ac.uk/download/227315594.pdf). *Computer Graphics Forum*.
9. Beneš, Bedřich, and Toney Roa (2004). ["Simulating Desert Scenery"](https://www.cs.purdue.edu/cgvlab/www/resources/papers/Benes-2004-Simulating_desert_scenery.pdf). *WSCG 2004*. Retrieved December 26, 2026.
