# Generated worlds for training machines

---

**Generated worlds for training machines** are scenes, rooms, games and pictures that a program makes so that a learning system can practice in them. A generator supplies as many as needed, and each comes with exact labels, because the program that placed a chair knows where the chair is. Robots, vision systems and game-playing agents are trained this way.

A few findings return in this work. Learners memorize small sets of worlds, and the number needed before they learn the rule behind the worlds is often in the thousands. Variety can matter more than realism. Some systems choose worlds that suit the present skill of the learner. Success in generated worlds does not always carry over to real places.

**Contents**

- 1 Variety instead of realism
- 2 How many worlds are enough
- 3 Worlds from rules
- 4 Worlds that fit the learner
- 5 Pictures of nothing
- 6 Limits
- 7 Cost
- 8 See also
- 9 References

## Variety instead of realism

Josh Tobin and others trained a vision system in 2017 on simple simulated pictures of blocks on a table, with random and unnatural colors, lights and camera positions. The idea, called domain randomization, is that reality then looks like one more variant. On a real table the system found objects to within about 1.5 centimeters (0.6 in), and a robot picked them up in 38 of 40 trials. The result got much worse when fewer than 1,000 random textures were used.[1]

OpenAI widened the idea in 2019. A simulated robot hand began in one fixed world, and each time it did well enough, the ranges of size, weight and friction grew. A real hand, run by a network trained in this way, solved a Rubik's Cube in 60 percent of attempts when 15 turns were needed, and in 20 percent from the hardest scrambles. An ordinary algorithm gave the turns to make, and the network learned to carry them out.[2]

## How many worlds are enough

The Procgen benchmark by Karl Cobbe and others has 16 small games with generated levels. Agents that trained on few levels did well on those and badly on new ones in almost all games. As many as 10,000 levels were needed to close the gap. The authors point out that an agent that plays a fixed list of levels can seem to make progress and yet learn little that carries over.[3]

ProcTHOR makes houses for robots to search. In RoboTHOR, a set of simulated rooms that the agent had never seen, an agent with 10 training houses found the target in 9 percent of tries, with 100 in 21 percent, with 1,000 in 33 and with 10,000 in 45 percent. In all four test sets 10,000 houses did best, but in two of them 1,000 did no better than 100. The generator starts from a plan of which rooms join, cuts an outline into rooms, sets the doors, and places furniture on floors, then on walls, then on tables. It made 10,000 houses in about an hour on four graphics cards.[4]

## Worlds from rules

Infinigen, from Princeton University, makes natural scenes with no photograph, scan or model from outside. It holds 182 generators with 1,070 settings that a person can understand, by the authors' cautious count. An average scene has about 16 million polygons, and one pair of pictures takes about three and a half hours to make.[5] A system for judging depth was trained on 30,000 pairs. On the authors' own generated nature scenes it made fewer errors than systems trained on older data sets. On a test with real indoor photographs, some of the older sets did slightly better.[5]

The same group added homes in 2024, where a user writes rules for the furniture and a search fulfills them ([[Sampling in procedural generation|Background/Sampling in procedural generation]]).[6] A preprint of 2025 added objects with moving parts, such as doors, refrigerators and toasters. A robot arm trained in simulation on the generated doors opened a real door in 18 of 30 tries, against 3 of 30 for one trained on a fixed collection of models.[7]

In a preprint from Google DeepMind, Yixin Lin and others filled simulated living rooms from a recipe and trained a four-legged robot in them to push a trolley to a named object. In a real mock-up of a living room, the robot also reached a large toy giraffe, unlike anything in training, in seven of ten tries.[8]

## Worlds that fit the learner

Worlds with random settings do not adapt to what the learner can do. Michael Dennis and others let a second program design them in 2020, mainly for simple mazes on a grid. It is paid for the difference between the results of two learners in its world. An impossible world earns nothing, because both fail, and neither does an easy one. The mazes grew harder step by step without a plan by a person.[9]

DeepMind reported in 2021 on agents that learned in a generated 3D playground. Each agent of the last generation played about 700,000 different games in 4,000 worlds, 3.4 million tasks in all. Tasks were chosen while training ran, so that each was neither too hard nor too easy.[10] Systems that go on inventing such tasks are described in [[Open-ended generation|Background/Open-ended generation]].

## Pictures of nothing

Hirokatsu Kataoka and others trained vision networks on fractals. Each class is one set of random numbers for a simple formula that places dots, so a million labeled pictures need no camera and no person. For a few later tasks, such as recognizing handwritten characters, this beginning served better than a million labeled photographs. For others, such as recognizing common objects, it was clearly worse.[11]

Manel Baradad and others collected 21,000 short programs that each draw a kind of picture on a graphics card. Training on their output narrowed the gap between made pictures and real photographs by 38 percent, according to the authors. They contrast their many short programs with earlier work, which used a handful of designs by experts.[12]

## Limits

- **Results may not carry over.** ProcTHOR's agents did well in similar simulated rooms and reached only 9 percent in scans of real homes before more training there.[4]
- **Relations are missing.** The authors of Infinigen note that placement ignores some relations between things, for example prey that avoids predators and plants that do not grow in the shade.[5]
- **Small tests.** The real robots above were tested in 10 to 90 tries for each task.[7][8]

## Cost

Scenes for vision can be slow to make, as the hours for one pair of pictures from Infinigen show.[5] Games for agents are built for speed instead. The Procgen games run thousands of steps in a second on one processor core.[3]

## See also

- [[Uses of procedural generation|Background/Uses of procedural generation]]
- [[Procedural generation|Background/Procedural generation]]
- [[Checking generated worlds|Background/Checking generated worlds]]
- [[Automated testing of 3D games|Background/Automated testing of 3D games]]
- [[Difficulty and flow in games|Background/Difficulty and flow in games]]

## References

1. Tobin, J.; Fong, R.; Ray, A.; et al. (2017). ["Domain Randomization for Transferring Deep Neural Networks from Simulation to the Real World"](https://ar5iv.labs.arxiv.org/html/1703.06907). Authors' version. Retrieved December 27, 2026.
2. ["Solving Rubik's Cube with a robot hand"](https://openai.com/index/solving-rubiks-cube). *OpenAI*. October 15, 2019. Retrieved December 27, 2026.
3. Cobbe, K.; Hesse, C.; Hilton, J.; et al. (2020). ["Leveraging Procedural Generation to Benchmark Reinforcement Learning"](https://ar5iv.labs.arxiv.org/html/1912.01588). *Proceedings of the 37th International Conference on Machine Learning*. 119: 2048–2056. Authors' version. Retrieved December 27, 2026.
4. Deitke, M.; VanderBilt, E.; Herrasti, A.; et al. (2022). ["ProcTHOR: Large-Scale Embodied AI Using Procedural Generation"](https://arxiv.org/pdf/2206.06994). *Advances in Neural Information Processing Systems*. Authors' version. Retrieved December 27, 2026.
5. Raistrick, A.; Lipson, L.; Ma, Z.; et al. (2023). ["Infinite Photorealistic Worlds using Procedural Generation"](https://arxiv.org/pdf/2306.09310). *CVPR 2023*. Authors' version. Retrieved December 27, 2026.
6. Raistrick, A.; Mei, L.; Kayan, K.; et al. (2024). ["Infinigen Indoors: Photorealistic Indoor Scenes using Procedural Generation"](https://openaccess.thecvf.com/content/CVPR2024/html/Raistrick_Infinigen_Indoors_Photorealistic_Indoor_Scenes_using_Procedural_Generation_CVPR_2024_paper.html). *CVPR 2024*: 21783–21794.
7. Joshi, A.; Han, B.; Nugent, J.; et al. (2025). ["Procedural Generation of Articulated Simulation-Ready Assets"](https://arxiv.org/pdf/2505.10755). Preprint. Retrieved December 27, 2026.
8. Lin, Y.; Humplik, J.; Huang, S. H.; et al. (2025). ["Proc4Gem: Foundation models for physical agency through procedural generation"](https://arxiv.org/html/2503.08593). Preprint. Retrieved December 27, 2026.
9. Dennis, M.; Jaques, N.; Vinitsky, E.; et al. (2020). ["Emergent Complexity and Zero-shot Transfer via Unsupervised Environment Design"](https://ar5iv.labs.arxiv.org/html/2012.02096). *Advances in Neural Information Processing Systems*. 33: 13049–13061. Authors' version. Retrieved December 27, 2026.
10. ["Generally capable agents emerge from open-ended play"](https://deepmind.google/blog/generally-capable-agents-emerge-from-open-ended-play/). *Google DeepMind*. July 27, 2021. Retrieved December 27, 2026.
11. Kataoka, H.; Okayasu, K.; Matsumoto, A.; et al. (2022). ["Pre-Training Without Natural Images"](https://doi.org/10.1007/s11263-021-01555-8). *International Journal of Computer Vision*. 130: 990–1007. doi:10.1007/s11263-021-01555-8.
12. Baradad, M.; Chen, R.; Wulff, J.; et al. (2022). ["Procedural Image Programs for Representation Learning"](https://proceedings.neurips.cc/paper_files/paper/2022/hash/2a25d9d873e9ae6d242c62e36f89ee3a-Abstract.html). *Advances in Neural Information Processing Systems*. 35: 6450–6462.
