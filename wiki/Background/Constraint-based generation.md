# Constraint-based generation

---

**Constraint-based generation** is a family of methods in procedural generation in which a designer states what a valid result looks like, and a general program, called a solver, searches for results that obey the statement. The designer writes rules such as "every room can be reached" or "these two tiles never touch", and does not write the steps that build a level. The best-known relative is wave function collapse, which handles only rules between neighboring tiles. Stronger solvers, such as those for answer set programming and Boolean satisfiability, can also hold rules about the whole level, for example that it can be finished.

The strength of the approach is the guarantee: what comes out obeys every stated rule. The price is time that is hard to predict, because the general problem is hard, and a result that says nothing about rules that nobody wrote. Mathematics also sets limits. No program can decide for every set of tiles whether it can fill the plane, and some patterns can never be made piece by piece from local information.

**Contents**

- 1 Principle
- 2 Answer set programming
- 3 Satisfiability solvers
- 4 Guarantees about play
- 5 Statistics under constraints
- 6 Large and endless maps
- 7 Limits from theory
- 8 Cost and repeatability
- 9 See also
- 10 References

## Principle

Adam Smith and Michael Mateas of the University of California, Santa Cruz, described the approach as modeling a design space. Two jobs are mixed in an ordinary generator: the choice of which results are wanted, and the procedure that makes them. When only the procedure exists, the set of possible results is hidden inside it.[1] In the declarative approach the designer describes the set itself and leaves the search to an existing solver. Rules cut unwanted results away during the search instead of after it. The authors compare the work to sculpting: look at samples, find a fault, add a rule that forbids it, and look again.[1]

This differs from a constructive generator, which builds a level in one pass, and from generate-and-test, which makes whole candidates and throws the bad ones away.[2]

## Answer set programming

Answer set programming (ASP) is a form of logic programming in which rules and facts are written in a language similar to Prolog, and a solver such as clingo finds the sets of facts that satisfy them.[3] Mark Nelson and Adam Smith describe a two-step pattern for generators. A choice rule opens a wide space, such as "between five and ten tiles hold walls". Integrity constraints then forbid parts of it, such as "no wall in this corner".[3] To make sure that a level can be finished, the program also guesses a reference solution, a full path of a player through the level, and requires that it works.[3]

Smith and Mateas used ASP for mazes, for maps of the strategy game Warzone 2100 and for rules of small games. Their generator of color mazes had 49 lines and made one maze of six by six cells with a solution of 20 to 35 steps in about 250 milliseconds, with drawing included, on a desktop processor of that time.[1] Smith and others then used it for the puzzle game Refraction, where pieces bend and split laser beams on a grid of ten by ten. One solver run laid out a puzzle in about 0.7 seconds, and most of that time went into preparing the rules. A search program written by hand was about as fast at this. For the task of solving puzzles, the program written by hand did not finish within an hour, while the solver needed about 0.7 seconds. The times are averages for one example puzzle.[4]

ASP works on finite sets of discrete choices. Smith and Mateas name properties that need floating-point arithmetic, running a program or a person's judgment as poor fits.[1]

## Satisfiability solvers

A Boolean satisfiability (SAT) solver takes a formula of true-or-false variables and looks for values that make it true. Seth Cooper's generator Sturgeon, at Northeastern University, turns tile rules into constraint problems,[5] which a SAT solver can solve. It learns which small patterns of tiles occur in example levels and allows only those, and it adds rules about the player's path.[6]

The choice of pattern decides the cost. Mahsa Bazzaz and Cooper made pieces of Super Mario Bros. levels, 20 by 14 tiles, with three templates of different strictness. The loosest template needed about one second of solving for each level on average. The strictest needed 150 seconds, and 21 of its 200 attempts ran out of time after 15 minutes.[5]

In 2025 Cooper and Bazzaz wrote the building of a level and the playing of it as one grammar over a graph, and let the solver find both together, so that a finished level comes with a play-through. A small example of locks and keys took a median of 2.8 seconds. A larger one, with up to 45 nodes, took a median of almost ten minutes, and the authors write that adding the play-through made generation about a hundred times slower on average.[7]

## Guarantees about play

A path from start to goal does not make a level safe. A softlock is a state in which the player has neither won nor lost and can make no more progress. Cooper and Bazzaz generated levels without softlocks by requiring that every place the player can reach, apart from deadly ones, also has a way to the goal.[6] In two games with levels of 10 by 10 tiles this took a median of 0.5 and 1.4 seconds, and 7.4 seconds for a Mario level of 10 by 29. The authors put it at roughly three to five times longer on average than asking for one path only. Their rules cover the player's movement and leave out objects that open new areas.[6]

A stronger statement is that every possible way of playing has some property, for example that no player can skip a part. Nelson and Smith show that ASP can express this too. Such questions belong to a class of problems that is thought to be harder still than ordinary constraint problems.[3]

## Statistics under constraints

A solver answers whether a result is allowed and has no notion of how common a feature should be. Jediah Katz, Bahar Bateni and Adam Smith pointed out that designers often want results that look typical, not the best result.[8] Their method, called You-Only-Randomize-Once, rolls all random numbers before the solver starts. The numbers fix an order in which the solver will try the tiles of each cell, so that common tiles tend to come first. In one test with black and white tiles on 20 by 20 cells, the share of each came within one percent of the share in the example. The code of the solver needs no change, but each of the four solvers tested needed its own settings, and one of them, Clasp, gave clearly different results on a map in the style of The Legend of Zelda.[8] Solving such a map could take from a few seconds to several minutes, depending on the solver and the seed.[8]

## Large and endless maps

Solving a whole map at once gets harder as the map grows. Paul Merrell, who created model synthesis, an earlier and very similar method, compared it with wave function collapse in 2021. On one texture of 100 by 100 cells, wave function collapse succeeded in 0.2 percent of its runs. On another it succeeded in 46 percent, and on two it never did, nor on most of the larger ones.[9] Model synthesis changes the map in small blocks instead of all at once, and Merrell reports that it almost always succeeds. On the first texture it needed 3.7 seconds on average, against 116 for wave function collapse.[9]

A program published by an author under the name Zzyv Zzyzek in 2024, Punch Out Model Synthesis, also works in blocks and, unlike block-wise model synthesis, does not need a finished map to start from. When a block fails, it erases a part of the finished neighborhood and tries again. The largest map that the author shows has 256 by 256 cells and draws on 3,031 kinds of tile. The method depends on how far one tile's choice reaches. It has limited success where a rule links distant places, and some tile sets needed a chosen order of blocks.[10]

Yuhe Nie and others proposed another way in a 2023 preprint: choose the tiles so that failure cannot happen. If the tile set has a piece for every pair of edges that finished neighbors can ask for, blocks can be filled in a diagonal order and never have to be undone, which allows an endless map whose finished parts never change.[11] Their test with four kinds of edge used 28 tiles, and the authors report about 50,000 tiles within ten seconds. The proof covers tile sets on a flat grid that a designer makes with this property. Tile sets that are read out of an example image do not have it so far.[11]

Tiles need not all have one size. Rolf Piepenbrink and Rafael Bidarra of Delft University of Technology presented a version of wave function collapse in 2025 whose pieces cover several cells, like the pieces of Lego or Tetris.[12]

## Limits from theory

The question of whether a set of square tiles with colored edges can fill the plane is called the domino problem. Hao Wang asked it in 1961, and his student Robert Berger proved in 1964 that no program can answer it for every tile set.[13] His proof used a tile set that fills the plane but never in a repeating way. Emmanuel Jeandel and Michael Rao showed by computer search that the smallest such set has 11 tiles, and that ten are too few.[13] For generators this means that a tile set can look harmless and still have no valid large map, or have valid maps that no simple repetition finds.

A second question is whether each cell can be decided from information nearby, which an endless world needs. Sebastian Brandt and others studied rules of this kind on square grids that wrap around at the edges, for methods without random choices. Problems fall into three groups: some need almost no information from other cells, some need a distance that grows extremely slowly with the size of the grid, and some need to know the whole grid. Coloring the cells so that neighbors differ is in the second group with four colors and in the third with three.[14] One extra color changes a task that must be solved all at once into one that can be solved locally. It is also impossible to write a program that tells for every such rule whether it is in the second or the third group.[14]

Mathieu Hoyrup and Tom Favereau asked in 2025 which tilings can be made in a local way, and gave two definitions of it.[15] Under both, a cell reads only a limited number of input symbols, such as random bits.[16] In the preprint of the paper, one set of tiles passes with a simple trick: random bits sit at the corners of the grid, a line is drawn wherever the two ends of an edge differ, and every cell then fits its neighbors with no search at all. Coverings of the plane by dominoes fail under the stricter of the two definitions. The authors expect the same for the other one and have not proved it.[16]

## Cost and repeatability

Solver time varies strongly with the choice of patterns,[5] and with the solver and the seed.[8] The only firm limit on the worst case grows exponentially with the size of the problem, though Smith and others found this of little interest for realistic problems.[4] The reported times above run from a quarter of a second to several minutes for small levels. Generation during play therefore needs small problems, loose rules, a time limit with something to fall back on, or a tile set that cannot fail.

In the method of Katz and others all randomness is placed before the search, so the result depends on that one roll and on the solver.[8]

## See also

- [[Wave function collapse|Background/Wave function collapse]]
- [[2D level generation|Background/2D level generation]]
- [[Checking generated worlds|Background/Checking generated worlds]]
- [[Layered world generation|Background/Layered world generation]]
- [[Tilemaps and autotiling|Background/Tilemaps and autotiling]]
- [[Aperiodic tilings|Background/Aperiodic tilings]]

## References

1. Smith, A. M.; Mateas, M. (2011). ["Answer Set Programming for Procedural Content Generation: A Design Space Approach"](https://course.khoury.northeastern.edu/cs5150f14/readings/smith_asp4pcg.pdf). *IEEE Transactions on Computational Intelligence and AI in Games*. 3 (3): 187–200. doi:10.1109/TCIAIG.2011.2158545.
2. Togelius, J.; Yannakakis, G. N.; Stanley, K. O.; et al. (2011). ["Search-Based Procedural Content Generation: A Taxonomy and Survey"](https://course.khoury.northeastern.edu/cs5150f13/readings/togelius_sbpcg.pdf). *IEEE Transactions on Computational Intelligence and AI in Games*. 3 (3): 172–186. doi:10.1109/TCIAIG.2011.2148116.
3. Nelson, Mark J.; Smith, Adam M. ["ASP with applications to mazes and levels"](https://www.pcgbook.com/chapter08.pdf). In *Procedural Content Generation in Games*. Retrieved December 27, 2026.
4. Smith, A. M.; Andersen, E.; Mateas, M.; et al. (2012). ["A Case Study of Expressively Constrainable Level Design Automation Tools for a Puzzle Game"](https://homes.cs.washington.edu/~zoran/answer-set-level-design.pdf). *FDG '12*. Retrieved December 27, 2026.
5. Bazzaz, M.; Cooper, S. (2025). ["Level Generation with Constrained Expressive Range"](https://doi.org/10.1145/3723498.3723845). *FDG '25*. doi:10.1145/3723498.3723845.
6. Cooper, S.; Bazzaz, M. (2025). ["Stuck in the Middle: Generating Levels without (or with) Softlocks"](https://www.pcgworkshop.com/archive/cooper2025softlocks.pdf). *FDG '25*. doi:10.1145/3723498.3723844.
7. Cooper, S.; Bazzaz, M. (2025). ["A Constraint-Based Graph Grammar Approach Unifying Level and Playthrough Generation"](https://ceur-ws.org/Vol-4090/short5.pdf). *Joint AIIDE Workshop on Experimental AI in Games and Intelligent Narrative Technologies*. CEUR Workshop Proceedings. Retrieved December 27, 2026.
8. Katz, J.; Bateni, B.; Smith, A. M. (2024). ["You-Only-Randomize-Once: Shaping Statistical Properties in Constraint-based PCG"](https://doi.org/10.1145/3649921.3649995). *FDG 2024*. doi:10.1145/3649921.3649995.
9. Merrell, Paul (July 28, 2021). ["Comparing Model Synthesis and Wave Function Collapse"](https://paulmerrell.org/wp-content/uploads/2021/07/comparison.pdf). Retrieved December 27, 2026.
10. Zzyzek, Zzyv (2024). ["Punch Out Model Synthesis: A Stochastic Algorithm for Constraint Based Tiling Generation"](https://ceur-ws.org/Vol-3926/paper5.pdf). *11th Experimental Artificial Intelligence in Games Workshop*. CEUR Workshop Proceedings. Retrieved December 27, 2026.
11. Nie, Y.; Zheng, S.; Zhuang, Z.; et al. (2023). ["Extend Wave Function Collapse Algorithm to Large-Scale Content Generation"](https://arxiv.org/pdf/2308.07307). Preprint, not peer reviewed in the version read. Retrieved December 27, 2026.
12. Piepenbrink, R.; Bidarra, R. (2025). ["Non-Uniform Tile Wave Function Collapse"](https://repository.tudelft.nl/record/uuid:d82fa984-8b7b-4f00-a012-af496f48b46f). *2025 IEEE Conference on Games*. doi:10.1109/CoG64752.2025.11114084.
13. Jeandel, Emmanuel; Rao, Michael (2019). ["An aperiodic set of 11 Wang tiles"](https://arxiv.org/pdf/1506.06492). Authors' manuscript. Retrieved December 27, 2026.
14. Brandt, S.; Hirvonen, J.; Korhonen, J. H.; et al. (2017). ["LCL problems on grids"](https://doi.org/10.1145/3087801.3087833). *PODC 2017*: 101–110. doi:10.1145/3087801.3087833.
15. Hoyrup, M.; Favereau, T. (2025). ["Local generation of tilings"](https://doi.org/10.1017/etds.2025.10193). *Ergodic Theory and Dynamical Systems*. 45 (11): 3377–3418. doi:10.1017/etds.2025.10193.
16. Favereau, Tom; Hoyrup, Mathieu (2024). ["Local generation of tilings"](https://arxiv.org/pdf/2411.08697). Preprint of the paper above. Retrieved December 27, 2026.
