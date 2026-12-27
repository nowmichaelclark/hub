# Grammars and rewriting

---

In procedural generation, **grammars and rewriting** are methods that grow a result by replacing parts of it. A rule names a pattern and what takes its place, and the program applies rules again and again, from a simple start to a detailed end. The parts can be letters in a string, cells in a grid, shapes, or nodes and edges of a graph. The same idea makes plants, building fronts, dungeons and the order of quests.

Rewriting suits results that have structure at several scales, because each rule can add detail inside what an earlier rule made. Its weak side is control. The effect of one rule on the finished result is hard to foresee, the order in which rules run can change the outcome, and the general question of whether the order matters cannot be decided by a program. Newer work lets a program learn the rules from an example, steers the rules toward a goal, or makes grammars that can be tuned with gradients.

**Contents**

- 1 Rules and their targets
- 2 Shape and split grammars
- 3 Graph grammars
- 4 Rewriting on a grid
- 5 Rules from examples
- 6 Order and repeatability
- 7 Control
- 8 See also
- 9 References

## Rules and their targets

A grammar has a start, a set of rules and usually a set of finished symbols that no rule replaces. String grammars came first, and their best-known use in graphics, the L-system for plants, is described in [[Procedural plants|Background/Procedural plants]]. Text grammars fill sentence templates in the same way ([[Generated names and text|Background/Generated names and text]]). The sections below cover rules that act on shapes, graphs and grids.

## Shape and split grammars

George Stiny and James Gips introduced shape grammars in a paper dated 1972, in which rules act on drawn shapes. Terry Knight, writing about their later history, points out that shapes in such a grammar have no fixed parts. Elements that overlap or coincide fuse, and a rule may then find a new shape that no rule put there. Knight adds that such shapes are harder to handle on a computer than by hand.[1]

Peter Wonka and others used a narrower kind, split grammars. A rule may only cut a shape into parts that fill it, or swap one basic shape for another inside the same volume. A second small grammar spreads design choices over the building in an orderly way, so that some floors can differ, such as shops on the first floor. Their example had about 250 rules and 40 attributes, built in about two weeks, and made a building in one to three seconds on a processor of the time.[2] CGA shape, presented by Pascal Müller and others in 2006, added rules that react to neighbors, and its authors used it to rebuild Pompeii.[3] A successor of 2015, CGA++ by Michael Schwarz and Müller, lets rules look at and change several shapes together.[4]

## Graph grammars

A graph rule finds a small pattern of nodes and edges and replaces it with another. Games use graphs for the order of tasks and for the links between rooms, as in the mission grammars of Joris Dormans, described in [[2D level generation|Background/2D level generation]].

Dormans built the game Unexplored, released in 2017, on cycles. A level starts as a loop with two ways between start and goal, and rules give the ways different characters: one short and dangerous, one long and safe, or one locked with the key on the other. More loops are put inside the first. The structure is then drawn on a very coarse tile map, and several passes raise the resolution.[5]

For the world maps of Unexplored 2, Dormans grew the land on a graph of 80 [[Voronoi cells|Background/Voronoi diagrams]]. Rules place an ocean, a range of mountains across the direct route, rivers that start at the sea and grow inland along the borders of regions, and sites that tempt the player off the way. The aim was a map with many choices for play and not a realistic geography. A finer graph of about 1,200 cells is laid over the result for drawing.[6]

Other games keep the graph by hand and generate what fills it. In Dead Cells, designers draw a graph for each area that sets its length and special rooms, and the program tries handmade rooms at random until one fits each node.[7]

## Rewriting on a grid

MarkovJunior, by Maxim Gumin, the author of [[wave function collapse|Background/Wave function collapse]], is a language in which rules replace small patterns of colored cells. A rule such as `RBB=GGR` turns a row of red, black, black into green, green, red.[8] A rule can be applied to one random match at a time, or to as many matches as fit without a conflict. Rules are arranged in nodes. A sequence node runs its children one after another. A Markov node always applies the first child that has a match, so an earlier rule gets its chance again whenever a later one has made room for it. Short programs of this kind make mazes, dungeons and buildings.[8]

The language can also work backward from a wish. The user fixes some cells of the final picture, and the interpreter runs only toward results that contain them, with a setting for how strictly it follows.[8]

## Rules from examples

Writing rules is slow, so several authors let a program find them. Paul Merrell presented a method in 2023 that takes one example shape and derives a graph grammar for shapes that look like it in every small neighborhood. It uses no tiles and is not bound to a grid.[9] The code is written in C++ under the MIT license and is used as a plugin in Unity, Unreal Engine and Godot.[10] A United States patent of October 7, 2025, on deriving graph grammars from an example shape names Merrell as inventor.[11] In a companion text Merrell leaves one case for later research: wireframe objects in three dimensions that have no surfaces and contain loops.[12]

Mehmet Kayra Oguz and Alexander Dockhorn used genetic programming in 2024 to learn MarkovJunior programs from one picture or level. They write that a good grammar is not guaranteed in every run. Some runs made visible errors, such as stacked pipes in a Mario level, and starting the training again often removed them.[13] Michael Sun and others took a different road in 2025. Their program looks for graph rules that give a short description of a data set, and adds rules one by one by how much each shortens it. On neural network designs, statistical networks and electronic circuits, one of its two versions made only valid results. The other reached 92 percent on the circuits.[14]

## Order and repeatability

A rewriting system is confluent if the order of the steps does not matter, so that any two ways of working from the same start can still meet in the same end. If such a system also always ends, every order of the steps gives the same result, and the program never has to go back and try another. Detlef Plump writes that no program can decide for every system of graph rules that always ends whether it has the property. He gives a class of systems for which it can be decided.[15]

Most generators are not confluent and do not need to be, but then the result depends on the order of matches as well as on the random numbers. A generator that must give the same world from the same seed has to fix the order in which matches are listed, for instance by position, and not take it from a container whose order can change. [[Seeded randomness|Background/Seeded randomness]] covers the random part.

## Control

Jerry Talton and others treated a grammar as a space to search. Their method of 2011 takes a grammar and a goal, such as a geometric shape, and searches among the possible results of the grammar for one that meets the goal well. They showed trees, cities, buildings and Mondrian paintings.[16] [[Sampling in procedural generation|Background/Sampling in procedural generation]] describes this and faster versions.

Milin Kodnongbua and others asked in 2025 what makes a shape grammar easy to tune with gradients, the method that trains neural networks. They name four traits as guidelines: every rule can be undone, a rule changes the picture almost without a jump, small regions can be adjusted alone, and a broken result can be repaired. In one comparison on trees, a random search of the older kind reached an image match of 15.3 decibels in 219 minutes. Their method reached 20.0 in 19 minutes with the same grammar, and 31.3 in 99 minutes with extra rules that follow the guidelines. The tests were in two dimensions, and grammars in three are left for later.[17]

A [[constraint solver|Background/Constraint-based generation]] can also choose the rules. In a method by Seth Cooper and Mahsa Bazzaz from 2025, every level comes with a play-through that finishes it. The median time was 2.8 seconds for a small example and almost ten minutes for the largest one.[18]

## See also

- [[Procedural generation|Background/Procedural generation]]
- [[Algorithmic composition|Background/Algorithmic composition]]
- [[Procedural plants|Background/Procedural plants]]
- [[Layered world generation|Background/Layered world generation]]
- [[Aperiodic tilings|Background/Aperiodic tilings]]

## References

1. Knight, Terry (2015). ["Shapes and Other Things"](https://doi.org/10.1007/s00004-015-0267-3). *Nexus Network Journal*. 17 (3): 963–980. doi:10.1007/s00004-015-0267-3.
2. Wonka, P.; Wimmer, M.; Sillion, F.; et al. ["Instant Architecture"](https://www.cg.tuwien.ac.at/research/vr/instantarchitecture/instant_architecture.pdf). TU Wien. Retrieved December 27, 2026.
3. Müller, P.; Wonka, P.; Haegler, S.; et al. (2006). ["Procedural modeling of buildings"](https://history.siggraph.org/?p=113547). *ACM SIGGRAPH History Archives*. Retrieved December 27, 2026.
4. Schwarz; Müller (2015). ["Advanced procedural modeling of architecture"](https://history.siggraph.org/?p=112748). *ACM SIGGRAPH History Archives*. Retrieved December 27, 2026.
5. Thompson, Tommy (January 28, 2021). ["Unexplored's Secret: 'Cyclic Dungeon Generation'"](https://gamedeveloper.com/design/unexplored-s-secret-cyclic-dungeon-generation-). *Game Developer*. Retrieved December 27, 2026.
6. Dormans, Joris (July 5, 2019). ["Generating World Maps for Unexplored 2"](https://gamedeveloper.com/design/generating-world-maps-for-unexplored-2). *Game Developer*. Retrieved December 27, 2026.
7. Benard, Sebastien (March 29, 2017). ["Building the Level Design of a procedurally generated Metroidvania: a hybrid approach"](https://www.gamedeveloper.com/design/building-the-level-design-of-a-procedurally-generated-metroidvania-a-hybrid-approach-). *Game Developer*. Retrieved December 27, 2026.
8. Gumin, Maxim. ["MarkovJunior"](https://github.com/mxgmn/MarkovJunior). *GitHub*. Retrieved December 27, 2026.
9. Merrell, Paul (2023). ["Example-Based Procedural Modeling Using Graph Grammars"](https://paulmerrell.org/grammar/). Retrieved December 27, 2026.
10. Merrell, Paul. ["Procedural-Modeling-Using-Graph-Grammars"](https://github.com/merrell42/Procedural-Modeling-Using-Graph-Grammars). *GitHub*. Retrieved December 27, 2026.
11. ["Automatically generating graph grammars from shapes"](https://patentsgazette.uspto.gov/week40/OG/html/1539-1/US12437478-20251007.html). US 12,437,478 B2. *Official Gazette for Patents*. United States Patent and Trademark Office. October 7, 2025. Retrieved December 27, 2026.
12. Merrell, Paul (2023). ["Technical Companion to Example-Based Procedural Modeling Using Graph Grammars"](https://ar5iv.labs.arxiv.org/html/2309.00275). Preprint by the author. Retrieved December 27, 2026.
13. Oguz, Mehmet Kayra; Dockhorn, Alexander (2024). ["Markov Senior: Learning Markov Junior Grammars to Generate User-specified Content"](https://arxiv.org/html/2408.05959v1). Preprint of a paper of the 2024 IEEE Conference on Games. Retrieved December 27, 2026.
14. Sun, M.; Foo, O.; Liu, G.; et al. (2025). ["Directed Graph Grammars for Sequence-based Learning"](https://arxiv.org/pdf/2505.22949v1). *Proceedings of the 42nd International Conference on Machine Learning*. 267. Retrieved December 27, 2026.
15. Plump, Detlef (2010). ["Checking Graph-Transformation Systems for Confluence"](https://eprints.whiterose.ac.uk/195071/1/Plump.ECEASST.10.pdf). *Electronic Communications of the EASST*. 26. doi:10.14279/tuj.eceasst.26.367.347.
16. Talton, J.; Lou, Y.; Lesser, S.; et al. (2011). ["Metropolis Procedural Modeling"](https://research.adobe.com/publication/metropolis-procedural-modeling). *ACM Transactions on Graphics*. 30 (2). Retrieved December 27, 2026.
17. Kodnongbua, M.; Zhang, Z. J.; Sharp, N.; et al. (2025). ["Design for Descent: What Makes a Shape Grammar Easy to Optimize?"](https://www.computationaldesign.group/assets/papers/SIGA-2025-D4Descent.pdf). *SIGGRAPH Asia 2025 Conference Papers*. doi:10.1145/3757377.3764004.
18. Cooper, S.; Bazzaz, M. (2025). ["A Constraint-Based Graph Grammar Approach Unifying Level and Playthrough Generation"](https://ceur-ws.org/Vol-4090/short5.pdf). *Joint AIIDE Workshop on Experimental AI in Games and Intelligent Narrative Technologies*. CEUR Workshop Proceedings. Retrieved December 27, 2026.
