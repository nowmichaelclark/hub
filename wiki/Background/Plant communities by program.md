# Plant communities by program

---

A **plant community** in a computer program is a set of plants whose places and sizes follow from one another. Big trees stand apart, bushes fill the light between them, and seedlings gather near their parents but not in deep shade. A scatter that places each plant alone has none of this, even if the numbers are right.

There are two ways to get it. A simulation lets plants grow, shade each other, die and spread seeds for some hundred years. A synthesis copies the statistics of distances from an example. Both are too slow for the moment of play and well suited to making tiles ahead of time.

**Contents**

- 1 Where a species can live
- 2 Growing and competing
  - 2.1 A small model
  - 2.2 Self-thinning
- 3 Plants and land together
- 4 Copying the pattern of an example
- 5 Large areas
- 6 See also
- 7 References

## Where a species can live

Each species gets a range for temperature, soil water and sunlight. For each of these a function is 1 over the best part of the range and falls to 0 at its ends.[1] The fitness of a place is the smallest of the values, since a plant with plenty of light still dies of thirst. This is Liebig's law of the minimum.[1] The inputs come from the terrain: temperature falls by 6.5 °C for each 1,000 m of height, sunlight depends on slope and direction, and water collects in hollows.[1]

The minimum matters for looks too. Multiplying or adding the values gives soft mixtures everywhere, and the minimum gives clear borders.

## Growing and competing

### A small model

Models that follow single plants describe each as a circle, the zone from which it draws light and water.[2] The larger plant shades the smaller one and is hardly affected in return. One year of such a model is short:

```text
for each plant p:
    free = 1
    for each larger plant q that overlaps p:
        free *= 1 - 0.95 * (share of p under q)
    health = 0.7 * health + 0.3 * free * fitness
    radius += growth * health * (1 - radius / max radius)
remove p with a small chance each year, and with a large one
    if its health is below what the species can bear
for each grown plant: throw some seeds, up to a set distance;
    a seed that lands under a crown is lost
```

With a grid of buckets for the search of neighbors, the work grows in proportion to the number of plants. Three numbers give a species its role: the size it reaches, the shade that it can bear and the distance of its seeds. A species that bears shade ends up under the trees, and one that throws many seeds far is the first on bare ground.

### Self-thinning

As a stand grows, the weaker plants die, and the mean mass `w` of a plant and the number `p` for each area follow a line:[3]

`w = C * p^(-a)`

Yoda and others proposed `a = 3/2` in 1963, and other arguments give `4/3`.[3] Models with competition gave values from 0.9 to 1.8.[3] For a scatter without a simulation this gives a rule of thumb: if plants get twice as tall and wide, about a quarter of them can stay on the same area, because crowns fill a fixed share of the ground.

## Plants and land together

Guillaume Cordonnier and others joined such a model to erosion in 2017.[1] Every cell of 10 by 10 m holds layers of rock, stones, sand and humus, the density of grass, and the count, height and age of bushes and trees. Random events act on single cells and run downhill: rain, falling rocks, lightning, fire, growth and death. Roots hold the soil, dead leaves turn into humus, and a landslide clears a strip in the forest that fills again.[1] The result is a landscape in which each scar has a history. One step of a year took 0.6 seconds for 256 by 256 cells and 38 seconds for 1,024 by 1,024 on an ordinary processor. Running water took 73 and 96 percent of that.[1]

Pierre Ecormier-Nocca and others added animals in 2021. They compute a steady state from plants up to hunters and show the [[trails|Background/Paths and trails on terrain]] between water and food as bare ground.[4]

## Copying the pattern of an example

The pair correlation function describes a pattern by its distances. For each distance `r` it gives the number of neighbors at that distance, divided by the number that a random scatter would have.[5] It is 1 for pure chance, below 1 where plants avoid each other and above 1 where they gather. Between two species it shows whether bushes keep away from trees or crowd at their feet.

Ecormier-Nocca and others published a method in 2019 for disks of given sizes. It places them at random as long as these curves stay near those of an example, and then moves the centers downhill until they match.[5] Since two disks can be nested, overlapping or apart, they measure the distance between disks with a formula that separates these three cases. Species are placed one after the other, trees first, and a small set of links between them is enough.[5] A forest of 460 disks took 2 minutes, and a dense one of 2,300 disks with nine species 30 minutes.[5] It is a tool for making stock and not for run time.

The same function is a fine test. A generator whose curve for trees is flat at 1 down to a distance of zero lets trunks grow through each other.

## Large areas

James Gain and others simulate small plots for many combinations of temperature, rain, sun and slope, and store the statistics of each.[6] A large landscape is then filled by looking up the conditions at each place and drawing plants that match, much faster than a full simulation.[6] The user can brush on age, density and variety.[6]

For a game the plan can be simpler. A few tiles that wrap at their edges, each with a grown community for one kind of ground, are made ahead of time. At a place in the world, the plant is kept if the ground there suits its species. The spacing of the tile then survives, and only the borders are cut by the terrain. For an even scatter with no structure, a [[tile of ranks|Background/Blue noise and hyperuniformity]] is enough.

## See also

- [[Blue noise and hyperuniformity|Background/Blue noise and hyperuniformity]]
- [[Self-organized ground patterns|Background/Self-organized ground patterns]]
- [[Procedural plants|Background/Procedural plants]]
- [[Noise for terrain and placement|Background/Noise for terrain and placement]]
- [[Paths and trails on terrain|Background/Paths and trails on terrain]]

## References

1. Cordonnier, Guillaume; Galin, Eric; Gain, James, et al. (2017). ["Authoring Landscapes by Combining Ecosystem and Terrain Erosion Simulation"](https://www.cs.purdue.edu/cgvlab/www/resources/papers/Cordonnier-ACM_Trans_Graph-2017-Authoring_Landscapes_by_Combining_Ecosystem_and_Terrain_Erosion_.pdf). *ACM Transactions on Graphics*. 36 (4): 134. doi:10.1145/3072959.3073667.
2. Deussen, Oliver; Hanrahan, Pat; Lintermann, Bernd, et al. (1998). ["Realistic modeling and rendering of plant ecosystems"](https://graphics.stanford.edu/papers/ecosys/ecosys.pdf). *SIGGRAPH 98*.
3. Mrad, Assaad; Manzoni, Stefano; Oren, Ram, et al. (2020). ["Recovering the Metabolic, Self-Thinning, and Constant Final Yield Rules in Mono-Specific Stands"](https://doi.org/10.3389/ffgc.2020.00062). *Frontiers in Forests and Global Change*. 3: 62. doi:10.3389/ffgc.2020.00062.
4. Ecormier-Nocca, Pierre; Cordonnier, Guillaume; Carrez, Philippe, et al. (2021). ["Authoring Consistent Landscapes with Flora and Fauna"](https://doi.org/10.1145/3450626.3459952). *ACM Transactions on Graphics*. 40 (4): 105. doi:10.1145/3450626.3459952.
5. Ecormier-Nocca, Pierre; Memari, Pooran; Gain, James; Cani, Marie-Paule (2019). ["Accurate Synthesis of Multi-Class Disk Distributions"](https://people.cs.uct.ac.za/~Jgain/wp-content/papercite-data/pdf/ecormier-nocca2019.pdf). *Computer Graphics Forum*. 38 (2). doi:10.1111/cgf.13627.
6. Gain, James; Long, Harry; Cordonnier, Guillaume; Cani, Marie-Paule (2017). ["EcoBrush: Interactive Control of Visually Consistent Large-Scale Ecosystems"](https://diglib.eg.org/items/70e40ede-02cf-4508-b502-46605624ae76/full). *Computer Graphics Forum*. 36 (2): 63–73. Read as the abstract.

*Categories: Procedural generation | Plants | Simulation*
