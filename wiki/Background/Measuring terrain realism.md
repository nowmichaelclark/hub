# Measuring terrain realism

---

**Measuring terrain realism** means giving a generated landscape a number that says how much it resembles real land. No single number does this. The shares of landforms such as ridge, hollow and slope come close to what people see. The laws of river networks test what the eye misses, and the ease with which water drains tests what noise gets wrong.

These measures cost a fraction of a second. They can reject bad seeds, compare two versions of a generator and serve as the goal when its settings are fitted to a real place.

**Contents**

- 1 Landforms from lines of sight
  - 1.1 The method
  - 1.2 The table
- 2 A score from human judgments
- 3 What the score cannot see
- 4 Other measures
- 5 Comparing with a real place
- 6 See also
- 7 References

## Landforms from lines of sight

### The method

Jarosław Jasiewicz and Tomasz Stepinski described geomorphons in 2013, and the program GRASS GIS contains them.[1] Each cell looks in the eight compass directions out to a chosen distance. In each direction the program takes the highest angle upward and the highest angle downward from the cell to the ground, the zenith and nadir lines. If the ground stands clearly higher in that direction, it notes a plus, if clearly lower, a minus, and otherwise a zero. A threshold, for example one degree, says what counts as clear.[1]

```text
for each of 8 directions:          step = cell, or 1.414 * cell on a diagonal
    up   = max over k = 1..L of  (h[k] - h0) / (k * step)      as an angle
    down = max over k = 1..L of  (h0 - h[k]) / (k * step)      as an angle
    if up - down >  threshold: plus  += 1
    if down - up >  threshold: minus += 1
form = table[minus][plus]
```

Because the line of sight ends at the horizon, the method finds the size of a landform by itself, up to the distance `L`.[1] There are 498 different patterns if turned and mirrored ones count as one, and they are sorted into ten forms by the number of pluses and minuses.[1]

### The table

The rows are the number of minuses and the columns the number of pluses. PK is a peak, RI ridge, SH shoulder, SP spur, SL slope, HL hollow, FS footslope, VL valley, PT pit and FL flat.[1]

| Minus | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|---|
| 0 | FL | FL | FL | FS | FS | VL | VL | VL | PT |
| 1 | FL | FL | FS | FS | FS | VL | VL | VL | |
| 2 | FL | SH | SL | SL | HL | HL | VL | | |
| 3 | SH | SH | SL | SL | SL | HL | | | |
| 4 | SH | SH | SP | SL | SL | | | | |
| 5 | RI | RI | SP | SP | | | | | |
| 6 | RI | RI | RI | | | | | | |
| 7 | RI | RI | | | | | | | |
| 8 | PK | | | | | | | | |

The shares of the ten forms over a map describe its character in ten numbers. Turning the map does not change them much, and they are the same for a map and its copy with a constant added.

## A score from human judgments

Suren Deepak Rajasekaran and others asked people which of two pictures of terrain looked more real, and fitted a formula for the answers to the normalized shares of the ten forms.[2] They call it the Perceived Terrain Realism Metric:

```text
score = (-38.02 + 3.55 pit + 1.75 peak + 25.12 flat + 9.61 valley
         + 7.59 ridge + 6.71 hollow + 9.02 spur + 7.31 shoulder
         + 28.95 slope + 7.63 footslope) / 69.96
```

The formula explains 72 percent of the variation in the judgments.[2] In the ratings by people, all kinds of real terrain came above all kinds of generated terrain. Real land shaped by rivers had 0.78, noise with thermal erosion 0.50, with river erosion 0.40, plain layered noise 0.35 and ridged noise 0.02.[2] When the features of real terrain were transferred to generated terrain with a neural network, the judgment rose to 0.67.[2]

Taken alone, the share of valleys and of ridges went along with higher ratings and the share of even slopes with lower ones.[2] The large factor for slopes in the formula does not contradict this, because the ten shares depend on each other. Two things stand in the way of using it. Shares that add up to 1 always give a negative score, so the paper must have rescaled them, and it does not say how. It also does not give the look-out distance and threshold that it used, and says that the forms depend on the resolution.[2] The formula is therefore of use for comparing maps that were treated alike, and not as an absolute grade.

## What the score cannot see

The shares count forms and ignore how they are joined. Noise with a well-chosen mix of layers can reach the shares of a real mountain range and still have no rivers: its hollows end in pits, and its valleys lead nowhere. The opposite test uses the [[laws of river networks|Background/River network laws]], such as Hack's law, which ties the length of a river to the area that it drains. Layered noise fails it clearly.

## Other measures

- **Draining:** the volume of rock that has to be cut away until all water can leave, see [[Checking generated worlds|Background/Checking generated worlds]].
- **Heights:** the share of land at each height. Glaciers gather it near the height at which snow stays all year.[3]
- **Roughness by scale:** the strength of each wavelength, or how the height difference grows with distance. Many real terrains follow a power law over some range.
- **Peaks and lakes by importance:** the list of rise and saddle heights from [[persistent homology|Background/Persistent homology]].
- **Learned distances:** the distance between the features that a neural network finds in real and generated maps. In one paper the score called FID was 14.8 for land from a neural network whose pieces were joined by a new method, and 187 for pieces that were only blended into each other with a Perlin-based mask.[4] It needs thousands of maps and rewards likeness to the training data.

## Comparing with a real place

A single real map gives a target but no tolerance. The simple way to get one is to cut the map into quarters and to compare each with the other three. Compared with the whole, a quarter looks too similar, because it is a part of it. A generated map that lies within the spread of the quarters cannot be told from the place by that measure. As a distance between two lists of shares, half the sum of the absolute differences is easy to read: it is the share of the land that would have to change its form.

The grid must match. A map with cells of 90 m contains no small gullies, and a game zone with cells of 2 m does, so the look-out distance should cover the same distance on the ground or the same number of cells of a like landform.

## See also

- [[River network laws|Background/River network laws]]
- [[Checking generated worlds|Background/Checking generated worlds]]
- [[Persistent homology|Background/Persistent homology]]
- [[Fitting a generator to examples|Background/Fitting a generator to examples]]
- [[Measuring variety|Background/Measuring variety]]

## References

1. ["r.geomorphon"](https://manpages.debian.org/testing/grass-doc/r.geomorphon.1grass.en.html). *GRASS GIS manual*. Retrieved December 27, 2026. After Jasiewicz, Jarosław; Stepinski, Tomasz F. (2013). "Geomorphons: a pattern recognition approach to classification and mapping of landforms". *Geomorphology*. 182: 147–156.
2. Rajasekaran, Suren Deepak; Kang, Hao; Čadík, Martin, et al. (2022). ["PTRM: Perceived Terrain Realism Metric"](https://dcgi.fel.cvut.cz/wp-content/wpallimport-dist/publications/pdf/publications-2022-rajasekaran-tap-ptrm-paper.pdf). *ACM Transactions on Applied Perception*.
3. Cordonnier, Guillaume; Jouvet, Guillaume; Peytavie, Adrien, et al. (2023). ["Forming Terrains by Glacial Erosion"](https://doi.org/10.1145/3592422). *ACM Transactions on Graphics*. 42 (4): 61. doi:10.1145/3592422.
4. Goslin, Alexander (2026). ["InfiniteDiffusion: Bridging Learned Fidelity and Procedural Utility for Open-World Terrain Generation"](https://doi.org/10.1145/3799902.3811080). *SIGGRAPH Conference Papers '26*. doi:10.1145/3799902.3811080.

*Categories: Procedural generation | Landforms | Testing*
