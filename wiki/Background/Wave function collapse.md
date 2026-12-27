# Wave function collapse

---

**Wave function collapse** (WFC) is a method of procedural generation that builds a tilemap, an image or a 3D level whose every small neighborhood matches the patterns of an example or a set of tile rules. The game developer Maxim Gumin published it in 2016. It works like a constraint solver: each cell of the output starts with every possible tile, the most constrained cell is fixed first, and the choice spreads to the neighbors and removes the tiles that no longer fit. The name comes from quantum mechanics, but the method uses no quantum physics.

The method fails when the spread of choices leaves a cell with no possible tile. Gumin's version restarts from the beginning in that case, and later users added backtracking or saved states. It also has trouble with long, thin structures that span many cells. Games that shipped with it include Caves of Qud, Bad North and Townscaper.

**Contents**

- 1 History
- 2 Algorithm
  - 2.1 Tiled and overlapping models
  - 2.2 Observation and propagation
- 3 Failure and its limits
- 4 Use in games
- 5 See also
- 6 References

## History

Maxim Gumin released WaveFunctionCollapse to the public on September 30, 2016.[1] Before it, he had made SynTex, a texture synthesis tool that did poorly on structured images that are not textures, and ConvChain, which used a Markov chain Monte Carlo method.[1] Gumin's own description of the project names Paul Merrell's 2009 thesis on model synthesis as its main base. Model synthesis takes the adjacency rules of an example 3D model and builds a larger model from them; WFC extends the idea from single tiles to overlapping patterns, so that one image can be the whole input.[2] Gumin also credits the constraint-consistency work of Alan Mackworth and the texture synthesis thesis of Paul Harrison.[2]

The name is loosely taken from quantum mechanics. The values that the algorithm keeps for each cell are ordinary real numbers, so it does no quantum computation.[2] Isaac Karth and Adam M. Smith of the University of California, Santa Cruz, analyzed the method in 2017 as a constraint solver of a known kind, a greedy search with no backtracking, and placed it in the tradition of texture synthesis.[1] Unlike most texture synthesis, it matches patterns exactly instead of by color similarity, so it does not blend colors and keeps the meaning of each tile.[1]

## Algorithm

### Tiled and overlapping models

WFC has two models. In the simple tiled model, the designer gives a list of tiles and the rules for which tiles may sit next to each other.[1] In the overlapping model, the rules come from a sample image instead: the algorithm collects every distinct square of N by N pixels in the sample, usually with N equal to three, and may add their rotations and reflections.[2] The output then contains only patterns that appear in the sample, in roughly the same proportions.[2]

Before it starts, the algorithm builds a table of which pairs of patterns may overlap at each offset. Karth and Smith call this table the index, and for N equal to three there are 36 offsets to check.[1] With a sample of a red maze and N equal to two, the overlapping model finds twelve distinct patterns.[1]

### Observation and propagation

At the start, every cell of the output can still hold every pattern. In the observation step, the algorithm picks the cell with the lowest nonzero entropy, which is the cell with the fewest and least even choices left, and fixes it to one pattern, chosen at random with weights from the pattern's frequency in the sample.[1] In the propagation step, it removes from the neighboring cells every pattern that no longer fits, and continues outward like a flood fill until nothing changes.[1] The two steps repeat until every cell holds one pattern.[2]

Karth and Smith showed that picking the lowest-entropy cell is the same as the minimum remaining values heuristic of constraint solving, which picks the most constrained variable first, and that propagation enforces arc consistency in the manner of the AC-3 algorithm.[1] Gumin wrote that the heuristic removes directional bias from the result, and that it suits irregular grids and problems in which some cells are fixed in advance.[2] In tests with an answer-set solver, Karth and Smith found that constraint propagation did more for success than the entropy heuristic: with the heuristics turned off, the solver met no conflicts on three of their sample scenarios.[1]

## Failure and its limits

If propagation leaves some cell with no possible pattern, the run has reached a contradiction and cannot go on.[2] Gumin's implementation has no local backtracking; it restarts the whole output in that case. Oskar Stålberg later added backtracking and a repair method.[1] Deciding whether a sample allows any valid output at all is NP-hard, so no fast method succeeds every time, but Gumin reports that contradictions are rare in practice.[2] Global rules make them common. When Karth and Smith required every pattern of the sample to appear somewhere in the output, one scenario met hundreds of conflicts; restarts could not solve it within a minute, while backtracking solved it quickly.[1]

Stålberg has said that WFC is bad at long, thin structures. In Townscaper this shows as steel supports that are not properly joined to anything.[3] Larger maps take longer to generate, and a change on a large connected structure makes its decoration slow to update.[3] In Bad North, some levels still occasionally failed or loaded slowly.[3]

## Use in games

The first game to use WFC for its levels was Proc Skater 2016, made at ProcJam 2016 by Joseph Parker, Ryan Jones and Oscar Morante, which generated skate parks.[1] Gumin's list of projects that use the method includes Bad North, Caves of Qud, Dead Static Drive, Townscaper and The Matrix Awakens.[2]

Caves of Qud, by Freehold Games, builds its ruins in several passes. In a GDC 2019 talk, Brian Bucklew described how early passes lay out the coarse architecture, middle passes fill in details with WFC, and late passes ensure that the level is connected and place its inhabitants.[4] Karth and Smith also describe its system as a series of WFC passes with templates applied one after another.[1]

Bad North built its islands before play from more than 300 hand-made tiles, with adjacency rules taken from the edges of the tiles.[3] Hard and soft constraints and a test of whether units can move through the island kept the islands playable, and areas that could not be reached got forests instead of houses. When an island could not meet its constraints, the generator went back to a state that it had saved after placing the first constraints and tried again.[3]

Townscaper runs WFC in real time on an irregular grid, made by splitting a hexagonal grid into quadrilaterals and moving some of the points. WFC chooses which building pieces may fill each cell for the shape that the player has built, and a second stage decorates the cell. Stålberg gives each piece a priority, and garden pieces have a very high one.[3] When the player adds or removes a block, the cells nearby are solved again, and Stålberg has said that in Townscaper the solver is allowed to fail without a visible error.[3]

## See also

- [[Seeded randomness|Background/Seeded randomness]]
- [[Depression filling|Background/Depression filling]]
- [[Pathfinding and steering|Background/Pathfinding and steering]]
- [[Constraint-based generation|Background/Constraint-based generation]]
- [[Generation in any order|Background/Generation in any order]]

## References

1. Karth, I.; Smith, A. M. (2017). ["WaveFunctionCollapse is Constraint Solving in the Wild"](https://doi.org/10.1145/3102071.3110566). *Proceedings of the 12th International Conference on the Foundations of Digital Games (FDG '17)*. doi:10.1145/3102071.3110566.
2. Gumin, Maxim. ["WaveFunctionCollapse"](https://github.com/mxgmn/WaveFunctionCollapse). *GitHub*. Retrieved December 15, 2026.
3. Thompson, Tommy (April 6, 2022). ["How Townscaper Works: A Story Four Games in the Making"](https://www.gamedeveloper.com/game-platforms/how-townscaper-works-a-story-four-games-in-the-making). *Game Developer*. Retrieved December 15, 2026.
4. Bucklew, Brian (2019). ["Math for Game Developers: Tile-Based Map Generation using Wave Function Collapse in 'Caves of Qud'"](https://gdcvault.com/play/1025913/Math-for-Game-Developers-Tile). *GDC Vault*. Retrieved December 15, 2026.
