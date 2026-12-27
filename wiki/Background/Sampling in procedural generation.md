# Sampling in procedural generation

---

**Sampling in procedural generation** means drawing a result at random from a stated distribution, in which good results are likely and bad ones are rare. The designer gives a score, for example for a room that is easy to walk through or a tree that fills an outline, and the method turns the score into probabilities. The usual tool is Markov chain Monte Carlo, which starts anywhere, makes many small random changes and keeps or undoes each one by a fixed rule.

Sampling sits between a plain random generator, which knows nothing of the goal, and an optimizer, which returns one best result. It gives many different good results. The price is time, and the doubt whether the chain has run long enough. A few problems escape both: for mazes, trees and choices of unlike items there are exact methods that need no waiting and no guess.

**Contents**

- 1 From score to probability
- 2 Markov chain Monte Carlo
- 3 Layouts and rooms
- 4 Grammars under a goal
- 5 Sequential methods
- 6 Exact sampling
  - 6.1 Mazes and spanning trees
  - 6.2 Structures of a given size
  - 6.3 Sets of unlike things
- 7 Cost and repeatability
- 8 See also
- 9 References

## From score to probability

A common choice gives a result with cost c the weight e to the power of minus c, multiplied by a constant. The constant sets how strict the sampler is. When it is small, nearly everything is allowed, and when it is large, only the best results remain. The furniture work described below uses this form.[1] Physicists call the inverse of the constant temperature, because the same formula describes atoms in a warm body.

## Markov chain Monte Carlo

The first method of the family was published by Nicholas Metropolis and others in 1953 for a simulated system of many particles. A move that lowers the energy is always kept. A move that raises it is kept with a probability that shrinks as the rise grows. W. K. Hastings made the rule more general in 1970.[2] The rule needs only the difference between two scores, so the sum over all possible results, which nobody could compute, is never needed.

Simulated annealing, from 1983, uses the same rule to look for the best result instead of a fair sample. It starts hot, so that nearly every move is accepted, and cools slowly.[2] In theory its chance of finding the best result approaches certainty if the cooling is slow enough, but that schedule is far slower than the simple one in the code that the source describes.[3] Reversible jump methods, by Peter Green in 1995, allow moves that change the number of parts, such as adding a chair.[2]

ConvChain, a program by Maxim Gumin, the author of [[wave function collapse|Background/Wave function collapse]], makes pictures this way from one example. It counts the small patterns of the example, changes one random pixel at a time, and accepts changes that make the patterns more alike, and others only with some probability. For a dungeon, a low temperature gives output that looks newly built, and a high one gives output like a ruin.[4]

## Layouts and rooms

Paul Merrell and others wrote rules of interior design as scores: clear space around a door, a path wide enough to walk, chairs that face each other at a distance fit for talking, balance and alignment.[1] The chain moves a piece, turns it or swaps two pieces. Many chains ran side by side at different temperatures on a graphics card of the time, each for 10,000 steps, and suggestions came back in less than a second. Two professional designers compared rooms arranged by 18 untrained people. In four of the five rooms they preferred those made with suggestions, by a margin that chance is unlikely to explain. The sampler worked less well in rooms packed with furniture.[1]

Yi-Ting Yeh and others handled scenes in which the number of objects is open, such as a coffee shop or a golf course, where the best layouts for different numbers of objects can look very unlike each other.[5] Infinigen Indoors, a generator of homes for training vision systems, uses simulated annealing in three stages, for large, middle and small objects. The user writes the rules as a small program, with hard conditions that must hold and soft ones that add to a score. An example for a dining table had 11 hard conditions and 25 soft terms.[6]

For game levels, Ondřej Nepožitek and Jakub Gemrot place rooms from a graph of connections. They split the graph into chains of rooms and lay out one chain at a time by annealing, with a stored table of the positions in which two room shapes can touch. On five test graphs the average time was between less than 0.01 and 0.62 seconds, on one core of a 2.7 gigahertz processor.[7]

## Grammars under a goal

A [[grammar|Background/Grammars and rewriting]] makes detailed things but is hard to aim. Jerry Talton and others solved this in 2011 by running a chain over the derivations of a grammar, with a score for the wish, for example a shape that the result should match. They showed trees, cities and buildings.[8] Such a chain sees a score only once a model is complete.[9]

## Sequential methods

Sequential Monte Carlo works on unfinished results. It grows many copies at once, scores them as they grow, drops weak ones and copies strong ones. Daniel Ritchie and others found that the order matters. In their example of a spaceship, all copies decided early to leave out the wings on the first part of the body, and nothing could take that back. Their version of 2015 lets each copy build its parts in a random order. The authors write that with little computing time its results often scored nearly twice as high as those of the older methods, on a logarithmic score. Where a result looks good for a long time and turns out badly only near the end, they expect that it could do worse than the version with a fixed order.[9]

In 2016 the same group trained a small neural network on finished results to guide the random choices. The guided generators reached a given quality up to ten times faster than unguided ones.[10]

## Exact sampling

### Mazes and spanning trees

A maze without loops is a spanning tree of the grid: a set of links that joins all cells and has no circle. Simple maze methods favor some shapes over others. David Wilson gave a method in 1996 that draws every spanning tree with equal chance. It walks at random from a cell that is not yet in the maze, erases each loop as it closes, and joins the walk to the maze when it gets there.[11] The proof shows a second useful fact. If each cell has its own fixed list of random directions, the finished tree does not depend on the order in which cells are handled.[11] James Propp and Wilson described a method that gives exact samples from other chains, by looking at a run that comes from the endless past and not from an arbitrary start.[12]

### Structures of a given size

A Boltzmann sampler, introduced by Philippe Duchon and others in 2001, draws structures such as trees and sequences.[13] It gives each result a weight that depends only on its size, so all results of the same size are equally likely. One number tunes the typical size. The program draws again until the size falls in the wanted range, and for many kinds of structure this takes time in proportion to the size on average. An exact size takes longer, usually up to the square of the size.[14]

### Sets of unlike things

Independent random draws clump: some results are near twins. A determinantal point process gives high probability to sets whose members differ. It is defined by a table of similarities, and in the most used form the chance of a set is proportional to the determinant of its part of the table, which is close to zero when two members are alike.[15] The process comes from quantum physics and the theory of random matrices, and it can be sampled exactly. Alex Kulesza and Ben Taskar wrote an introduction to it for machine learning.[16]

## Cost and repeatability

The reported times range from less than a second for a room on a graphics card[1] to about ten minutes for a tree that had to fill a given volume, grown with 300 copies on an ordinary processor.[9]

With a seeded generator and a fixed number of steps, a chain gives the same result again. A chain that stops after a fixed time does not, because a faster computer gets further. The rule for keeping a move compares decimal numbers, so small differences in [[floating-point|Background/Floating-point determinism]] results between computers can change a decision, and with it everything that follows. Wilson's method for mazes needs only whole numbers when all links count the same.

## See also

- [[Procedural generation|Background/Procedural generation]]
- [[Constraint-based generation|Background/Constraint-based generation]]
- [[Seeded randomness|Background/Seeded randomness]]
- [[The Dirichlet distribution|Background/The Dirichlet distribution]]
- [[Noise for terrain and placement|Background/Noise for terrain and placement]]
- [[Fitting a generator to examples|Background/Fitting a generator to examples]]

## References

1. Merrell, P.; Schkufza, E.; Li, Z.; et al. (2011). ["Interactive Furniture Layout Using Interior Design Guidelines"](https://paulmerrell.org//furnitureLayout2.pdf). Retrieved December 27, 2026.
2. Robert, Christian; Casella, George. ["A Short History of Markov Chain Monte Carlo: Subjective Recollections from Incomplete Data"](https://arxiv.org/pdf/0808.2902). Retrieved December 27, 2026.
3. Dudley, Richard M. ["Simulated annealing"](https://math.mit.edu/~rmd/465/simanneal.pdf). Course notes. Massachusetts Institute of Technology. Retrieved December 27, 2026.
4. Gumin, Maxim. ["ConvChain"](https://github.com/mxgmn/ConvChain). *GitHub*. Retrieved December 27, 2026.
5. Yeh, Y.-T.; Yang, L.; Watson, M.; et al. (2012). ["Synthesizing open worlds with constraints using locally annealed reversible jump MCMC"](https://history.siggraph.org/?p=110535). *ACM SIGGRAPH History Archives*. Retrieved December 27, 2026.
6. Raistrick, A.; Mei, L.; Kayan, K.; et al. (2024). ["Infinigen Indoors: Photorealistic Indoor Scenes using Procedural Generation"](https://openaccess.thecvf.com/content/CVPR2024/html/Raistrick_Infinigen_Indoors_Photorealistic_Indoor_Scenes_using_Procedural_Generation_CVPR_2024_paper.html). *CVPR 2024*: 21783–21794.
7. Nepožitek, Ondřej; Gemrot, Jakub. ["Fast Configurable Tile-Based Dungeon Level Generator"](https://artemis.ms.mff.cuni.cz/main/papers/Fast_Configurable_Tile_Based_Dungeon_Level_Generator.pdf). Charles University. Retrieved December 27, 2026.
8. Talton, J.; Lou, Y.; Lesser, S.; et al. (2011). ["Metropolis Procedural Modeling"](https://research.adobe.com/publication/metropolis-procedural-modeling). *ACM Transactions on Graphics*. 30 (2). Retrieved December 27, 2026.
9. Ritchie, D.; Mildenhall, B.; Goodman, N. D.; et al. (2015). ["Controlling Procedural Modeling Programs with Stochastically-Ordered Sequential Monte Carlo"](https://dritchie.github.io/pdf/sosmc.pdf). Stanford University. Retrieved December 27, 2026.
10. Ritchie, D.; Thomas, A.; Hanrahan, P.; et al. (2016). ["Neurally-Guided Procedural Models: Amortized Inference for Procedural Graphics Programs using Neural Networks"](https://proceedings.neurips.cc/paper/2016/hash/40008b9a5380fcacce3976bf7c08af5b-Abstract.html). *Advances in Neural Information Processing Systems*. 29.
11. Wilson, David Bruce (1996). ["Generating Random Spanning Trees More Quickly than the Cover Time"](https://sites.math.rutgers.edu/~zeilberg/akherim/WilsonSpanningTree.pdf). *Proceedings of STOC '96*: 296–303.
12. Propp, James Gary; Wilson, David Bruce (1998). ["How to Get a Perfectly Random Sample from a Generic Markov Chain and Generate a Random Spanning Tree of a Directed Graph"](https://www2.stat.duke.edu/~scs/Projects/Trees/Theory/ProppWilson1998.pdf). *Journal of Algorithms*. 27: 170–217.
13. Duchon, P.; Flajolet, P.; Louchard, G.; et al. (2001). ["Random Sampling from Boltzmann Principles"](https://cs.au.dk/~gerth/alcom-ft/TR/ALCOMFT-TR-01-189.html). Technical report ALCOMFT-TR-01-189. Retrieved December 27, 2026.
14. Flajolet, P.; Fusy, É.; Pivoteau, C. (2007). ["Boltzmann Sampling of Unlabelled Structures"](https://core.ac.uk/download/48335108.pdf). *Workshop on Analytic Algorithmics and Combinatorics*: 201–211.
15. Kulesza, Alex; Taskar, Ben (2012). ["Determinantal point processes for machine learning"](https://ar5iv.labs.arxiv.org/html/1207.6083). Authors' version. Retrieved December 27, 2026.
16. Kulesza, Alex; Taskar, Ben. ["Determinantal Point Processes for Machine Learning"](https://nowpublishers.com/article/Details/MAL-044). *Foundations and Trends in Machine Learning*. Now Publishers. Retrieved December 27, 2026.
