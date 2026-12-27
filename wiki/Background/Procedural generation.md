# Procedural generation

---

**Procedural generation** is the making of content by a program that follows rules, instead of by a person who shapes each piece by hand. A short description, often one number called the seed, is unfolded into something large: a landscape, a dungeon, a city, a texture, a tune, a story or a set of test cases. Games are its best-known home, from the dungeons of Rogue and the galaxies of Elite to Minecraft, but film studios, engineers, scientists and the makers of artificial intelligence use the same methods.

The methods fall into a few families. Some build a result directly, with noise, simulation or grammars. Some search, by trying many candidates or by solving a set of rules. Some learn from examples with statistics or neural networks. Each family pays for its strength somewhere: in control, in time, in the work of writing rules or in the risk of broken results. The hard parts that all share are keeping results valid and making them feel different from each other.

**Contents**

- 1 Definition
- 2 History
- 3 Families of methods
  - 3.1 Direct construction
  - 3.2 Search and constraints
  - 3.3 Learning from examples
- 4 Kinds of generator
- 5 Judging results
- 6 Subjects
- 7 Uses
- 8 State of research
- 9 See also
- 10 References

## Definition

Julian Togelius, Georgios Yannakakis, Kenneth Stanley and Cameron Browne defined procedural content generation in 2011 as making game content by algorithm. Content means what affects play, such as terrain, levels, rules and weapons, but not the engine or the behavior of computer-controlled characters.[1] Typically the algorithm expands a compact description into the full thing. When it always gives the same result for the same description, it also works as a form of data compression.[1] The random numbers behind it come from a [[seeded generator|Background/Seeded randomness]].

## History

Rogue, made by Michael Toy and Glenn Wichman in the early 1980s, built its dungeons anew for each game. Text adventures of the time lost their appeal once solved, and the two wanted a game that would not repeat.[2] Elite, from 1984, used generation to save space: rules made the data of its 2,048 star systems, each with one planet.[3] The game ran in about 22 kilobytes of memory, and a report of 2014 names the generator as the way to fit so large a world into so little.[4]

In film, Ken Perlin's noise function came into wide use for giving computer images natural texture. The Academy of Motion Picture Arts and Sciences gave Perlin a Technical Achievement Award for it in 1997.[5] In design, George Stiny and James Gips had described shape grammars, rules that rewrite shapes, in a paper dated 1972 about painting and sculpture.[6]

## Families of methods

### Direct construction

A constructive method makes its result in one pass and takes care not to break it on the way.[1]

- [[Noise|Background/Noise for terrain and placement]] gives smooth random values for ground, clouds and placement. It is fast and needs no neighbors, and by itself it has no structure.
- Simulation imitates the process that shapes the real thing, such as [[erosion|Background/Terrain erosion]] or [[rivers|Background/Procedural rivers and lakes]]. Sometimes a formula gives the end of the process directly ([[Landscape evolution solvers|Background/Landscape evolution solvers]]). The results hang together, at a higher cost.
- [[Grammars and rewriting|Background/Grammars and rewriting]] rules replace a symbol, a shape or a part of a graph with a more detailed one, over and over. [[Plants|Background/Procedural plants]], buildings and [[missions|Background/2D level generation]] are made this way.
- [[Layers|Background/Layered world generation]] run several of these in order, so that later steps can read the earlier ones. [[Generation in any order|Background/Generation in any order]] describes how each part of an endless world can be made on its own.

### Search and constraints

A generate-and-test method makes candidates, checks them and tries again. In search-based generation the check gives a score, and new candidates are made from high-scoring old ones, often with an evolutionary algorithm.[1] The way a result is encoded matters: a small change in the code should make a small change in the result, or the search is no better than chance. A bare random seed fails this test.[1]

[[Constraint-based generation|Background/Constraint-based generation]] describes what a valid result is and gives the search to a solver. [[Wave function collapse|Background/Wave function collapse]] is a light form of it. [[Quality diversity search|Background/Quality diversity search]] looks for many good results that differ, and [[sampling methods|Background/Sampling in procedural generation]] draw results so that good ones are likely.

### Learning from examples

Machine learning takes its rules from existing content. [[Markov chains|Background/Generated names and text]] for names are a simple case. Later work uses neural networks, among them reinforcement learning, in which the generator is trained by a reward, and large language models. A survey of 207 papers from five conference series, 2019 to 2023, counted five groups: search, machine learning, language models, combined methods, and others such as noise and grammars.[7]

[[Machine learning for game levels|Background/Machine learning for game levels]] covers these models. [[Neural cellular automata|Background/Neural cellular automata]] are tiny learned rules, and [[neural world models|Background/Neural world models]] draw a world as it is visited. [[Programs that write generators|Background/Programs that write generators]] use a model to write the code of a generator, and the result is then an ordinary program.

## Kinds of generator

Togelius and his co-authors gave a set of questions that still sort generators.[1]

*Questions that sort generators, after Togelius and others (2011).[1]*

| Question | One end | Other end |
|---|---|---|
| When does it run? | during play; must be fast and predictable | during development; may be slow, a person can choose |
| Is the content needed? | needed to finish; must never be broken | optional; a dud can be ignored |
| How is it controlled? | one random seed | many parameters |
| Same input, same result? | always | not always |
| How is it checked? | correct by construction | made, tested and made again |

## Judging results

A generator has to be judged on many results and not on one. Whether results are valid is the first question ([[Checking generated worlds|Background/Checking generated worlds]]), and whether they differ in a way that people notice is the second ([[Measuring variety|Background/Measuring variety]]). Developers who shipped such games warn against leaning on chance alone. In a collection of interviews from 2018, Tanya X. Short of Kitfox Games said that newcomers fear chaos when they should worry more about bland, samey output. Zabir Hoque of System Era Softworks said that random noise over a whole terrain feels like bland repetition, and described how handmade landmarks broke it up in Astroneer. Justin Ma of Subset Games described how Into the Breach stopped relying on generated maps, because some layouts left the player with no solution, and kept generation for less important details such as forests and sand.[8]

[[Seeded variety that stays good|Background/Seeded variety that stays good]] covers how shipped games choose values, and [[Property-based testing|Background/Property-based testing]] how to test rules over many seeds. Where a person's taste decides, [[Learning taste from choices|Background/Learning taste from choices]] describes how to ask with few questions.

## Subjects

*Pages by what is generated.*

| Subject | Pages |
|---|---|
| Land and water | [[Noise for terrain and placement|Background/Noise for terrain and placement]], [[Terrain erosion|Background/Terrain erosion]], [[River network laws|Background/River network laws]], [[Procedural rivers and lakes|Background/Procedural rivers and lakes]], [[Procedural waterfalls|Background/Procedural waterfalls]] |
| Caves, rock and plants | [[Procedural caves|Background/Procedural caves]], [[Percolation in random fields|Background/Percolation in random fields]], [[Procedural rock formations|Background/Procedural rock formations]], [[Procedural plants|Background/Procedural plants]] |
| Patterns and placement | [[Blue noise and hyperuniformity|Background/Blue noise and hyperuniformity]], [[Reaction-diffusion patterns|Background/Reaction-diffusion patterns]], [[Self-organized ground patterns|Background/Self-organized ground patterns]], [[Aperiodic tilings|Background/Aperiodic tilings]], [[Voronoi diagrams|Background/Voronoi diagrams]] |
| Levels and puzzles | [[2D level generation|Background/2D level generation]], [[Constraint-based generation|Background/Constraint-based generation]], [[Generated puzzles|Background/Generated puzzles]] |
| Music | [[Algorithmic composition|Background/Algorithmic composition]], [[Constrained Markov models in music|Background/Constrained Markov models in music]], [[Structure in generated music|Background/Structure in generated music]], [[Measuring generated music|Background/Measuring generated music]] |
| Sound | [[Procedural sound effects|Background/Procedural sound effects]], [[Physical models with nonlinear parts|Background/Physical models with nonlinear parts]], [[Fitting a synthesizer to a sound|Background/Fitting a synthesizer to a sound]] |
| Movement | [[Procedural animation|Background/Procedural animation]], [[Gaits from oscillators|Background/Gaits from oscillators]], [[Animating a drawn figure by program|Background/Animating a drawn figure by program]] |
| Names and text | [[Generated names and text|Background/Generated names and text]] |
| Endless novelty | [[Open-ended generation|Background/Open-ended generation]] |

## Uses

Outside games, generated cities and forests fill film shots, optimization programs shape parts of spacecraft, biologists grow model nerve cells, and [[generated scenes|Background/Generated worlds for training machines]] train robots and vision systems. [[Uses of procedural generation|Background/Uses of procedural generation]] describes these with their figures.

## State of research

In the survey of 2019 to 2023, almost half the papers were about levels, and Super Mario Bros. was the most common test game. The authors named two gaps: few of the level papers deal with three-dimensional games, and many academic ideas are not followed up in the games industry. Papers with language models rose sharply in 2023, to 13, plus two that combined them with other methods.[7] A second review, of work from about five years up to 2023, found that new level generators are seldom compared with older ones. Over half of the 86 it studied were tested in a game, or at least a way of representing levels, that their authors had made.[9]

## See also

- [[2D level generation|Background/2D level generation]]
- [[Algorithmic composition|Background/Algorithmic composition]]
- [[Procedural sound effects|Background/Procedural sound effects]]
- [[Procedural animation|Background/Procedural animation]]
- [[The demoscene and size-coding|Background/The demoscene and size-coding]]

## References

1. Togelius, J.; Yannakakis, G. N.; Stanley, K. O.; et al. (2011). ["Search-Based Procedural Content Generation: A Taxonomy and Survey"](https://course.khoury.northeastern.edu/cs5150f13/readings/togelius_sbpcg.pdf). *IEEE Transactions on Computational Intelligence and AI in Games*. 3 (3): 172–186. doi:10.1109/TCIAIG.2011.2148116.
2. Loguidice, Bill (May 5, 2009). ["The History of Rogue: Have @ You, You Deadly Zs"](https://gamedeveloper.com/design/the-history-of-rogue-have-you-you-deadly-zs). *Game Developer*. Retrieved December 27, 2026.
3. Fairbank, Michael; Moxon, Mark. ["The Rotating Planets in the Classic Game: Elite"](https://repository.essex.ac.uk/43577/1/CoG_EliteCraterMeridianPlanets-1.pdf). University of Essex. Retrieved December 27, 2026.
4. Winchester, Henry (May 12, 2014). ["'The tech caught up to our ambition': David Braben on the return of Elite"](https://techradar.com/news/gaming/-the-tech-caught-up-to-our-ambition-david-braben-on-the-return-of-elite-1248142). *TechRadar*. Retrieved December 27, 2026.
5. Perlin, Ken. [Text of the Technical Achievement Award of 1997](https://cs.nyu.edu/~perlin/doc/oscar.html). New York University. Retrieved December 27, 2026.
6. Knight, Terry (2015). ["Shapes and Other Things"](https://doi.org/10.1007/s00004-015-0267-3). *Nexus Network Journal*. 17 (3): 963–980. doi:10.1007/s00004-015-0267-3.
7. Maleki, Mahdi Farrokhi; Zhao, Richard (2024). ["Procedural Content Generation in Games: A Survey with Insights on Emerging LLM Integration"](https://cspages.ucalgary.ca/~richard.zhao1/publications/2024aiide-PCG-in-games.pdf). University of Calgary. Retrieved December 27, 2026.
8. ["Devs weigh in on the best ways to use (but not abuse) procedural generation"](https://gamedeveloper.com/design/devs-weigh-in-on-the-best-ways-to-use-but-not-abuse-procedural-generation). *Game Developer*. March 12, 2018. Retrieved December 27, 2026.
9. Withington, O.; Cook, M.; Tokarchuk, L. (2024). ["On the Evaluation of Procedural Level Generation Systems"](https://arxiv.org/html/2404.18657v1). *Foundations of Digital Games 2024*. Retrieved December 27, 2026.
