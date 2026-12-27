# Machine learning for game levels

---

**Machine learning for game levels** trains a model to make levels, either from existing levels or from a reward. It covers models that copy the style of a handful of maps, programs that learn to edit a map until it can be played, and language models that turn a sentence into rows of tiles. The field is known in research as procedural content generation via machine learning, or PCGML.

Two facts shape it. Games offer very little data next to text or photographs, and a level has to work and not only look right. Results are measured on small, flat test games, above all Super Mario Bros. and Sokoban. Even good models leave a share of levels that cannot be finished, so a check or a repair step has to follow.

**Contents**

- 1 Little data
- 2 Learning from example levels
- 3 Searching inside a model
- 4 Learning from a reward
- 5 Language models
- 6 Learning only the rules
- 7 Larger and three-dimensional worlds
- 8 Cost and repeatability
- 9 See also
- 10 References

## Little data

Adam Summerville and others named the field and defined it as making game content with models that were trained on existing content.[1] They list uses beyond making whole levels: helping a designer, repairing broken parts, judging a level and storing it in less space. They also state the main obstacle. All games for the Nintendo Entertainment System together take about 237 megabytes, while a common collection of English news text takes 27 gigabytes.[1]

Isaac Karth and Adam M. Smith described a tension in 2018. A model needs many examples, and if artists have to make that many, they could have made the content themselves.[2]

## Learning from example levels

Vanessa Volz and others trained a generative adversarial network in 2018 on a single level of Super Mario Bros., cut into 173 overlapping pieces. The network made new pieces in the same style, some with broken pipes.[3]

Models that work by diffusion start from noise and clean it up in steps. Jacob Schrum and others compared several for Mario levels with text input in 2025. The best one used a small text reader trained from nothing, not one of the larger ones trained on other text. A test program could finish most of the short scenes, 82 to 94 percent for most models, and longer levels often had gaps too wide to jump. Requests put together at random from the known words were met much less well than real ones.[4]

## Searching inside a model

A trained network turns a short list of numbers into a level. Volz and others searched over these 32 numbers with an evolution method and a program that played the results, and found levels with many or few jumps on request.[3] Because the network keeps results in style, the search has far fewer choices than a search over tiles. Some of the levels found still could not be finished.[3]

## Learning from a reward

Ahmed Khalifa and others turned level design into a game for the machine in 2020. The map starts as random tiles, the program changes one tile at a time, and it is paid when the change brings the map closer to a goal, such as a path of a given length.[5] No example levels are needed. Training is long, but a finished designer works fast, because it does not search. On Sokoban, between 68 and 88 percent of the levels could be solved, depending on how the program moves over the map. The authors note that many were easy, since the test solver searched only a little way.[5]

Sam Earle and others made the training more than 15 times faster in 2024 and studied maps of other sizes. Programs that saw only a small window around the present cell did better on maps larger than those in training. Programs trained on square maps of one size generally failed on other shapes.[6]

Combining this with learned tile rules is recent. In work of 2026 by Debosmita Bhaumik and others, [[wave function collapse|Background/Wave function collapse]] rules from example levels of the game Lode Runner limit what the program may place. Rules alone gave levels of which fewer than 2 percent could be played, and the reward alone about 15 percent, with a messy look. The authors report that together most could be played, by a test that leaves out digging and enemies.[7]

## Language models

A tile map can be written as text, so a language model can continue it. Shyam Sudhakaran and others trained a small model of 96 million parameters on 37 Mario levels in 2023. A test program finished 88 percent of its levels. Requests in words for few or many pipes, blocks or enemies were met in 68 to 92 percent of cases, and it sometimes copied its training data.[8]

Graham Todd and others studied Sokoban, where a single wrong tile can spoil a puzzle. With 438,000 training levels, about half of the model's levels could be solved, and nearly all were new. With a tenth of a percent of the data, almost all were copies.[9] Asking for a certain length of solution did not work.[9]

## Learning only the rules

Karth and Smith proposed to learn less. A model that only judges whether a small patch is allowed needs far fewer examples than one that makes whole maps, and it can learn from examples of what is wrong. An ordinary [[solver|Background/Constraint-based generation]] then makes the maps.[2] The mistakes of such a system are patches that a person can point at and forbid.

## Larger and three-dimensional worlds

Dream-Cubed, published by Sakana AI and New York University in 2026, trains diffusion models on tens of billions of Minecraft blocks, from generated terrain and from maps by human builders who agreed to it. The models make chunks of 8 by 8 by 32 blocks and join them. The results are ordinary blocks that a player can edit.[10][11] The authors' measures compare pictures of the worlds, and do not count whether neighboring blocks fit together.[11]

## Cost and repeatability

The reported models range from a network that trains on a home computer to runs of a billion steps.[6] Running one takes milliseconds to seconds for a small map, on a graphics card in most papers. A model small enough can run on a processor.

Neural networks compute with decimal numbers, and the last digits can differ between processors and libraries ([[Floating-point determinism|Background/Floating-point determinism]]). Since a tile is chosen by comparing such numbers, a small difference can change a map. Generating the maps once and shipping them, or running the network with whole numbers, avoids this.

## See also

- [[Procedural generation|Background/Procedural generation]]
- [[Programs that write generators|Background/Programs that write generators]]
- [[Quality diversity search|Background/Quality diversity search]]
- [[2D level generation|Background/2D level generation]]
- [[Neural world models|Background/Neural world models]]

## References

1. Summerville, A.; Snodgrass, S.; Guzdial, M.; et al. (2017). ["Procedural Content Generation via Machine Learning (PCGML)"](https://ar5iv.arxiv.org/html/1702.00539). Authors' version. Retrieved December 27, 2026.
2. Karth, Isaac; Smith, Adam M. (2018). ["Addressing the Fundamental Tension of PCGML with Discriminative Learning"](https://ar5iv.labs.arxiv.org/html/1809.04432). Preprint. Retrieved December 27, 2026.
3. Volz, V.; Schrum, J.; Liu, J.; et al. (2018). ["Evolving Mario Levels in the Latent Space of a Deep Convolutional Generative Adversarial Network"](https://ar5iv.labs.arxiv.org/html/1805.00728). *GECCO '18*. doi:10.1145/3205455.3205517.
4. Schrum, J.; Kilday, O.; Salas, E.; et al. (2025). ["Text-to-Level Diffusion Models With Various Text Encoders for Super Mario Bros"](https://arxiv.org/pdf/2507.00184). Authors' version of a paper at AIIDE 2025. Retrieved December 27, 2026.
5. Khalifa, A.; Bontrager, P.; Earle, S.; et al. (2020). ["PCGRL: Procedural Content Generation via Reinforcement Learning"](https://ar5iv.labs.arxiv.org/html/2001.09212). Authors' version. Retrieved December 27, 2026.
6. Earle, S.; Jiang, Z.; Togelius, J. (2024). ["Scaling, Control and Generalization in Reinforcement Learning Level Generators"](https://par.nsf.gov/servlets/purl/10567318). *IEEE Conference on Games 2024*. doi:10.1109/CoG60054.2024.10645598.
7. Bhaumik, D.; Togelius, J.; Yannakakis, G. N.; et al. (2026). ["Learning Local Constraints for Reinforcement-Learned Content Generators"](https://arxiv.org/pdf/2605.13570). Authors' version. Retrieved December 27, 2026.
8. Sudhakaran, S.; González-Duque, M.; Freiberger, M.; et al. (2023). ["MarioGPT: Open-Ended Text2Level Generation through Large Language Models"](https://ar5iv.labs.arxiv.org/html/2302.05981). Authors' version. Retrieved December 27, 2026.
9. Todd, G.; Earle, S.; Nasir, M. U.; et al. (2023). ["Level Generation Through Large Language Models"](https://pcgworkshop.com/archive/todd2023level.pdf). *FDG 2023*. doi:10.1145/3582437.3587211.
10. ["Dreaming in Voxels: How AI is Generating Playable Minecraft Worlds"](https://sakana.ai/dream-cubed/). *Sakana AI*. July 29, 2026. Retrieved December 27, 2026.
11. ["Dream-Cubed: Controllable Generative Modeling in Minecraft by Training on Billions of Cubes"](https://pith.science/paper/2604.22847). *Pith*. Page on a preprint. Retrieved December 27, 2026.
