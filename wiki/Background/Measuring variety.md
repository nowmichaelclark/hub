# Measuring variety

---

**Measuring variety** in procedural generation means putting numbers on how different the results of a generator are from each other. A count of possible results says little, because a generator can make a billion things that all feel alike. Kate Compton, who worked on the planets of Spore, calls this the problem of ten thousand bowls of oatmeal: each bowl is unique in mathematics, and nobody can tell them apart.

The oldest common tool is expressive range analysis, which plots many results on two measures and looks at the shape of the cloud. Later work asks which measures to plot, how to sum up variety in one number, and which computed measures agree with people. A study of 2024 found that an image model trained on human judgments came closest to human eyes, and that a plain count of tile kinds was the best cheap measure, in two tile games. A theorem of 2023 explains why size alone is cheap: making more results needs almost no knowledge in the generator, while making richer ones does.

**Contents**

- 1 Size and sameness
- 2 Expressive range
- 3 Choice of measures
- 4 One number for variety
- 5 Agreement with people
- 6 Steering a generator
- 7 Limits
- 8 See also
- 9 References

## Size and sameness

In a talk at the Game Developers Conference, reported in 2017, Compton took up the problem of the ten thousand bowls of oatmeal and said that what counts is whether players can tell results apart, not whether the results differ in mathematics. Her rule of thumb for whether a player would notice an object was to ask whether anyone would write fan fiction about it.[1] Rogelio Cardona-Rivera named the same fault the kaleidoscope effect in 2017: each picture in a kaleidoscope is new, yet the rule behind them is grasped at once, and after that they stop being interesting. He suggested the tools of psychophysics, such as the smallest difference that a person notices, to find out which changes count.[2]

Younès Rabii and Michael Cook gave the problem a mathematical form in 2023. They used Kolmogorov complexity, the length of the shortest program that makes a given thing. For a generator that turns inputs of a fixed length into results, each different, they compared three quantities: the length of the generator's code, the number of possible results, and the complexity of the most complex result.[3] That complexity is at least the logarithm of the number of results, and at most the same logarithm plus the length of the code. A generator can therefore grow its number of results by mixing more random parts, with no added code, but it then tends toward noise. To make fewer, richer results it needs more code, which in the authors' reading stands for knowledge about design. Their short form is that oatmeal is cheap.[3] The paper is a theoretical one, illustrated with examples and not tested in experiments.[3]

## Expressive range

Expressive range analysis comes from Gillian Smith and Jim Whitehead, who proposed it in 2010; the original study is described in [[Seeded variety that stays good|Background/Seeded variety that stays good]]. It has three steps: make many results, score each on chosen measures, and draw the scores.[4] The usual drawing is a two-dimensional histogram of two measures.[5] Peaks show what the generator makes most often, and empty areas show what it never makes.

The tool Danesh, by Michael Cook, Jeremy Gow and Simon Colton, ran a generator 2,000 times for each picture. It could also change the generator's settings at random, within limits that the user sets, and draw what the generator could make beside what it makes now. In a third mode it searched for settings that hit wanted scores. In a first test, simple hill climbing scored about as well as an evolutionary search, in 70 seconds against 230 to 408.[5] The authors named speed as an open problem, because each picture needs thousands of runs.[5]

## Choice of measures

Two measures that rise and fall together waste one axis of the plot. Oliver Withington and Laurissa Tokarchuk proposed three tests for a pair: good levels should be spread over the whole plot, the two measures should not be correlated, and together they should track the measures that were left out.[6] They ranked all 153 pairs of 18 measures on 9,015 Super Mario Bros. levels, the only game in the study. Of the 20 best pairs, 15 joined a measure of the layout, such as how dense it is, with one from a program that played the level, such as its number of jumps.[6]

Josiah Boucher, Gillian Smith and Yunus Doğan Telliel sorted the approaches in 2024 along five axes, such as measuring the product against measuring the process, or numbers against descriptions. They noted that many traditional approaches use numbers and automatic processing, and that descriptions and subjective judgments are used less.[4] A review by Withington, Michael Cook and Tokarchuk of 86 new level generators found that only 11 comparisons were made with an earlier system. In 47 of the works the team made its own game, or at least its own way of representing levels, so results are hard to compare.[7]

## One number for variety

The Vendi score, by Dan Friedman and Adji Bousso Dieng, turns a set of results and a measure of similarity into an effective number of different things.[8] It builds the table of similarities between all pairs, takes the eigenvalues of that table divided by the number of results, and raises e to the power of their entropy. A set of n results with nothing in common scores n, and n copies of one result score one.[8] Ecologists use effective numbers for species in the same sense.

The score needs no reference set, which suits generators that copy nothing. It has two weak points that the authors state. Random noise scores high, so a measure of quality has to stand beside it, and everything depends on the chosen similarity.[8] The cost grows with the cube of the number of results in general, and only in proportion to that number when each result is described by a short list of numbers.[8]

## Agreement with people

Sebastian Berns and others tested in 2024 which computed similarities agree with human ones. They showed 456 people groups of three levels from Candy Crush Saga and The Legend of Zelda and asked which of two levels was more like the third.[9] Two image models, DreamSim and CLIP, came closest to the answers. Next came tile frequencies, a plain count of how often each kind of tile occurs. Measures of symmetry did badly, and patterns of several tiles did worse the larger they were.[9] The authors recommend DreamSim for work before release and tile frequencies inside a running game.[9]

When they asked four small groups, eight people in all, to name what the differences were, people spoke of shape, symmetry, complexity, color and brightness, and also of difficulty and theme, which none of the measures covers.[9] DreamSim itself was trained on about 20,000 groups of three pictures for which all human raters gave the same answer. Its makers found that it weighs foreground objects and color more than background.[10]

People also judge what they are told. Bazzaz and Cooper asked 142 players in a study of 2026 to say whether levels of Super Mario Bros. and Sokoban were made by a person or by a program. The answers were right 53 percent of the time, not significantly better than chance. Levels that players believed to be made by a person were rated more fun and better designed, whoever had made them.[11]

## Steering a generator

Measures can also drive the generator. Bazzaz and Cooper divided a plane of density and difficulty into cells and asked a constraint solver for levels in each cell in turn. They report that this covered more of the plane than making levels at random did, and name a family of search methods called quality diversity as their inspiration. The test used Super Mario Bros. only.[12]

Compton described a simpler form from Spore: she looked through many planets, kept a list of the seeds that gave good ones and dropped the rest.[1]

## Limits

No measure covers all of variety. A survey of 184 papers, a preprint by Yuchen Li and others, comes to that conclusion and says that the link between computed variety and what players feel is still little studied.[13] The study of Berns and others used two flat tile games and 17 levels in each condition, so its order of measures may not hold for three-dimensional worlds.[9] Withington and his co-authors warn that a fitness score gives at best a partial view of quality.[7]

## See also

- [[Checking generated worlds|Background/Checking generated worlds]]
- [[Curiosity and exploration in games|Background/Curiosity and exploration in games]]
- [[Constraint-based generation|Background/Constraint-based generation]]
- [[Comparing rendered images|Background/Comparing rendered images]]
- [[Listening tests|Background/Listening tests]]
- [[Measuring terrain realism|Background/Measuring terrain realism]]

## References

1. Cross, Katherine (February 27, 2017). ["Practical procedural generation for everyone"](https://gamedeveloper.com/design/practical-procedural-generation-for-everyone-). *Game Developer*. Retrieved December 27, 2026.
2. Cardona-Rivera, Rogelio E. (2017). ["Cognitively-Grounded Procedural Content Generation"](https://cdn.aaai.org/ocs/ws/ws0286/15083-68458-1-PB.pdf). *AAAI-17 Workshop on What's Next for AI in Games?*: 1027–1028.
3. Rabii, Younès; Cook, Michael (2023). ["Why Oatmeal is Cheap: Kolmogorov Complexity and Procedural Generation"](https://pyrofoux.github.io/why-oatmeal-is-cheap/why_oatmeal_is_cheap_fdg2023.pdf). *Foundations of Digital Games 2023*. doi:10.1145/3582437.3582484.
4. Boucher, J.; Smith, G.; Telliel, Y. D. (2024). ["Axes of Characterizing Generative Systems: A Taxonomy of Approaches to Expressive Range Analysis"](https://ceur-ws.org/Vol-3926/paper9.pdf). *11th Experimental Artificial Intelligence in Games Workshop*. CEUR Workshop Proceedings. Retrieved December 27, 2026.
5. Cook, M.; Gow, J.; Colton, S. ["Danesh: Helping Bridge The Gap Between Procedural Generators And Their Output"](https://eprints-gro.gold.ac.uk/18951/1/Cook_PCG2016.pdf). Goldsmiths, University of London. Retrieved December 27, 2026.
6. Withington, Oliver; Tokarchuk, Laurissa (2023). ["The Right Variety: Improving Expressive Range Analysis with Metric Selection Methods"](https://doi.org/10.1145/3582437.3582453). *Foundations of Digital Games 2023*. doi:10.1145/3582437.3582453.
7. Withington, O.; Cook, M.; Tokarchuk, L. (2024). ["On the Evaluation of Procedural Level Generation Systems"](https://arxiv.org/html/2404.18657v1). *Foundations of Digital Games 2024*. Retrieved December 27, 2026.
8. Friedman, Dan; Dieng, Adji Bousso (July 2023). ["The Vendi Score: A Diversity Evaluation Metric for Machine Learning"](https://arxiv.org/html/2210.02410v2). *Transactions on Machine Learning Research*. Retrieved December 27, 2026.
9. Berns, S.; Volz, V.; Tokarchuk, L.; et al. (2024). ["Not All the Same: Understanding and Informing Similarity Estimation in Tile-Based Video Games"](https://arxiv.org/pdf/2402.18728). *CHI '24*. Retrieved December 27, 2026.
10. Fu, S.; et al. (2023). ["DreamSim: Learning New Dimensions of Human Visual Similarity using Synthetic Data"](https://proceedings.neurips.cc/paper_files/paper/2023/hash/9f09f316a3eaf59d9ced5ffaefe97e0f-Abstract.html). *Advances in Neural Information Processing Systems*. Retrieved December 27, 2026.
11. Bazzaz, Mahsa; Cooper, Seth (2026). ["Playing the Imitation Game: How Perceived Generated Content Shapes Player Experience"](https://arxiv.org/pdf/2602.14254). *CHI '26*. Retrieved December 27, 2026.
12. Bazzaz, M.; Cooper, S. (2025). ["Level Generation with Constrained Expressive Range"](https://doi.org/10.1145/3723498.3723845). *FDG '25*. doi:10.1145/3723498.3723845.
13. Li, Y.; Wang, Z.; Zhang, Q.; et al. (2025). ["Measuring Diversity of Game Scenarios"](https://arxiv.org/pdf/2404.15192). Preprint, not peer reviewed in the version read. Retrieved December 27, 2026.
