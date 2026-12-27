# Open-ended generation

---

**Open-ended generation** is the goal of a system that keeps making new things that are worth seeing, with no point after which it only repeats itself. Most generators fail this test. They draw from a fixed set of possibilities, and an observer who has learned the set is no longer surprised. Research on the problem comes from artificial life and from machine learning, and it treats new challenges, new simulated creatures and new game tasks as the products.

A definition of 2024 says that a system is open-ended for an observer if its products stay hard to predict and yet become easier to predict the more of them the observer has seen. Pure noise fails, because nothing about it is new after a while, and so does a source that jumps between unrelated things. By the account of its authors, the best systems of that time met it only within narrow limits.

**Contents**

- 1 Definition
- 2 Challenges that grow with the player
- 3 Tasks written as code
- 4 Searching simulated life
- 5 Shapes that change the space
- 6 Limits
- 7 See also
- 8 References

## Definition

Edward Hughes and others gave the definition in a position paper of 2024. It has two parts. Novelty means that later products get harder and harder to foresee for someone who has modeled the earlier ones. Learnability means that more history helps to foresee a product. Both hold for a stated observer, so the same system can be open-ended for one and not for another.[1]

Their examples mark the borders. The program AlphaGo counts as open-ended, but within the game of Go alone. An agent trained by DeepMind on ever new three-dimensional tasks stayed novel for about a month of training and then began to level off. A large model trained once on fixed data is not open-ended for an observer who can model those data. The authors write that the best systems of that time worked in narrow, simulated worlds.[1]

The definition gives a word for a fault of game worlds. A generator with fixed rules can be learned by a player and then stops being novel, a fault that has also been named the kaleidoscope effect ([[Measuring variety|Background/Measuring variety]]).

## Challenges that grow with the player

POET, by Rui Wang and others at Uber AI Labs, keeps a set of pairs, each made of an obstacle course and a program that learns to walk it. Courses change a little at a time. A changed course is kept only if it is neither too easy nor too hard for the present walkers, and the most unusual ones are preferred. Walkers may move to another course if they do better there.[2]

An enhanced version of 2020 describes the ground with a small evolving network in place of a few fixed numbers. It compares courses by how all walkers rank on them, so nobody has to say in advance what makes two courses different. The original leveled off after about 20,000 rounds, and the new one went on, though slightly more slowly after about 30,000. A run of 60,000 rounds took about 12 days on 750 processor cores.[2] Walkers trained directly on the late courses did not learn them, while those that had come by way of other courses did.[2]

## Tasks written as code

OMNI-EPIC, by Maxence Faldor and others, was presented in 2025. A language model proposes a task and writes the program that simulates it. A second model compares it with the most similar earlier tasks and drops it if it is not interesting. A learning agent then tries the task, and the result goes into an archive that guides the next proposal.[3] With the archive and the check for interest, the tasks covered more ground than without either of them. A long run went through 200 rounds without training an agent. The shorter runs that did train agents were held back by computing time: in the one shown in detail, the agents completed 16 tasks and failed at six.[4] In a study with 50 people, their view of whether a task was done matched the program's in 73 percent of cases.[4]

## Searching simulated life

Akarsh Kumar and others used an image model as the observer in 2024. Their program, ASAL, runs artificial worlds such as flocks, particle systems and [[cellular automata|Background/Neural cellular automata]], takes pictures, and compares them in the terms of the model CLIP. It can look for a world that fits a sentence, for one whose pictures keep changing in meaning, or for a set of worlds that differ as much as possible.[5] Its authors report forms not seen before in the system Lenia, and, beside the known flocks, snaking and circling groups in the system Boids. Among about 262,000 rules similar to Conway's Game of Life, the Game of Life itself ranked in the top five percent for lasting novelty.[5]

## Shapes that change the space

Matthew Barthet, Antonios Liapis and Georgios Yannakakis evolved buildings of 20 by 20 by 20 blocks for Minecraft. A network learned to describe the buildings, and the search looked for buildings that were far apart in that description. The network was then trained again on what had been found, which changed what counted as new. Keeping an archive of novel buildings for the training worked best. The authors saw no clear jump in how complex the structure of the buildings became, and the method leaves the insides empty.[6]

## Limits

The systems above meet different limits. Computing time cut short the runs of OMNI-EPIC that trained agents.[4] POET's authors expect their own walking world to run out of new courses that can be crossed.[2] The model in ASAL looks at single pictures, and its authors suggest models for video, which would take in how a world changes over time.[5]

In a game that must give the same world from the same seed on small computers, the search itself cannot run. What can be used is its product, such as an archive of challenges or a set of rules that was found before release. The method that fills such archives is [[quality diversity search|Background/Quality diversity search]].

## See also

- [[Curiosity and exploration in games|Background/Curiosity and exploration in games]]
- [[Difficulty and flow in games|Background/Difficulty and flow in games]]
- [[Procedural generation|Background/Procedural generation]]
- [[Dreamlike game worlds|Background/Dreamlike game worlds]]

## References

1. Hughes, E.; Dennis, M. D.; Parker-Holder, J.; et al. (2024). ["Position: Open-Endedness is Essential for Artificial Superhuman Intelligence"](https://proceedings.mlr.press/v235/hughes24a.html). *Proceedings of the 41st International Conference on Machine Learning*. 235: 20597–20616.
2. Wang, R.; Lehman, J.; Rawal, A.; et al. (2020). ["Enhanced POET: Open-Ended Reinforcement Learning through Unbounded Invention of Learning Challenges and their Solutions"](https://ar5iv.labs.arxiv.org/html/2003.08536). Authors' version of a paper at ICML 2020. Retrieved December 27, 2026.
3. Faldor, M.; Zhang, J.; Cully, A.; et al. (2025). ["OMNI-EPIC: Open-endedness via Models of human Notions of Interestingness with Environments Programmed in Code"](https://iclr.cc/virtual/2025/poster/29279). *ICLR 2025*.
4. Faldor, M.; Zhang, J.; Cully, A.; et al. ["OMNI-EPIC"](https://arxiv.org/html/2405.15568v3). Authors' version of the paper above. Retrieved December 27, 2026.
5. Kumar, A.; et al. (2025). ["Automating the Search for Artificial Life with Foundation Models"](https://arxiv.org/html/2412.17799v2). Preprint. Retrieved December 27, 2026.
6. Barthet, M.; Liapis, A.; Yannakakis, G. N. (2022). ["Open-Ended Evolution for Minecraft Building Generation"](https://ar5iv.labs.arxiv.org/html/2209.03108). Authors' version. Retrieved December 27, 2026.
