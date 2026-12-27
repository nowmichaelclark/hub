# Generation in any order

---

**Generation in any order** means that each part of a generated world comes out the same no matter which part is asked for first. An endless world needs it, because players walk in different directions, and a program that works on several threads needs it, because nobody knows which thread will finish first. Noise has the property for free. The usual methods for even spacing, matching tiles, mazes and rivers do not, since each part depends on its neighbors.

Research on computer graphics and on algorithms has found a general cure for part of these problems. If every element gets a random rank from its place, and an element is settled as soon as all its neighbors of better rank are, the result equals that of working through the elements one by one, and it can be computed from a small surrounding area. For other problems it is proved that no such method exists in general. One is to join all places of an unknown network by exactly one way. On a plain grid a simple rule can still do it, with a slant that shows.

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

The simplest case is a value that needs nothing but its own coordinates. A hash function turns the seed and the place into a number, and [[noise|Background/Noise for terrain and placement]] blends such numbers. A hash has a period, after which it repeats. In a dissertation of 2007, Ares Lagae built hash functions from several small tables whose period is almost 3,000 times as long as that of a common one, for about five times the time.[3]

## Random ranks

Many placement problems have the same form: choose as many elements as possible so that no two chosen ones are neighbors. Points that keep a minimum distance are one case. The plain method goes through the elements in a random order and keeps each one that does not clash with those already kept.

This can be done in rounds. Each element gets a random rank. In a round, each element that ranks before all its remaining neighbors is kept, and its neighbors are dropped. Guy Blelloch, Jeremy Fineman and Julian Shun showed in 2012 that the finished result is exactly the one that the plain method gives for the same order. They proved that for a random order the number of rounds is very likely small: it grows at most with the square of the logarithm of the number of elements.[4] Manuela Fischer and Andreas Noever later lowered this to the logarithm itself, again with high probability, and the limit cannot be improved.[5]

If the rank is a hash of the place, each part of the world can run the rounds for itself. An element can be settled in the first round from its direct neighbors, and each further round looks further out. With a fixed number of rounds the distance is fixed too. The result is then only a part of the full one, since elements that are still open at the end are left out. Alon and others point to a known conversion of this kind, which turns a method with a constant number of rounds into one that answers single questions.[1]

For spaced points, Li-Yi Wei gave another scheme in 2008. The plane is divided into cells, and samples are drawn at the same time in cells that are too far apart to clash. It ran on a graphics processor with a constant cost for each sample.[6]

## Repair in rounds

A second scheme starts with a rough result and improves all places at once. Each place computes its new value from the old values around it, and the new ones are used only when all are done. Wei and Marc Levoy described this for textures in 2002. A texture is grown from a small example by looking for matching neighborhoods, which normally depends on the order. With several stored generations for each pixel, a pixel uses only the coarser picture and the earlier generations, and every order gives the same picture.[7]

Sylvain Lefebvre and Hugues Hoppe brought the idea to graphics processors. The texture grows from a coarse picture to finer ones. At each size, chance comes from a hash of the coordinates, and usually two rounds of repair with four partial steps each look at five by five pixels. Within one size, a pixel can therefore depend on others at most 16 pixels away, so a window of the endless texture needs only that much border at each size. On a graphics card of the time, moving a window of 256 by 256 pixels by one pixel a frame took about 1.4 milliseconds.[8]

Terrain Diffusion, a method that makes land with a neural network, also covers an endless plane with fixed windows and works out only those that a region needs. It is described in [[Neural world models|Background/Neural world models]].

## Tiles with colored corners

Square tiles with colored edges, called Wang tiles, can cover the plane with no repeating pattern. Lagae colored the corners of the tiles instead. A hash gives each corner of the grid its color, and each cell then takes the tile with those four corners, with no look at any neighbor. With two colors 16 tiles are enough, and with three 81. Tiles with colored edges fail to control the meeting of diagonal neighbors, and colored corners do not have that fault.[3] Tiles can hold points, textures or pieces of a map that were prepared with care ahead of time.

## What cannot be done locally

Some rules resist. Coloring a grid so that neighbors differ can be done with nearly local information with four colors, and needs the whole grid with three, for methods without random choices, as described in [[Constraint-based generation|Background/Constraint-based generation]].

There is a finer limit even with four colors. Work by Alexander Holroyd and others on a row of cells asked for a coloring in which cells that are not neighbors have nothing to do with each other. In a paper of 2014, Holroyd showed that one with four colors, found in earlier work with a colleague, can be made from independent random numbers, one set for each cell. Each cell reads only a finite stretch of them, but the length has no upper limit, and its average is infinite in this construction. With a fixed limit on the length it is impossible, with any number of colors.[9]

A set of links that joins all places with no circle, called a spanning tree, is worse. Pan Peng and Yuyang Wang recall the reason in a paper of 2026. In a long chain every link is needed, while a long circle must lose one, and to tell the two apart a program has to look at a large part of the network. No program that reads only a small part can therefore exist for general networks. The authors give one for networks that are especially well connected, called expanders, though it still has to read more as the network grows.[2]

## Trees and mazes

The proof is about networks whose links are not known ahead of time. On a full grid a simple rule does better: each cell opens the way to one of two fixed neighbors, such as the one to the east or the one to the south, by chance. Hengrui Zhang, who programmed this method in 2025, notes that each choice depends on the present cell only, that the maze is connected and has no loops, and that it leans visibly along one diagonal.[10]

The idea also works without an edge. Sreela Gangopadhyay, Rahul Roy and Anish Sarkar studied a model of streams on an endless grid, in which each open point links to the nearest open point in the row below. They proved in 2004 that in two and in three dimensions the links form a single tree, with probability one.[11]

In a finite area a maze with no slant can be made in any order too. James Propp and David Wilson describe the making of a random spanning tree in which every place but the root has a stack of arrows. The arrows can be thought of as drawn ahead of time, so they could come from a hash of the cell and a count. The top arrows are shown, and wherever they form a circle, the arrows of the circle are thrown away. The authors proved that the circles may be removed in any order and the final tree is the same.[12]

## Large shapes

A river or a road depends on ground far away. Practical systems plan at a coarse scale first. LayerProcGen lets a layer with large chunks plan for a wide area, and finer layers read the plan ([[Layered world generation|Background/Layered world generation]]). A preprint of December 2026 by José Martins and others aims at rain shadows, snowy peaks and oases with rivers in an endless flat world. By its abstract, each place traces back along the path that air took to reach it, instead of blowing the air forward over the whole map, so that the work stays local and chunks agree.[13]

A preprint by Michael Davis from October 2026 limits each river system to one region. The land is divided into plates by their seed points, and the shape of the land makes water stay on its plate, with seas, plateaus and mountain chains along the borders. Inside a plate the program samples the land on a coarse grid, follows the water downhill from high sources to the sea, a pit or another river, and lowers the heights so that every piece descends. The network of a plate is computed when it is first needed and then kept. No river crosses the border of a plate.[14]

## Cost

Working locally repeats work, because neighboring areas compute the same border. The wider the reach of a rule, the larger the chunks have to be before the border stops mattering. In one setup of the texture method of Wei and Levoy, a single pixel asked for alone needed 1,148 others. In test scenes that drew whole areas, with a store of finished pixels, usually less than one pixel was made for each one asked for, and never more than 3.5.[7]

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
10. Zhang, Hengrui (2025). ["Comparative Implementation of Binary Tree and Recursive Backtracking Maze Generation Algorithms in OCaml"](https://scitepress.org/publishedPapers/2025/143502/pdf/index.html). *Proceedings of EMITI 2025*: 246–251. doi:10.5220/0014350200004718.
11. Gangopadhyay, S.; Roy, R.; Sarkar, A. (2004). ["Random oriented trees: a model of drainage networks"](https://repository.ias.ac.in/72338). *The Annals of Applied Probability*. 14 (3): 1242–1266. doi:10.1214/105051604000000288. Abstract.
12. Propp, James Gary; Wilson, David Bruce (1998). ["How to Get a Perfectly Random Sample from a Generic Markov Chain and Generate a Random Spanning Tree of a Directed Graph"](https://www2.stat.duke.edu/~scs/Projects/Trees/Theory/ProppWilson1998.pdf). *Journal of Algorithms*. 27: 170–217.
13. Martins, J.; Cardoso, F.; Hartz, C.; et al. (December 2026). ["Real-time Procedural Generation of Coherent Infinite Multi-biome 2D Landscapes"](https://www.alphaxiv.org/abs/2612.24281). Preprint, abstract. Retrieved December 27, 2026.
14. Davis, Michael K. (2026). ["Plate-Local River Generation: Deterministic, Terrain-Aware, Downhill-Flowing Rivers for Infinite Procedural Worlds"](https://arxiv.org/abs/2610.00301). Preprint, not yet reviewed. arXiv:2610.00301.
