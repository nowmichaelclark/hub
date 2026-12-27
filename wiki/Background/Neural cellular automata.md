# Neural cellular automata

---

A **neural cellular automaton** (NCA) is a grid of cells that all follow one small learned rule. Each cell looks only at its neighbors and changes its own numbers a little, over and over, until a picture, a texture or a shape appears. In an ordinary [[cellular automaton|Background/Procedural caves]] a person writes the rule. Here a neural network is the rule, and training finds its numbers, so that the cells grow a wanted result from a single seed cell or from random noise.

The attraction for procedural generation is size. A finished rule often has a few hundred to a few thousand numbers, can run in a shader, can work on grids larger than the one it was trained on, and can heal damage if it was trained for that. The weak points are the training, which needs a graphics card with much memory for large grids, and the slow spread of information, which moves about one cell in each step.

**Contents**

- 1 Principle
- 2 Growing shapes
- 3 Textures
- 4 Three dimensions and levels
- 5 Rules made of logic
- 6 Limits
- 7 Cost and repeatability
- 8 See also
- 9 References

## Principle

Alexander Mordvintsev, Ettore Randazzo, Eyvind Niklasson and Michael Levin presented the modern form in 2020.[1] Each cell stores 16 numbers. Three are its color, one says how alive it is, and twelve have no fixed meaning; the rule finds a use for them. In a step, a cell estimates how each number rises or falls across its neighbors, feeds this into a network with about 8,000 parameters, and adds the output to its own state. During training each cell skips a step with a chance of one half, so the pattern does not depend on a shared clock.[1]

The same network runs at every cell, as in a convolutional network for images. A review of 2026 describes the method as such a network applied again and again, with states that are decimal numbers and not the few fixed states of older automata.[2]

## Growing shapes

In the first experiments a single cell grew into a small picture of a lizard within 64 to 96 steps. Left to run longer, some patterns died out, some grew without end, and some stayed almost stable. Training on states that had already run for a long time made them stable. Training on damaged states made them heal, also from kinds of damage that they had not met.[1]

## Textures

For a texture, the target is a statistic of the picture and not each pixel. Niklasson and others trained automata in 2021 against the features of a network for recognizing images. The result covers a surface without a seam, runs on a hexagonal grid after a change of the neighbor weights, and settles into new cells that are added at its border.[3]

Mordvintsev and Niklasson then asked how small the rule can be. Their models have between 68 and 588 parameters, and with one byte for each parameter the whole texture generator takes as many bytes. The rule fits in a few lines of shader code. On complex, irregular examples the smallest models keep the colors and the large features and lose fine detail. On regular ones such as zebra stripes they do about as well as the large models.[4]

Ehsan Pajouheshgar and others moved the cells to the corners of a 3D mesh. Their rule was trained on a sphere only and then made textures on other meshes, with no flat map of the surface, in real time in a browser on computers and phones.[5] A preprint of 2025 by the same group treats the resolution. In its tests with flat textures, a coarse grid of 128 by 128 cells does the organizing, and a second tiny network, with about 3,000 parameters, paints the space between cells. It gave pictures of 1,024 by 1,024 pixels, and of 8,192 by 8,192 without new training.[6]

## Three dimensions and levels

Shyam Sudhakaran and others grew buildings from blocks of the game Minecraft, among them an apartment block of 3,136 blocks and 50 kinds of block. Each building needed a rule of its own, and larger ones were harder to train. A simple machine shaped like a caterpillar, cut in half, regrew 99 percent of its blocks when it had been trained for damage and 30 percent when it had not.[7]

Sam Earle and others used automata as level generators, with no target picture. A random start grid was rewritten until it settled. A search for [[quality and diversity|Background/Quality diversity search]] looked for many rules at once, each scored on whether its levels are valid, on its reliability and on the variety within its levels. For levels in the style of Zelda, a rule had about 3,000 parameters. Rules for mazes with long paths tended to be less reliable than the others.[8]

## Rules made of logic

Pietro Miotti and others replaced the decimal numbers in 2025. In their preprint, each cell holds bits, and the rule is a circuit of logic gates. During training the gates are blurred so that they can be adjusted, and afterward each gate is fixed. The finished rule is a circuit without chance or decimal numbers. It learned Conway's Game of Life with 336 active gates and grew a lizard of 20 by 20 cells with 577.[9] The authors report unstable training and much tuning, and simple patterns only.[9]

## Limits

- **Memory in training.** All steps of a run must be kept in memory to adjust the rule. On a grid of 256 by 256 cells, run for half as many steps as the grid is wide, one test needed about 14 gigabytes for each example, and a grid of 512 by 512 did not fit on a card with 24. Running the automaton on a compressed form of the image cut the first figure to under half a gigabyte.[2]
- **Slow messages.** Since a cell sees only its neighbors, facts about the whole pattern arrive late. Niklasson and others suggest that this may be behind some faults in the structure of their textures.[3]
- **One rule, one result.** Most rules make a single picture, texture or building, and a new one needs new training. Some later work trains one rule on several textures.[10]
- **Little theory.** A survey of 396 papers from September 2026, a preprint, says that there is no general understanding of how the rules solve their tasks, and that many advances in theory are shown only on tasks that are too simple, such as sets of emoji.[10]

## Cost and repeatability

Running a finished rule is cheap. The survey cites a speed of 3.7 milliseconds on a phone of 2023 for one model, without the size of its input.[10] Training is a separate job on a computer with a strong graphics card, done once before release.

Whether two runs agree depends on the form of the rule. Rules with decimal numbers inherit the small differences between graphics cards ([[Floating-point determinism|Background/Floating-point determinism]]), and those with random skipping also need a seeded source of chance. Rules made of logic gates do not have the first problem. They have the second only in the version that updates a random part of the cells in each step.[9]

## See also

- [[Procedural generation|Background/Procedural generation]]
- [[Procedural caves|Background/Procedural caves]]
- [[Grammars and rewriting|Background/Grammars and rewriting]]
- [[Art without imported files in 3D|Background/Art without imported files in 3D]]
- [[The demoscene and size-coding|Background/The demoscene and size-coding]]
- [[Reaction-diffusion patterns|Background/Reaction-diffusion patterns]]

## References

1. Mordvintsev, A.; Randazzo, E.; Niklasson, E.; et al. (2020). ["Growing Neural Cellular Automata"](https://distill.pub/2020/growing-ca/). *Distill*. doi:10.23915/distill.00023.
2. Spitznagel, Martin; Keuper, Janis (2026). ["A New Kind of Network? Review and Reference Implementation of Neural Cellular Automata"](https://arxiv.org/pdf/2604.24990). *Transactions on Machine Learning Research*. Retrieved December 27, 2026.
3. Niklasson, E.; Mordvintsev, A.; Randazzo, E.; et al. (2021). ["Self-Organising Textures"](https://distill.pub/selforg/2021/textures). *Distill*. doi:10.23915/distill.00027.003.
4. Mordvintsev, Alexander; Niklasson, Eyvind (2021). ["μNCA: Texture Generation with Ultra-Compact Neural Cellular Automata"](https://ar5iv.labs.arxiv.org/html/2111.13545). Preprint, not peer reviewed in the version read. Retrieved December 27, 2026.
5. Pajouheshgar, E.; Xu, Y.; Mordvintsev, A.; et al. ["Mesh Neural Cellular Automata"](https://infoscience.epfl.ch/items/aa74f250-38de-4826-81ef-329ba92ebec1). *Infoscience*. EPFL. Retrieved December 27, 2026.
6. Pajouheshgar, E.; Xu, Y.; Abbasi, A.; et al. (2025). ["Neural Cellular Automata: From Cells to Pixels"](https://arxiv.org/pdf/2506.22899v2). Preprint, not peer reviewed in the version read. Retrieved December 27, 2026.
7. Sudhakaran, S.; Grbic, D.; Li, S.; et al. (2021). ["Growing 3D Artefacts and Functional Machines with Neural Cellular Automata"](https://ar5iv.labs.arxiv.org/html/2103.08737). Authors' version of a paper at the *Conference on Artificial Life* (ALIFE 2021). Retrieved December 27, 2026.
8. Earle, S.; Snider, J.; Fontaine, M. C.; et al. ["Illuminating Diverse Neural Cellular Automata for Level Generation"](https://arxiv.org/pdf/2109.05489). Authors' version. Retrieved December 27, 2026.
9. Miotti, P.; Niklasson, E.; Randazzo, E.; et al. (2025). ["Differentiable Logic Cellular Automata: From Game of Life to Pattern Generation"](https://arxiv.org/html/2506.04912v1). Preprint, not peer reviewed in the version read. Retrieved December 27, 2026.
10. Lemke, N.; Ihm, N.; Kalkhof, J.; et al. (2026). ["Applications of Neural Cellular Automata: State of the Art, Challenges and Opportunities"](https://arxiv.org/pdf/2609.24595). Preprint, not peer reviewed in the version read. Retrieved December 27, 2026.
