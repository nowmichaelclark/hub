# Generation in any order

---

**Generation in any order** means that each part of a generated world comes out the same no matter which part is asked for first. An endless world needs it, because players walk in different directions, and a program that works on several threads needs it, because nobody knows which thread will finish first. Noise has the property for free. Even spacing, matching tiles, mazes and rivers do not, since each of their parts depends on its neighbors.

Research on computer graphics and on algorithms has found a general cure for part of these problems. If every element gets a random rank from its place, and an element is settled as soon as all its neighbors of better rank are, the result equals that of working through the elements one by one, and it can be computed from a small surrounding area. For other problems, such as a maze in which every place is joined by exactly one way, it is proved that no such local method exists in general.

**Contents**

- 1 The property
- 2 Functions of the place
- 3 Random ranks
- 4 Repair in rounds
- 5 Tiles with colored corners
- 6 What cannot be done locally
- 7 Trees and mazes
- 8 Large shapes
- 9 Cost
- 10 See also
- 11 References

## The property

In the theory of algorithms the property is studied under the name local computation algorithm. Such a program answers questions about one large result, such as whether a given point belongs to it, without ever making the whole. Noga Alon, Ronitt Rubinfeld, Shai Vardi and Ning Xie describe two demands: all answers must fit one valid result, and each answer may use only a small part of the time and memory that the whole would take.[1] The random numbers are drawn once and stay the same for all questions.[2] For a game, the seed plays this part.

A related idea in games is the padding that a layer needs around a chunk, described in [[Layered world generation|Background/Layered world generation]].

## Functions of the place

The simplest case is a value that needs nothing but its own coordinates. A hash function turns the seed and the place into a number, and [[noise|Background/Noise for terrain and placement]] blends such numbers. A hash has a period, after which it repeats. In a dissertation of 2007, Ares Lagae built hash functions from several small tables whose period is about 3,000 times as long, for about five times the time of a common one.[3]

## Random ranks

Many placement problems have the same form: choose as many elements as possible so that no two chosen ones are neighbors. Points that keep a minimum distance are one case. The plain method goes through the elements in a random order and keeps each one that does not clash with those already kept.

This can be done in rounds. Each element gets a random rank. In a round, each element that ranks before all its remaining neighbors is kept, and its neighbors are dropped. Guy Blelloch, Jeremy Fineman and Julian Shun proved in 2012 that the result is exactly the one that the plain method gives for the same order, and that the number of rounds is small.[4] Manuela Fischer and Andreas Noever then showed that the number grows only with the logarithm of the number of elements, and that no better bound is possible.[5]

If the rank is a hash of the place, each part of the world can run the rounds for itself. An element can be settled in the first round from its direct neighbors, and each further round looks further out. With a fixed number of rounds the distance is fixed too, at the price of a few elements that are still open at the end and are left out.

For spaced points, Li-Yi Wei gave another scheme in 2008. The plane is divided into cells, and samples are drawn at the same time in cells that are too far apart to clash. It ran on a graphics processor with a constant cost for each sample.[6]

## Repair in rounds

A second scheme starts with a rough result and improves all places at once. Each place computes its new value from the old values around it, and the new ones are used only when all are done. Wei and Marc Levoy described this for textures in 2002. A texture is grown from a small example by looking for matching neighborhoods, which normally depends on the order. With several stored generations for each pixel, a pixel uses only the coarser picture and the earlier generations, and every order gives the same picture.[7]

Sylvain Lefebvre and Hugues Hoppe brought the idea to graphics processors. In their method, chance comes from a hash of the coordinates, and two rounds of repair with four partial steps each look at five by five pixels. A pixel can therefore depend on others at most 16 pixels away, and a window of the endless texture needs only that much border. On a graphics card of the time, moving a window of 256 by 256 pixels took about 1.4 milliseconds a frame.[8]

The method Terrain Diffusion uses the same principle for a [[neural network|Background/Neural world models]] that makes land.

## Tiles with colored corners

Square tiles with colored edges, called Wang tiles, can cover the plane with no repeating pattern. Lagae colored the corners of the tiles instead. A hash gives each corner of the grid its color, and each cell then takes the tile with those four corners, with no look at any neighbor. With two colors 16 tiles are enough, and with three 81. Tiles with colored edges fail to control the meeting of diagonal neighbors, and colored corners do not have that fault.[3] Tiles can hold points, textures or pieces of a map that were prepared with care ahead of time.

## What cannot be done locally

Some rules resist. Coloring a grid so that neighbors differ can be done with nearly local information with four colors, and needs the whole grid with three, as described in [[Constraint-based generation|Background/Constraint-based generation]].

There is a finer limit even with four colors. Work by Alexander Holroyd and others on a row of cells asked for a coloring in which cells that are not neighbors have nothing to do with each other. It can be made from local random numbers, but the area that a cell must read has no upper bound, and no average either, in the construction of a paper from 2014. With a fixed limit on the area it is impossible.[9]

A set of links that joins all places with no circle, called a spanning tree, is worse. Pan Peng and Yuyang Wang recall the reason in a paper of 2026: a long circle must lose exactly one link, and to know whether a given link is the lost one, a program has to look at a large part of the circle. No program that reads only a small part can therefore exist for general networks. They give one for networks that are especially well connected.[2] A grid is not of that kind.

## Trees and mazes

A game can get around the limit by giving up a demand. If the maze may have circles, the local methods above are enough. If it may have a visible structure, each cell can link to a neighbor on a fixed side, or each large block can hold a maze of its own with the doors between blocks chosen by a hash.

In a finite area, order still matters less than it seems. James Propp and David Wilson describe the making of a random maze in which every cell has a stack of arrows, drawn ahead of time. The top arrows are shown, and wherever they form a circle, the arrows of the circle are thrown away. They proved that the circles may be removed in any order and the final maze is the same.[10] A program on many threads can therefore make one maze, if the arrows come from a hash of the cell and a count.

## Large shapes

A river or a road depends on ground far away. Practical systems plan at a coarse scale first. LayerProcGen lets a layer with large chunks plan for a wide area, and finer layers read the plan ([[Layered world generation|Background/Layered world generation]]). A preprint of December 2026 by José Martins and others aims at rain shadows, snowy peaks and oases with rivers in an endless flat world. By its abstract, each place traces back along the path that air took to reach it, instead of blowing the air forward over the whole map, so that the work stays local and chunks agree.[11]

## Cost

Working locally repeats work, because neighboring areas compute the same border. The wider the reach of a rule, the larger the chunks have to be before the border stops mattering. In the texture method of Wei and Levoy, a single pixel asked for alone could need more than a thousand others to be made, while whole areas shared nearly all of that work through a store of finished pixels.[7]

## See also

- [[Layered world generation|Background/Layered world generation]]
- [[Constraint-based generation|Background/Constraint-based generation]]
- [[Noise for terrain and placement|Background/Noise for terrain and placement]]
- [[Seeded randomness|Background/Seeded randomness]]

## References

1. Alon, N.; Rubinfeld, R.; Vardi, S.; et al. ["Space-efficient Local Computation Algorithms"](https://web.math.princeton.edu/~nalon/PDFS/spaceeff.pdf). Princeton University. Retrieved December 27, 2026.
2. Peng, Pan; Wang, Yuyang (2026). ["Local Computation Algorithms for (Minimum) Spanning Trees on Expander Graphs"](https://drops.dagstuhl.de/storage/00lipics/lipics-vol374-icalp2026/html/LIPIcs.ICALP.2026.147/LIPIcs.ICALP.2026.147.html). *ICALP 2026*. LIPIcs 374.
3. Lagae, Ares (2007). ["Tile-Based Methods in Computer Graphics"](https://lirias.kuleuven.be/retrieve/67304). Dissertation. Katholieke Universiteit Leuven.
4. Blelloch, G. E.; Fineman, J. T.; Shun, J. (2012). ["Greedy Sequential Maximal Independent Set and Matching are Parallel on Average"](https://www.cs.cmu.edu/~guyb/paralg/papers/BlellochFinemanShun12.pdf). *SPAA '12*.
5. Fischer, Manuela; Noever, Andreas. ["Tight Analysis of Parallel Randomized Greedy MIS"](https://ar5iv.arxiv.org/html/1707.05124). Authors' version. Retrieved December 27, 2026.
6. Wei, Li-Yi (2008). ["Parallel Poisson disk sampling"](https://history.siggraph.org/?p=112825). *ACM SIGGRAPH History Archives*. Retrieved December 27, 2026.
7. Wei, Li-Yi; Levoy, Marc (2002). ["Order-Independent Texture Synthesis"](https://arxiv.org/pdf/1406.7338). Stanford University technical report. Retrieved December 27, 2026.
8. Lefebvre, Sylvain; Hoppe, Hugues. ["Parallel Controllable Texture Synthesis"](https://hhoppe.com/paratexsyn.pdf). Microsoft Research. Retrieved December 27, 2026.
9. Holroyd, Alexander E. (2014). ["One-dependent coloring by finitary factors"](https://ar5iv.arxiv.org/html/1411.1463). Author's version. Retrieved December 27, 2026.
10. Propp, James Gary; Wilson, David Bruce (1998). ["How to Get a Perfectly Random Sample from a Generic Markov Chain and Generate a Random Spanning Tree of a Directed Graph"](https://www2.stat.duke.edu/~scs/Projects/Trees/Theory/ProppWilson1998.pdf). *Journal of Algorithms*. 27: 170–217.
11. Martins, J.; Cardoso, F.; Hartz, C.; et al. (December 2026). ["Real-time Procedural Generation of Coherent Infinite Multi-biome 2D Landscapes"](https://www.alphaxiv.org/abs/2612.24281). Preprint, abstract. Retrieved December 27, 2026.
