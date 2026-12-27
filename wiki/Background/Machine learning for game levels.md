# Machine learning for game levels

---

**Machine learning for game levels** trains a model to make levels, either from existing levels or from a reward. It covers models that copy the style of a handful of maps, programs that learn to edit a map until it can be played, and language models that turn a sentence into rows of tiles. The field is known in research as procedural content generation via machine learning, or PCGML.

Two facts shape it. Games offer very little data next to text or photographs, and a level has to work and not only look right. Most of the results described here come from small, flat test games, above all Super Mario Bros. and Sokoban. In these studies even the better models left a share of levels that could not be finished.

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

Models that work by diffusion start from noise and clean it up in steps. Jacob Schrum and others compared several for Mario levels with text input in 2025. By their measures, the best one used a small text reader trained from nothing, not one of the larger ones trained on other text. A test program could finish most of the short scenes, 82 to 94 percent for most models, and longer levels often had gaps too wide to jump. Requests put together at random from the known words were met much less well than real ones.[4]

## Searching inside a model

A trained network turns a short list of numbers into a level. Volz and others searched over these 32 numbers with an evolution method and a program that played the results, and found levels with many or few jumps on request.[3] The search works on the short list and not on the tiles themselves. Some of the levels found still could not be finished.[3]

## Learning from a reward

Ahmed Khalifa and others turned level design into a game for the machine in 2020. The map starts as random tiles, the program changes one tile at a time, and it is paid when the change brings the map closer to a goal, such as a path of a given length.[5] No example levels are needed. Training is long, but a finished designer works fast, because it does not search. On small Sokoban maps, between 68 and 88 percent of the levels could be solved when the program was allowed to change the whole map, depending on how it moves over the map. The authors found that most were easy and took fewer than 18 steps, and they note that the solver used in training handles only simple levels.[5]

Sam Earle and others made the training more than 15 times faster in 2024 by moving all of it to a graphics card, and studied maps of other sizes. Programs that saw only a small window around the present cell did better on maps larger than those in training. Programs trained on square maps of one size generally failed on other shapes.[6]

The method has also been joined with learned tile rules. In a preprint of 2026 by Debosmita Bhaumik and others, [[wave function collapse|Background/Wave function collapse]] rules from example levels of the game Lode Runner limit what the program may place. Rules alone gave levels of which fewer than 2 percent could be played, and the reward alone about 15 percent, with a messy look. The authors report that together most could be played. Their test leaves out digging and moving enemies, and only about 23 percent of the game's original levels pass it.[7]

## Language models

A tile map can be written as text, so a language model can continue it. Shyam Sudhakaran and others trained a small model of 96 million parameters on 37 levels from two Mario games in 2023. A test program finished 88 percent of its levels. Requests in words for few or many pipes, blocks or enemies were met in 68 to 92 percent of cases, and it sometimes copied its training data.[8]

Graham Todd and others studied Sokoban, where two levels that differ in one tile can have very different solutions. With 438,000 training levels, which a program had made, about half of the model's levels could be solved, and nearly all were new. With a tenth of a percent of the data, almost all were copies. Asking for a certain length of solution worked in only 17 percent of cases.[9]

## Learning only the rules

Karth and Smith proposed to learn less. A model that only judges whether tile patterns may stand side by side can often be trained on much less data than one that makes whole maps, and it can learn from examples of what is wrong. An ordinary [[solver|Background/Constraint-based generation]] then makes the maps. An artist who sees a mistake in the output can add it to the forbidden examples.[2]

## Larger and three-dimensional worlds

Dream-Cubed, published by Sakana AI and New York University in 2026, trains diffusion models on tens of billions of Minecraft blocks, from generated terrain and from maps by human builders who agreed to it. The results are ordinary blocks that a player can edit.[10] The world is made in overlapping cubes of 32 blocks a side, and each new cube continues the ones before it. According to a summary of the preprint, the main measure compares pictures of the worlds and does not see what lies inside them, and a study with 19 people was added. A world of 5 by 5 cubes takes more than an hour on a data center graphics card.[11]

## Cost and repeatability

The cost of training differs widely. The Mario model of Sudhakaran and others can be trained on one graphics card for home computers.[8] Each Sokoban model of Todd and others took about a day on a data center card.[9] Earle and others trained their level designers for a billion steps.[6]

Neural networks compute with decimal numbers, and the last digits can differ between machines ([[Floating-point determinism|Background/Floating-point determinism]]). The makers of PyTorch, a common library for such networks, do not guarantee the same results across versions or platforms, or between processor and graphics card, even with the same seed.[12] In work on image compression, Johannes Ballé and others used networks that compute with whole numbers to get matching results on different platforms.[13]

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
11. Merino, T.; Earle, S.; Iwai, R.; et al. (2026). ["Dream-Cubed: Controllable Generative Modeling in Minecraft by Training on Billions of Cubes"](https://www.alphaxiv.org/abs/2604.22847). Preprint, read in a summary. Retrieved December 27, 2026.
12. ["Reproducibility"](https://docs.pytorch.org/docs/2.15/notes/randomness.html). *PyTorch 2.15 documentation*. May 14, 2026. Retrieved December 27, 2026.
13. Ballé, J.; Johnston, N.; Minnen, D. (2019). ["Integer Networks for Data Compression with Latent-Variable Models"](https://research.google/pubs/integer-networks-for-data-compression-with-latent-variable-models/). *ICLR 2019*. Retrieved December 27, 2026.
