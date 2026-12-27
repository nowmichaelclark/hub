# Self-organized ground patterns

---

**Self-organized ground patterns** are the stripes, rings, nets and spots that appear on open land without a plan. Bushes in dry regions stand in bands along a slope or leave round bare circles at even distances. Stones in cold regions gather in rings and lines around finer soil. In each case a small difference strengthens itself nearby and weakens its surroundings, as in [[reaction-diffusion patterns|Background/Reaction-diffusion patterns]].

For generated land these patterns are cheap signs of a climate. Which pattern appears depends on a few things that a world already knows, such as the slope, the water and the share of stones. The equations are short, and a picture of the pattern can be made once and laid over the ground.

**Contents**

- 1 Plants in dry land
  - 1.1 What is seen
  - 1.2 A model with two fields
  - 1.3 Reading the result
- 2 Fairy circles
- 3 Stones and frost
  - 3.1 Two feedbacks
  - 3.2 Circles, nets and stripes
  - 3.3 Ice wedges
- 4 Using them on terrain
- 5 See also
- 6 References

## Plants in dry land

### What is seen

Where rain is scarce, plants cannot cover the ground evenly. On flat land the order from wet to dry is a full cover, a cover with gaps, a maze, separate spots, and bare soil.[1] On a gentle slope of even 0.2 to 0.3 percent the plants stand in bands across the slope instead. In one early survey the bands were 10 to 76 m wide and repeated every 70 to 276 m.[1] Another found them 8 to 12 m wide with about twice as much bare ground between them.[1]

The bands need a slope so slight that rain runs off as a sheet and not in channels.[1] They lie roughly along the contour lines, and in shallow valleys they arc uphill.[1] Water from the bare strip soaks in at the upper edge of a band, where new plants sprout, and the lower edge dries out. The bands therefore creep uphill, by an estimate of 15 to 30 cm a year.[1]

### A model with two fields

Christopher Klausmeier's model of 1999 has water `W` and plants `B`. Rain `P` adds water. It evaporates, runs downhill with speed `V`, and plants take it up faster the more plants there are, since they loosen the soil. Plants grow from the water, die, and spread their seeds:[1]

```text
dW/dt = P - L W - R W B^2 + V dW/dx
dB/dt = J R W B^2 - M B + D lap(B)
```

Measuring time in units of `1/L`, length in units of `sqrt(D/L)`, and water and plants in fitting units leaves three numbers, `a` for rain, `m` for death and `v` for runoff:

```text
dw/dt = a - w - w n^2 + v dw/dx
dn/dt = w n^2 - m n + lap(n)
```

The same form as the Gray-Scott model appears if the water also spreads to all sides. On flat ground `v` is zero and a term `d lap(w)` with a large `d` takes the place of the runoff. An even cover of plants can exist only if `a >= 2 m`. It then has `n = (a + sqrt(a^2 - 4 m^2)) / (2 m)`, which follows from setting both rates to zero. Patterns survive below that rain, where an even cover would die.

Typical values for grass are 4 a year for the loss `L`, 1.8 a year for the death `M` and 1 to 15 square meters a year for the spreading `D`.[1] This gives `m = 0.45` and a unit of length of 0.5 to 2 m. The later model of Max Rietkerk treats water on the ground and in the soil as two fields, and the infiltration is[1]

`I = alpha * H * (B + q f) / (B + q)`

for a depth of water `H`. The factor `f` is the share that still soaks into bare ground.[1] Grazing acts as added death. In a similar model, more grazing takes the land from full cover through patterns to bare soil, as long as the plants spread slowly.[2]

### Reading the result

As a rule for a generator, the rain sets the kind of pattern and the slope sets the direction. The runoff term makes stripes across the slope as soon as it is strong compared with the spreading. The chapter by Punit Gandhi and others warns that real sheet flow is thousands to hundreds of thousands of times faster than the speed used in such models, because rain comes in short storms, so the numbers should be tuned to the measured spacing.[1]

## Fairy circles

Fairy circles are bare round patches in dry grassland, known from Namibia and described from Australia in 2016. The Australian ones are about 4 m across on average and stand about 10 m from their nearest neighbors, on flat land with some 330 mm of rain a year.[3] Nearly half of them have six neighbors, so the pattern is close to a honeycomb.[3] The authors explain them by water that runs from the hard bare soil to the grass around it, and found no correlation with termites or ants.[3]

A generator needs no equations for them. The centers are points of a [[blue noise|Background/Blue noise and hyperuniformity]] pattern with a spacing of 10 m, and each gets a bare disk of varying size with taller grass at its rim.

## Stones and frost

### Two feedbacks

Where ground freezes and thaws each year, mixed soil and stones separate. Mark Kessler and Brad Werner showed in 2003 that two effects explain the whole family of patterns.[4] Ice that forms in fine soil pushes soil toward places rich in soil and stones toward places rich in stones. In addition, the freezing soil squeezes the lines of stones, and the stones move along these lines.[4]

### Circles, nets and stripes

If the sorting is stronger, the model gives circles, mazes and islands of stones. In Kessler's thesis the change follows the share of fine soil: rings of stone below about 47 percent, a maze between 47 and 66 percent, and islands of stones above that.[5] If the squeezing is stronger, the lines of stone straighten and join into a net of polygons.[4] On a slope both change into stripes that run downhill, for islands between about 2 and 7 degrees and for polygons from about 4 degrees.[5]

Circles of the kind that Kessler modeled on Spitsbergen have a round center of soil about 2.4 m wide and a ring of stones about 1 m wide and 0.3 m high, and repeat every 3.6 m or so.[5] Sorted polygons range from 0.1 to 10 m.[5] In the model the pattern appears over 500 to 2,000 years of frost.[5]

### Ice wedges

In permafrost the ground cracks in a cold winter, meltwater fills the crack in spring and freezes, and after many years a wedge of ice grows that can be a meter or more wide at the top.[6] The cracks join into a net of polygons that can be seen from the air. While the wedges grow, the ground bulges up beside them, and the middle of each polygon is low and wet. When they melt, the edges sink and the middles stand high.[6]

A net of this kind is a [[Voronoi diagram|Background/Voronoi diagrams]] of evenly spread points, with a double ridge or a trench along its edges.

## Using them on terrain

- **Direction:** plant bands follow the contour lines, and stone stripes run straight downhill. The two can be drawn with [[phasor noise|Background/Noise from waves and impulses]], whose waves follow the slope or cross it.
- **Kind:** the choice between spots, maze, gaps and stripes follows from rain, slope and the share of stones, as given above.
- **Place:** plant bands need long, smooth, gentle slopes with no gullies. Stone patterns need cold, flat or gently sloping ground.
- **Cost:** the equations run on a small picture that wraps at its edges, for example 128 by 128 cells for ten spacings. The result is stored as a mask for color, stones or plants, and nothing is computed during play.

## See also

- [[Reaction-diffusion patterns|Background/Reaction-diffusion patterns]]
- [[Blue noise and hyperuniformity|Background/Blue noise and hyperuniformity]]
- [[Sand dunes and ripples|Background/Sand dunes and ripples]]
- [[Dry lakes and salt flats|Background/Dry lakes and salt flats]]
- [[Terrain texturing by slope and height|Background/Terrain texturing by slope and height]]
- [[Plant communities by program|Background/Plant communities by program]]

## References

1. Gandhi, Punit; Iams, Sarah; Bonetti, Sara; Silber, Mary (2019). ["Vegetation Pattern Formation in Drylands"](https://arxiv.org/abs/1905.05115). In *Dryland Ecohydrology*. Springer. Read as the authors' version, arXiv:1905.05115.
2. HilleRisLambers, Reinier; Rietkerk, Max; van den Bosch, Frank, et al. (2001). ["Vegetation pattern formation in semi-arid grazing systems"](https://edepot.wur.nl/18959). *Ecology*. 82 (1): 50–61.
3. Getzin, Stephan; Yizhaq, Hezi; Bell, Bronwyn, et al. (2016). ["Discovery of fairy circles in Australia supports self-organization theory"](https://doi.org/10.1073/pnas.1522130113). *Proceedings of the National Academy of Sciences*. 113 (13): 3551–3556. doi:10.1073/pnas.1522130113.
4. Kessler, M. A.; Werner, B. T. (2003). ["Self-Organization of Sorted Patterned Ground"](https://doi.org/10.1126/science.1077309). *Science*. 299 (5605). doi:10.1126/science.1077309. Read as the [abstract](https://digitalcommons.usf.edu/kip_articles/4711/).
5. Kessler, Mark A. (2002). ["Sorted Patterned Ground: Numerical Models Exhibiting Self-Organization"](https://escholarship.org/uc/item/6mb7q2xf). Doctoral thesis. University of California, San Diego.
6. Swanson, David K. (2015). ["Permafrost Landforms as Indicators of Climate Change in Parks Across the Arctic"](https://www.nps.gov/articles/aps-v12-i2-c7.htm). *Alaska Park Science*. 12 (2). National Park Service. Retrieved December 27, 2026.

*Categories: Landforms | Procedural generation | Mathematics*
