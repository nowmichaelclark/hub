# Generated puzzles

---

**Generated puzzles** are logic problems and puzzle levels that a program makes, from Sudoku grids to levels where boxes are pushed onto marks. They are harder to generate than caves or forests, because one wrong tile can make a puzzle impossible, and one tile too few can open a shortcut that makes it trivial.

Two facts have shaped the work. A puzzle that is built backward from its solved state can be solved by construction, so solvability is the easy part. What makes a puzzle hard or pleasant for a person is only partly captured by numbers. The length of the solution says little, and measures that imitate how a person thinks say more.

**Contents**

- 1 Making it solvable
- 2 Ruling out shortcuts
- 3 Trying everything
- 4 Measuring difficulty
- 5 Order of the puzzles
- 6 Learned generators
- 7 Generated rules
- 8 See also
- 9 References

A survey of 2020 by Barbara De Kegel and Mads Haahr covers 32 methods for eleven kinds of puzzle. Most of the work is about pure puzzle games and not about puzzles inside other games.[1]

## Making it solvable

A generator can start from the solved state and play the game backward. Every state that it reaches can be solved by playing the same moves forward. Damaris Bento, Andre Pereira and Levi Lelis used this for the box puzzle Sokoban in given mazes, with a search that prefers states where boxes hinder each other.[2] Their goal was puzzles that are hard for a solver program. On 90 known mazes the program solved about as many of the puzzles of one version of the generator as of those made by people.[2]

The reverse game need not be written by hand. Hazel Noteboom, Kaylah Nair and Seth Cooper turned small games around automatically in 2025: the order of the rules is reversed, and the two sides of each rule are swapped. For Sokoban this gave 820 boards from solved ones, with solutions of 26 steps on average, against 315 found by going forward. In all four small games that they tried, every board could be solved. The authors call this evidence and not a proof.[3]

## Ruling out shortcuts

A puzzle that is meant to teach an idea fails if it can be solved without the idea. Adam Smith, Eric Butler and Zoran Popović wrote this as a rule for a [[solver|Background/Constraint-based generation]]: there is a solution, and every solution uses the idea. The statement covers all ways of playing at once, and so it is harder than an ordinary search. For their game Refraction, a puzzle with this guarantee took 7 seconds for a simple idea and up to two and a half minutes for a hard one, on a laptop of 2011. The study had no players.[4]

A single solution is a stronger demand. Nathan Sturtevant looked through all placements of certain marks on small boards in the style of The Witness and kept those with the fewest solutions. Of 82.6 million puzzles on a board of 4 by 4, checked in 16 minutes, the best had one solution.[5]

## Trying everything

Small puzzles allow a plain method: make all of them, measure each, and keep the best. Sturtevant and others applied it to single changes in finished levels of the game Snakebird in 2020. A program tried each change of one tile and solved the level again. One such change raised the shortest solution from 27 moves to 58. In a study with 58 people and four pairs of levels, the changed levels were rated more frustrating, more challenging and more interesting, and were picked as the better level 65 percent of the time.[6] No difference was found for fun.[6]

The method works as a tool for a designer. In 2024 Yazeed Mahmoud and Sturtevant designed a puzzle with pieces on a hexagon by asking such searches one question at a time, for example which pattern of bumps on the pieces leaves many puzzles with a single solution. A clever use of symmetry cut one question from 8.6 trillion cases to 4.1 million.[7]

## Measuring difficulty

Petr Jarušek and Radek Pelánek compared measures with 785 hours of play by about 294 people on 35 Sokoban puzzles, each with four boxes. The typical solving time ran from one minute to nearly an hour.[8]

*Agreement of measures with the solving time of people, as a rank correlation, where 1 is perfect.[8]*

| Measure | Agreement |
|---|---|
| Number of states of the puzzle | about 0 |
| Length of the shortest solution | 0.47 |
| Moves that lead away from the goal | 0.69 |
| How well the puzzle splits into separate parts | 0.82 |

A puzzle is easier when its parts can be solved one at a time. Junwen Shen and Sturtevant measured how much a player has to find out, given the simple conclusions that the player can draw. For 104 puzzles in the style of The Witness, the best version agreed with the votes of a fan site at 0.57. The authors take the votes as a rough sign of difficulty only.[9]

## Order of the puzzles

Players learn from one puzzle for the next. Eric Butler and others made a program in 2015 that orders levels by the ideas that their solutions need, so that ideas are first met alone and then together. In a test with 2,377 players of a mathematics game, the automatic order did about as well as that of an expert, by one measure of how long people kept playing, after some rounds of adjustment.[10] [[Teaching without words|Background/Teaching without words]] covers the same goal in hand-made levels.

## Learned generators

A network trained on many puzzles can make new ones, though without a guarantee. A preprint of August 2026 trained a small one with 4.9 million parameters on 450,000 Sokoban puzzles. It learned only to fill in hidden tiles, and 77 percent of its puzzles could be solved. Most of the rest needed one wall less.[11] Language models on the same game are described in [[Machine learning for game levels|Background/Machine learning for game levels]].

## Generated rules

A program can also look for new games. GAVEL, by Graham Todd and others in 2024, changes the rules of board games with a language model trained on a library of 574 games, tests each new game by letting programs play it, and keeps a map of good ones that differ. In one run, 62 of its games were of a kind that the library does not have, and 29 of those passed the basic tests. Experts who tried the games found a few that were promising. The authors note that many generated rules never matter in play, and that their scores are far from proof that a game is interesting.[12]

## See also

- [[Constraint-based generation|Background/Constraint-based generation]]
- [[Teaching without words|Background/Teaching without words]]
- [[Difficulty and flow in games|Background/Difficulty and flow in games]]
- [[Quality diversity search|Background/Quality diversity search]]

## References

1. De Kegel, Barbara; Haahr, Mads (2020). ["Procedural Puzzle Generation: A Survey"](https://edepositireland.ie/handle/2262/89972). *IEEE Transactions on Games*. 12 (1): 21–40. doi:10.1109/TG.2019.2917792.
2. Bento, D. S.; Pereira, A. G.; Lelis, L. H. S. (2019). ["Procedural Generation of Initial States of Sokoban"](https://arxiv.org/pdf/1907.02548). Authors' version. Retrieved December 27, 2026.
3. Noteboom, H.; Nair, K.; Cooper, S. (2025). ["Procedural Level Generation via Program Inversion"](https://ceur-ws.org/Vol-4090/short4.pdf). *Joint AIIDE Workshop on Experimental AI in Games and Intelligent Narrative Technologies*.
4. Smith, A. M.; Butler, E.; Popović, Z. (2013). ["Quantifying over Play: Constraining Undesirable Solutions in Puzzle Design"](https://grail.cs.washington.edu/wp-content/uploads/2015/08/smith2013qop.pdf). University of Washington. Retrieved December 27, 2026.
5. Sturtevant, Nathan R. ["Exhaustive generation of puzzles"](https://webdocs.cs.ualberta.ca/~nathanst/papers/puzzles.pdf). University of Alberta. Retrieved December 27, 2026.
6. Sturtevant, N. R.; Decroocq, N.; Tripodi, A.; et al. (2020). ["The Unexpected Consequence of Incremental Design Changes"](https://webdocs.cs.ualberta.ca/~nathanst/papers/sturtevant2020incremental.pdf). AAAI.
7. Mahmoud, Yazeed; Sturtevant, Nathan R. (2024). ["Using EPCG for Designing a Hexagon Tangram Puzzle"](https://webdocs.cs.ualberta.ca/~nathanst/papers/mahmoud24tangram.pdf). AAAI.
8. Jarušek, Petr; Pelánek, Radek (2010). ["Difficulty Rating of Sokoban Puzzle"](https://www.fi.muni.cz/~xpelanek/publications/stairs2010-final.pdf). Masaryk University. Retrieved December 27, 2026.
9. Shen, Junwen; Sturtevant, Nathan R. (2024). ["Generalized Entropy and Solution Information for Measuring Puzzle Difficulty"](https://webdocs.cs.ualberta.ca/~nathanst/papers/shen24information.pdf). AAAI.
10. Butler, E.; Andersen, E.; Smith, A. M.; et al. (2015). ["Automatic Game Progression Design through Analysis of Solution Features"](https://www.microsoft.com/en-us/research/?p=334439). *CHI '15*. Abstract.
11. ["Solvable Sokoban Without a Solver via Diffusion"](https://arxiv.org/pdf/2608.15958) (2026). Preprint. Retrieved December 27, 2026.
12. Todd, G.; Padula, A.; Stephenson, M.; et al. (2024). ["GAVEL: Generating Games Via Evolution and Language Models"](https://arxiv.org/html/2407.09388). *NeurIPS 2024*. Authors' version. Retrieved December 27, 2026.
