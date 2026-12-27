# Paths and trails on terrain

---

A **path on terrain** can be found as the way of least effort from one place to another. A **trail** is what many such walks leave behind. Both can be generated: the first with a search over the height grid and a formula for effort, the second by letting each walk make the ground a little easier for the next. The results bend around hills, share their middle parts and climb steep slopes in zigzags, with none of this drawn by hand.

For a game world, trails tell the player that somebody lives there and lead the eye to the good places. The same search can test whether two places are joined by ground that a character can walk on.

**Contents**

- 1 The effort of a slope
  - 1.1 A measured formula
  - 1.2 When to zigzag
- 2 The search
  - 2.1 Directions
  - 2.2 Bends, water, bridges and tunnels
- 3 Networks
- 4 Trails that form by use
- 5 Shaping the ground
- 6 See also
- 7 References

## The effort of a slope

### A measured formula

Alberto Minetti and others measured people who walked on a treadmill at slopes from 45 percent down to 45 percent up. The energy for each kilogram of body and each meter of the way follows from the slope `i`, the rise divided by the horizontal distance, in joules:[1]

`C(i) = 280.5 i^5 - 58.7 i^4 - 76.8 i^3 + 51.9 i^2 + 19.6 i + 2.5`

The formula gives 2.5 on level ground and is lowest, 0.94, at 15 percent downhill. At the best speeds the measured values were lower, 1.64 on level ground and 0.81 at 10 percent downhill.[1] The curve rises again on steeper descents, so walking down a cliff is no bargain. The formula must not be used beyond 45 percent.

### When to zigzag

To gain a height `H` at the slope `i`, one has to walk `H / sin(arctan i)` meters, so the effort for each meter of height is `C(i) / sin(arctan i)`. For the formula above this is lowest at 29 percent, and the curve is flat there. Minetti's group puts the best slope between 20 and 30 percent and concludes that mountain paths should have this slope.[1] On a steeper hillside it takes less effort to cross the slope at an angle and to turn back and forth, so that the path keeps the best slope. If the hill rises with the slope `s` and the best slope is `b`, the path seen from above runs at an angle to the steepest line whose cosine is `b / s`. Marcos Llobera and T. J. Sluckin studied this critical slope for people in 2008.[2]

A search finds such bends by itself if its cost grows fast enough with the slope and if it can choose among enough directions.

## The search

### Directions

Eric Galin, Adrien Peytavie, Nicolas Maréchal and Eric Guérin described the method for roads in 2010.[3] The cells of the height grid are the nodes, and the A* search ([[Pathfinding and steering|Background/Pathfinding and steering]]) finds the cheapest way. With links only to the eight neighbors, a path can turn only in steps of 45 degrees. They link each cell to all cells `(i, j)` within `k` cells for which `i` and `j` have no common divisor. This gives 8 directions for `k = 1`, 16 for 2, 32 for 3 and 80 for 5.[3]

```text
cost of a link:
    for each cell that the link passes:
        slope = change of height / horizontal length of this piece
        if |slope| > limit: the link is closed
        cost += length along the ground * C(slope) * ground factor
estimate to the goal = straight distance * lowest possible C * lowest factor
```

The cost must be summed along the link and not only taken from its ends. A long link would otherwise leap over a gully that it cannot see. The estimate must never be higher than the true cost, or the search can miss the best way.

### Bends, water, bridges and tunnels

Other costs are added in the same way: deep water, dense plants and tight bends. A cost for bends needs the heading as a part of the node, for example 12 headings for each cell, which multiplies the work.[3] In their test on 60 by 60 cells the time rose from 0.11 to 1.75 seconds.[3] Bridges and tunnels are links between more distant cells with their own cost for length and height. There are very many of these, so a random selection of them is tried at each step.[3]

## Networks

Joining all places with their cheapest paths gives far too many roads. A year later, Galin and others chose among them with a rule for neighborhoods.[4] With `d` as the cost of the cheapest path, the link between `a` and `b` is kept only if no third place `p` satisfies

`d(a, p)^g + d(p, b)^g < d(a, b)^g`

A `g` near 1 keeps many direct roads, and a large one keeps few.[4] In one example 1.2 gave 19 major and 70 minor roads, and 8 gave 9 and 29.[4] Paths that run close together are merged, and a junction appears where they part.[4] The same rule makes [[cave networks|Background/Procedural caves]].

## Trails that form by use

People and animals do not plan networks. Dirk Helbing, Joachim Keltsch and Péter Molnár modeled how trails grow on a lawn.[5] Every step makes the ground at that place more comfortable, up to a limit, and the ground recovers with time. A walker heads for the goal and is also drawn toward ground that others have worn. Two walks that start apart and end near each other join into one trail. If the pull of old trails is weak, a direct trail joins every pair of places. If it is strong, the shortest total network remains, and in between the result looks like the trails of real campuses.[5]

S. J. Gilks and J. P. Hague extended the model to mountains. Slopes that are too steep to climb straight close a range of directions, and zigzags appear if walkers tend to keep their heading from one step to the next.[6]

In a generator the same effect comes from repeated searches:

```text
wear = 0 everywhere
repeat 3 to 5 times:
    for each pair of places: find the cheapest path,
        with cost * (1 - 0.45 * wear)
    count the paths through each cell
    wear = part of the old wear + count / (count + constant)
```

The searches of one round do not depend on each other and can run on several threads. Pierre Ecormier-Nocca and others used a related idea for whole herds in 2021: a graph joins places with water and food, and the traffic of each kind of animal, weighted with its mass, shows where the ground is bare.[7]

## Shaping the ground

A road needs a cut into the hill on one side and a bank on the other. Galin's method takes the height of the road within its width and blends to the old ground over a margin on both sides, and removes the plants there.[3] A footpath needs less. A shallow groove, bare soil, fewer plants and small stones at its edge follow from the wear value alone.

## See also

- [[Pathfinding and steering|Background/Pathfinding and steering]]
- [[Procedural caves|Background/Procedural caves]]
- [[Plant communities by program|Background/Plant communities by program]]
- [[River network laws|Background/River network laws]]
- [[Checking generated worlds|Background/Checking generated worlds]]

## References

1. Minetti, Alberto E.; Moia, Christian; Roi, Giulio S., et al. (2002). ["Energy cost of walking and running at extreme uphill and downhill slopes"](https://iris.unibs.it/retrieve/ddc633e4-3c03-4e2e-e053-3705fe0a4c80/Minetti%20JAP%202002.pdf). *Journal of Applied Physiology*. 93: 1039–1046. doi:10.1152/japplphysiol.01177.2001.
2. ["Zigzag: not the shortest route, but often the most efficient"](https://www.washington.edu/news/2008/02/21/zigzag-not-the-shortest-route-but-often-the-most-efficient/). *University of Washington*. February 21, 2008. Retrieved December 27, 2026.
3. Galin, E.; Peytavie, A.; Maréchal, N.; Guérin, E. (2010). ["Procedural Generation of Roads"](https://perso.liris.cnrs.fr/egalin/Articles/2010-roads.pdf). *Computer Graphics Forum*. 29 (2): 429–438.
4. Galin, E.; Peytavie, A.; Guérin, E.; Beneš, B. (2011). ["Authoring Hierarchical Road Networks"](https://perso.liris.cnrs.fr/eric.guerin/download/pg2011.pdf). *Computer Graphics Forum*. 30 (7).
5. Helbing, Dirk; Keltsch, Joachim; Molnár, Péter (1997). ["Modelling the evolution of human trail systems"](https://ar5iv.labs.arxiv.org/html/cond-mat/9805158). *Nature*. Read as the authors' version, arXiv:cond-mat/9805158.
6. Gilks, S. J.; Hague, J. P. (2009). ["Mountain trail formation and the active walker model"](https://ar5iv.labs.arxiv.org/html/0812.1536). Read as arXiv:0812.1536.
7. Ecormier-Nocca, Pierre; Cordonnier, Guillaume; Carrez, Philippe, et al. (2021). ["Authoring Consistent Landscapes with Flora and Fauna"](https://doi.org/10.1145/3450626.3459952). *ACM Transactions on Graphics*. 40 (4): 105. doi:10.1145/3450626.3459952.

*Categories: Procedural generation | Landforms | Algorithms*
