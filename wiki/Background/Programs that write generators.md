# Programs that write generators

---

**Programs that write generators** search for the rules of a generator instead of leaving them to a person. Some start from finished things, such as a scanned tree or a photo of a chair, and work out rules or settings that would have made them, which is called inverse procedural modeling. Others start from a goal in words or a score. Since about 2023 the search is often done by a large language model that writes and repairs code, while a second program runs the code and grades the result.

The product is ordinary code. It can be read, tested, changed by a person and run on a small computer with a seed, which a neural network that makes the content directly does not offer. The weak point is the grade. A program improves what is measured, and the published measures do not fully capture style or pace.

**Contents**

- 1 Rules from finished things
- 2 Finding the parts worth naming
- 3 Search by evolving code
- 4 Generators for game levels
- 5 Code for 3D models and scenes
- 6 Dividing the work
- 7 Limits
- 8 Cost and repeatability
- 9 See also
- 10 References

## Rules from finished things

Ondrej Šťava and others presented a method in 2010 that finds an [[L-system|Background/Procedural plants]], a set of growth rules, behind a given 2D drawing made of lines and curves.[1] A later method of 2014 takes a 3D model of a tree, also a scanned one, and looks for the settings of a fixed tree generator that make similar trees. It uses [[Markov chain Monte Carlo|Background/Sampling in procedural generation]] for the search, and the generator can then make trees that resemble the first one.[2]

DI-PCG, by Wang Zhao and others in 2025, reads the settings of a generator from one picture. A small network with 7.6 million parameters, trained in 30 hours on a graphics card, proposes settings for a known generator, which then builds the model.[3]

Daniel Ritchie and others surveyed work that joins programs with neural networks in 2023. They name what programs offer: settings with a meaning, variation from chance, clean output and a short description. They also name what holds them back, which is that they are hard to write.[4]

## Finding the parts worth naming

A person who writes many generators builds up a toolbox. ShapeCoder, by Kenny Jones and others, builds one by itself. It reads a set of shapes made of plain boxes and looks for functions that make the programs for all of them shorter, such as a table base with four legs and bars that takes five numbers. Later rounds use the functions of earlier ones. When the settings of such programs were changed at random, the results stayed closer to real shapes than those of programs without the found functions.[5]

## Search by evolving code

FunSearch, by Bernardino Romera-Paredes and others at Google DeepMind, showed in 2023 that a language model can be a useful source of changes in a search. The user writes a program with one missing function and a second program that scores any attempt. The system shows the model two good attempts and asks for a better one, runs what comes back, and keeps what scores well. Wrong ideas do no harm, because they fail the score.[6]

On the cap set problem of pure mathematics, in eight dimensions, it found a larger set than was known before. It also found simple rules for packing boxes that beat the usual ones on the tests in the paper. The authors state three conditions: a fast scorer, a score that rises by degrees and not only right or wrong, and a frame that leaves a small part open. The results took on the order of a million samples from the model.[6]

## Generators for game levels

Matthew Siper, Ahmed Khalifa and Julian Togelius applied the idea to generators in 2026, in a preprint. A language model rewrites and crosses whole Python programs that make levels for four small games on tiles. Each program is run 30 times and scored on valid, good and varied levels.[7] From the eighth round on, and every five rounds after that, the model also picks useful helper functions out of the best programs and puts them in a shared file. Each helper has to pass a simple test first. Runs with this step ended with higher average scores in all eight comparisons, though the authors say that three of the eight differences were not statistically significant by themselves. A run of 50 rounds took about two and a half hours and cost about 25 dollars.[7] The helpers used most often were plain ones, such as a test for being inside the map and a function that corrects the number of figures. A search for what can be reached also came up in many runs.[7]

A second preprint of 2026, with Khalifa as first author, evolves [[cellular automata|Background/Neural cellular automata]] as short programs. Each has local rules, which see a cell and its neighbors, and may have global ones, which see the whole grid. In a test of the best program of each kind, simple mazes came out well with local rules alone. For the box puzzle Sokoban, at most 16 percent of the levels could be solved without global rules and at least 96 percent with them. For a small dungeon game the figures were none without and 46 to 100 percent with them. The authors explain that facts such as the number of objects are very hard to work out from cell to cell.[8]

## Code for 3D models and scenes

SceneCraft, from 2024, turns a description into a plan of which thing stands where, then into code for the program Blender with rules for the layout. A model that sees pictures looks at the result and asks for changes. Functions that proved useful are kept for later scenes.[9]

A benchmark of June 2026, a preprint, tested twelve models on writing Blender code for 212 kinds of object. On the first try 69 percent of the scripts ran. With two more tries after an error message, 97 percent did. Most failures came from calls that did not match the version of Blender in use. Among scripts that ran, parts that float or do not touch were common.[10]

InfiniDream, a preprint of October 2026, changes the code of an existing generator, Infinigen, instead of writing one from nothing. The model may edit only the part that belongs to one kind of object. The shared low-level code is normally locked, and the entry points stay the same, so that seeds and random variation go on working. In a test with 30 people its scenes were preferred to those of other systems in 83 percent of choices.[11]

## Dividing the work

Several of these systems divide the work in the same way. The model decides what should be there and which rules hold, and ordinary code decides where it goes. The authors of InfiniDream tested this directly. When the model placed objects by itself, 51 percent of the objects were out of view or too small to see in the picture, and with a fixed placement algorithm 8 percent.[11] Kaijie Xu and Clark Verbrugge let a model translate a description into a small language of objects and constraints, and an annealing program lay out the 3D level. In a test with a program as player, about 88 percent of 10,000 levels of a survival game were valid. The translation varied more. Over thousands of tries, about 82 percent of the object definitions matched the expected ones, but only 25 percent of the relations between objects.[12]

## Limits

- **The score is the ceiling.** Siper and others note that their score does not fully capture visual style, pacing or intent. Levels looked less varied with the shared helpers than without them, above all in one game where the variety score looks at the path of the player and not at the picture.[7]
- **Small worlds.** The two studies on tile levels use grids of at most 11 by 16 and 14 by 14 tiles.[7][8]
- **Fresh results.** The studies of 2026 cited here are preprints, and the two on tile levels each used a single language model.[7][8]

## Cost and repeatability

The search takes time and money for each run, in the study by Siper and others hours and about 25 dollars. What it leaves behind is an ordinary program, which runs without the language model. The same authors check rewritten programs by comparing their output with that of the original under fixed seeds.[7]

## See also

- [[Procedural generation|Background/Procedural generation]]
- [[Grammars and rewriting|Background/Grammars and rewriting]]
- [[Quality diversity search|Background/Quality diversity search]]
- [[Property-based testing|Background/Property-based testing]]
- [[Measuring variety|Background/Measuring variety]]
- [[Fitting a generator to examples|Background/Fitting a generator to examples]]

## References

1. Šťava, O.; Beneš, B.; Měch, R.; et al. (2010). ["Inverse Procedural Modeling by Automatic Generation of L-systems"](https://cs.purdue.edu/homes/bbenes/papers/Stava10CGF.pdf). *Computer Graphics Forum*. 29 (2): 665–674. doi:10.1111/j.1467-8659.2009.01636.x.
2. Stava, O.; Pirk, S.; Kratt, J.; et al. (2014). ["Inverse Procedural Modelling of Trees"](https://cs.purdue.edu/homes/bbenes/papers/Stava14CGF.pdf). *Computer Graphics Forum*. 33 (6): 118–131. doi:10.1111/cgf.12282.
3. Zhao, W.; Cao, Y.-P.; Xu, J.; et al. (2025). ["DI-PCG: Diffusion-based Efficient Inverse Procedural Content Generation for High-quality 3D Asset Creation"](https://openaccess.thecvf.com/content/CVPR2025/html/Zhao_DI-PCG_Diffusion-based_Efficient_Inverse_Procedural_Content_Generation_for_High-quality_3D_CVPR_2025_paper.html). *CVPR 2025*: 11061–11072.
4. Ritchie, D.; Guerrero, P.; Jones, R. K.; et al. (2023). ["Neurosymbolic Models for Computer Graphics"](https://geometry.cs.ucl.ac.uk/images/publications/neurosymbolicCG_star_EG2023.pdf). *Computer Graphics Forum*. 42 (2). Retrieved December 27, 2026.
5. Jones, R. K.; Guerrero, P.; Mitra, N. J.; et al. (2023). ["ShapeCoder: Discovering Abstractions for Visual Programs from Unstructured Primitives"](https://rkjones4.github.io/shapecoder.html). *ACM Transactions on Graphics*. 42 (4): 49. Retrieved December 27, 2026.
6. Romera-Paredes, B.; Barekatain, M.; Novikov, A.; et al. (2023). ["Mathematical discoveries from program search with large language models"](https://pmc.ncbi.nlm.nih.gov/articles/PMC10794145). *Nature*. 625 (7995): 468–475. doi:10.1038/s41586-023-06924-6.
7. Siper, M.; Khalifa, A.; Togelius, J. (August 2026). ["Procedural Content Metageneration via Program Search and Continual Abstraction Discovery"](https://arxiv.org/html/2608.17947). Preprint. Retrieved December 27, 2026.
8. Khalifa, A.; Nasir, M. U.; Siper, M.; et al. (September 2026). ["Programmable Cellular Automata"](https://arxiv.org/html/2609.06102v1). Preprint. Retrieved December 27, 2026.
9. Hu, Z.; Iscen, A.; Jain, A.; et al. (2024). ["SceneCraft: An LLM Agent for Synthesizing 3D Scenes as Blender Code"](https://proceedings.mlr.press/v235/hu24g.html). *Proceedings of the 41st International Conference on Machine Learning*. 235: 19252–19282.
10. Gao, Y.; Shu, L.; Ye, G.; et al. (2026). ["3DCodeBench: Benchmarking Agentic Procedural 3D Modeling Via Code"](https://arxiv.org/pdf/2606.01057). Preprint. Retrieved December 27, 2026.
11. Huang, Y.-C.; Chien, H.-J.; Huang, Z.-H.; et al. (October 2026). ["InfiniDream: Open-Ended Photorealistic 3D Worlds Through Procedural Generation"](https://arxiv.org/pdf/2610.26853). Preprint. Retrieved December 27, 2026.
12. Xu, Kaijie; Verbrugge, Clark (2025). ["Constraint Is All You Need: Optimization-Based 3D Level Generation with LLMs"](https://www.pcgworkshop.com/archive/xu2025constraint.pdf). *FDG '25*. doi:10.1145/3723498.3723840.
