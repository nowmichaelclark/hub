# Quality diversity search

---

**Quality diversity search** is a family of search methods that looks for many good results that differ from each other, instead of one best result. The user names a few features that matter, such as how hard a level is and how open it is. The method then tries to find the best example for every combination of them, and it hands back a map filled with results. The best-known method is MAP-Elites, by Jean-Baptiste Mouret and Jeff Clune.

In procedural generation it serves two purposes. It fills a library with varied content before a game is released, and it shows what a generator can and cannot do. It needs thousands of trials, so it usually runs during development and not while a game is played.

**Contents**

- 1 Principle
- 2 Algorithms
- 3 Use for game content
- 4 Choice of features
- 5 Teaching a fast generator
- 6 Cost and repeatability
- 7 See also
- 8 References

## Principle

An ordinary optimizer returns one best result, and all its copies drift toward the same answer. A quality diversity method keeps an archive. A new result enters if it is unlike everything in the archive, or if it beats the results that are like it.[1] The difference is measured in features of the result, such as the length of a path, and not in the numbers that encode it. The authors of a 2020 overview, a preprint, describe the aim as lighting up the space of possible behaviors.[1]

Two scores describe an archive. Coverage is the share of it that is filled. The other measures how good the stored results are.[1]

## Algorithms

MAP-Elites divides each feature into steps, which gives a grid. It fills some cells with random results and then repeats four steps: take a stored result at random, change it a little, score it, and put it into its cell if the cell is empty or holds something worse.[2] The authors compared it with ordinary evolution, with novelty search and with random trials. On neural networks it did better on every measure. On simulated soft robots it covered more of the grid, but its best result was not better, and it was worse on one measure. They called the paper a preliminary draft.[2]

Novelty search, an older method, rewards results only for being far from earlier ones and ignores quality.[3] CMA-ME, by Matthew Fontaine and others, joins MAP-Elites to a strong optimizer for decimal numbers that learns in which directions changes pay off. Its authors report that it more than doubled the scores of MAP-Elites on standard tests, and found better and more varied strategies for the card game Hearthstone.[4]

Games add hard limits, since a level that cannot be finished is worthless. Constrained versions keep two groups of candidates. The broken ones are pushed toward being valid, and the valid ones toward being different and good.[3]

## Use for game content

A review of 2019 by Daniele Gravina and others lists Mario scenes, card decks, maps, weapons, spaceships and dungeons made this way.[3] In one example, Ahmed Khalifa and others evolved patterns of bullets for shooting games. Their grid had three features of 11 steps each: how much the player must move, how close the bullets come, and how much of the screen they fill. Programs with quick or slow reactions played the levels. Each of nine runs took 24 hours, and the first feature turned out to be the only one that followed difficulty.[5]

Sam Earle and others searched for generators instead of levels. Each cell of their archive held a [[neural cellular automaton|Background/Neural cellular automata]] that makes many levels of one kind.[6]

A benchmark of 12 generation problems, published in 2025, shows that ordinary search is not enough for all of them. Its three simple baselines often solved small problems, and never found a valid result for Super Mario Bros. or Lode Runner.[7]

## Choice of features

The result depends on the features that the user picks, and difference in a feature need not be difference to a person. Li Ding and others let people decide. In their preprint a person sees one result and picks which of two others is more like it, and the features are learned from many such answers. On a simulated robot arm the learned features came close to the correct ones when all results of the search were counted, and fell well short when only the final archive was.[8] The same question was put to players about game levels in work described in [[Measuring variety|Background/Measuring variety]].

For text, language models can do both the changing and the judging. Herbie Bradley and others used them on creative writing in 2024. The method covered more of the wanted range with good texts than simpler methods, and the model's judgments agreed reasonably with those of people.[9]

## Teaching a fast generator

The slow search can train a fast maker. Konstantinos Sfikas and others built a set of a million small strategy maps with quality diversity search in 2025 and trained a small network on it. The network's maps were valid in 88 to 94 percent of cases, against 40 to 45 percent for the results of the search, and nearly all were new. They were less varied than the set that it learned from, by up to 17 percent. Making a valid map took about six milliseconds.[10] The maps had only 64 tiles, and the authors advise testing each one before a player sees it.[10]

## Cost and repeatability

The cost is the number of trials times the cost of scoring one. Reported runs go from 25 minutes for a million small maps[10] to days on a computer with 48 processor cores[6]. When each score needs a program to play the level, that play takes most of the time.

The finished archive is plain data. A game that ships it and picks from it with a seed gives every player the same content, whatever the search itself did.

## See also

- [[Procedural generation|Background/Procedural generation]]
- [[Seeded variety that stays good|Background/Seeded variety that stays good]]
- [[Checking generated worlds|Background/Checking generated worlds]]
- [[Open-ended generation|Background/Open-ended generation]]

## References

1. Chatzilygeroudis, K.; Cully, A.; Vassiliades, V.; et al. (2020). ["Quality-Diversity Optimization: a novel branch of stochastic optimization"](https://ar5iv.labs.arxiv.org/html/2012.04322). Preprint. Retrieved December 27, 2026.
2. Mouret, Jean-Baptiste; Clune, Jeff (2015). ["Illuminating search spaces by mapping elites"](https://ar5iv.labs.arxiv.org/html/1504.04909). Preprint. Retrieved December 27, 2026.
3. Gravina, D.; Khalifa, A.; Liapis, A.; et al. (2019). ["Procedural Content Generation through Quality Diversity"](https://www.antoniosliapis.com/articles/pcgqd.php). *IEEE Conference on Games*. Retrieved December 27, 2026.
4. Fontaine, M. C.; Togelius, J.; Nikolaidis, S.; et al. (2020). ["Covariance matrix adaptation for the rapid illumination of behavior space"](https://digitalcommons.njit.edu/fac_pubs/5205). *GECCO 2020*: 94–102. doi:10.1145/3377930.3390232.
5. Khalifa, A.; Lee, S.; Nealen, A.; et al. (2018). ["Talakat: Bullet Hell Generation through Constrained Map-Elites"](https://ar5iv.labs.arxiv.org/html/1806.04718). *GECCO '18*. doi:10.1145/3205455.3205470.
6. Earle, S.; Snider, J.; Fontaine, M. C.; et al. ["Illuminating Diverse Neural Cellular Automata for Level Generation"](https://arxiv.org/pdf/2109.05489). Authors' version. Retrieved December 27, 2026.
7. Khalifa, A.; Gallotta, R.; Barthet, M.; et al. (2025). ["The Procedural Content Generation Benchmark: An Open-source Testbed for Generative Challenges in Games"](https://antoniosliapis.com/papers/the_procedural_content_generation_benchmark_an_open-source_testbed_for_generative_challenges_in_games.pdf). *FDG '25*. doi:10.1145/3723498.3723794.
8. Ding, L.; Zhang, J.; Clune, J.; et al. (2023). ["Quality Diversity through Human Feedback: Towards Open-Ended Diversity-Driven Optimization"](https://ar5iv.labs.arxiv.org/html/2310.12103). Preprint. Retrieved December 27, 2026.
9. Bradley, H.; Dai, A.; Teufel, H.; et al. (2024). ["Quality-Diversity through AI Feedback"](https://proceedings.iclr.cc/paper_files/paper/2024/hash/5b9bef4eae0f574cedbf9f4bf29d8ae7-Abstract-Conference.html). *International Conference on Learning Representations*: 21036–21147.
10. Sfikas, K.; Liapis, A.; Yannakakis, G. N. (2025). ["Diverse Level Generation via Machine Learning of Quality Diversity"](https://www.antoniosliapis.com/papers/diverse_level_generation_via_machine_learning_of_quality_diversity.pdf). *FDG '25*. doi:10.1145/3723498.3723843.
