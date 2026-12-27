# Learning taste from choices

---

**Learning taste from choices** is a way to find the settings that a person likes by showing a few examples and asking which is best, over and over. A program keeps a guess of what the person values, picks the next examples so that the answer teaches it most, and narrows in on a favorite. The method suits generators with several settings whose effect cannot be put into a formula, such as the look of a fluid animation or the mood of a tune. In research it is known as preferential Bayesian optimization.

People are better at comparing things than at giving each a mark. The cost is that each answer holds little information, so the choice of the next question matters. Published systems get to a satisfying result in roughly five to twenty rounds for up to a dozen settings. Far beyond twenty settings the basic method struggles. A person's answers also change from one session to the next, which sets a floor for any such search.

**Contents**

- 1 Principle
- 2 How many questions
- 3 Lines and grids instead of pairs
- 4 Music
- 5 Ranking a fixed set
- 6 How steady taste is
- 7 Limits
- 8 See also
- 9 References

## Principle

Eric Brochu, Nando de Freitas and Abhijeet Ghosh applied the idea in 2007 to choosing the look of a material. They note that people are good at comparing options, while ratings in numbers are often unreliable. The program assumes that every setting has a hidden value for the person and that similar settings have similar values. Each answer changes the guess of the values. The next pair is chosen where a clear improvement over the present favorite is likely, which mixes places that look good with places that are still unknown.[1] The authors stress that the aim is to find the best setting and not to learn the whole taste.[1] In 2010 Brochu, Tyson Brochu and de Freitas used the approach to set the parameters of generated fluid animations, where earlier sessions gave the program a better start.[2]

Raul Astudillo and others published a sharper rule for the next question in 2023: show the set of examples whose best member is expected to be as good as possible. In simulations of six tasks with four to seven settings it beat the other rules in all but one, and it also held up when the simulated person erred in 30 percent of the answers. Showing four examples at a time needed fewer rounds than showing two.[3]

## How many questions

In the first study, five people looked for the example of a material that matched a given one. With the program's choice of pairs it took 8.6 questions on average, against 18.4 with pairs that were spread evenly.[1] In a simulated test with six settings, 50 questions were not enough to find the best place. The authors wrote that more than 50 questions would be unacceptable in real use.[1]

## Lines and grids instead of pairs

A slider holds more than a pair. Yuki Koyama and others let people move one slider in 2017, along a line through the space of settings that the program picks, and then draw a new line through the best point. Their test used crowds of paid workers, with 15 rounds for each result. In simulations it came closer to the best result, and faster, than picking from two or four pictures.[4]

In 2020 Koyama, Issei Sato and Masataka Goto replaced the line by a plane, shown as a grid of pictures into which the person zooms four times. In a first study, six people adjusted the colors of photographs with 12 settings and were satisfied after 5.4 rounds on average, at about 15 seconds for each. One task in which the person was never satisfied is left out of the average. In simulations it did clearly better than the slider.[5] The authors doubt that a grid would work for sound, since sounds cannot be taken in at a glance.[5]

## Music

Yijun Zhou and others joined the method to a program that writes melodies in 2020. A network's space of melodies was squeezed to four numbers, and the person picked from four melodies in each round. In a simulation, about 20 rounds led close to a hidden target. Only two people, both beginners, tried it with their own pieces.[6]

Miguel Marcos and others searched a space of 256 numbers directly in 2025, by turning a much smaller space around in it at random. In a study with 16 people who rated generated pieces, listeners found new favorites 40 percent more often than with random pieces, and spent 18 percent less time on pieces that they did not like.[7]

## Ranking a fixed set

A related task is to put a fixed set of results in order. Comparing all pairs grows with the square of their number. Aliaksei Mikhailiuk and others choose each pair by how much it is expected to teach. In a simulation with 200 items, their method reached a given accuracy with about 7,100 comparisons, where one round of all pairs has 19,900.[8] In a preprint of 2025, Jack Webb and Lorenzo Picinali simulated sets of 8 to 32 sounds. They found that methods built on sorting give good rankings with little computing, and hold up well when answers are noisy, while knockout tournaments did no better than random pairs.[9] [[Listening tests|Background/Listening tests]] covers how such tests are run with people.

## How steady taste is

The same person does not always give the same answer twice. In a study of 2023 by Maria Pombo, Aenne Brielmann and Denis Pelli, 50 people rated the beauty of 75 pictures on a scale of seven points and then rated them again. The difference between the two ratings had a standard deviation of about 0.9 points. Memory of the first rating affected this only by about a tenth when there were nine or more pictures, but strongly when there was only one.[10]

Cathleen Pugach, Helmut Leder and Daniel Graham had 76 people rank small sets of pictures twice, two weeks apart. Even in the steadiest age group, young adults, each picture moved by about one place in eight on average. The authors advise caution with preferences that were measured only once.[11]

## Limits

- **Smooth settings only.** The methods of Koyama and others take settings that change by degrees, and not choices such as one font or another.[4][5]
- **Few settings.** The authors name many more than 20 settings as hard for this kind of search.[5]
- **Taste that moves.** The model takes the person's taste as fixed during the search.[5]
- **Small studies.** The studies with single users had 2 to 16 people.[1][5][6][7]

## See also

- [[Listening tests|Background/Listening tests]]
- [[Tuning games from feedback|Background/Tuning games from feedback]]
- [[Measuring variety|Background/Measuring variety]]
- [[Fitting a synthesizer to a sound|Background/Fitting a synthesizer to a sound]]
- [[Fitting a generator to examples|Background/Fitting a generator to examples]]

## References

1. Brochu, E.; de Freitas, N.; Ghosh, A. (2007). ["Active Preference Learning with Discrete Choice Data"](https://proceedings.nips.cc/paper_files/paper/2007/file/b6a1085a27ab7bff7550f8a3bd017df8-Paper.pdf). *Advances in Neural Information Processing Systems*.
2. Brochu, E.; Brochu, T.; de Freitas, N. (2010). ["A Bayesian Interactive Optimization Approach to Procedural Animation Design"](https://diglib.eg.org/handle/10.2312/SCA.SCA10.103-112). *Eurographics/ACM SIGGRAPH Symposium on Computer Animation*: 103–112. Abstract.
3. Astudillo, R.; Lin, Z. J.; Bakshy, E.; et al. (2023). ["qEUBO: A Decision-Theoretic Acquisition Function for Preferential Bayesian Optimization"](https://arxiv.org/pdf/2303.15746). *AISTATS 2023*. Authors' version. Retrieved December 27, 2026.
4. Koyama, Y.; Sato, I.; Sakamoto, D.; et al. (2017). ["Sequential Line Search for Efficient Visual Design Optimization by Crowds"](https://koyama.xyz/project/sequential_line_search/download/preprint.pdf). *ACM Transactions on Graphics*. Authors' version. Retrieved December 27, 2026.
5. Koyama, Y.; Sato, I.; Goto, M. (2020). ["Sequential Gallery for Interactive Visual Design Optimization"](https://www.koyama.xyz/project/sequential_gallery/download/author-version.pdf). *ACM Transactions on Graphics*. 39 (4): 88. Authors' version. Retrieved December 27, 2026.
6. Zhou, Y.; Koyama, Y.; Goto, M.; et al. (2020). ["Generative Melody Composition with Human-in-the-Loop Bayesian Optimization"](https://arxiv.org/pdf/2010.03190). *CSMC-MuMe 2020*. Authors' version. Retrieved December 27, 2026.
7. Marcos, M.; Mur-Labadia, L.; Martinez-Cantin, R. (2025). ["Random rotational embedding Bayesian optimization for human-in-the-loop personalized music generation"](https://pmc.ncbi.nlm.nih.gov/articles/PMC12637961/). *PLoS One*. 20 (11): e0335853. doi:10.1371/journal.pone.0335853.
8. Mikhailiuk, A.; Wilmot, C.; Perez-Ortiz, M.; et al. (2020). ["Active Sampling for Pairwise Comparisons via Approximate Message Passing and Information Gain Maximization"](https://arxiv.org/pdf/2004.05691). Authors' version. Retrieved December 27, 2026.
9. Webb, Jack; Picinali, Lorenzo (2025). ["Optimal Pairwise Comparison Procedures for Subjective Evaluation"](https://arxiv.org/html/2508.17840v1). Preprint. Retrieved December 27, 2026.
10. Pombo, M.; Brielmann, A. A.; Pelli, D. G. (2023). ["The intrinsic variance of beauty judgment"](https://pmc.ncbi.nlm.nih.gov/articles/PMC10167148). *Attention, Perception, & Psychophysics*. 85: 1355–1373. doi:10.3758/s13414-023-02672-x.
11. Pugach, C.; Leder, H.; Graham, D. J. (2017). ["How Stable Are Human Aesthetic Preferences Across the Lifespan?"](https://pmc.ncbi.nlm.nih.gov/articles/PMC5449452). *Frontiers in Human Neuroscience*. 11: 289. doi:10.3389/fnhum.2017.00289.
