# Measuring generated music

---

In computer music, **measuring generated music** means giving numbers to what a music program makes: whether its pieces are good, whether they differ from each other, and whether they copy. No number replaces listeners. Numbers are still useful for watching a program from one version to the next, for finding outliers among thousands of pieces, and for deciding what is worth a listening test.

The measures fall into three groups. Some compare a set of generated pieces with a set of real ones, as the Fréchet Audio Distance does. Some look only at the generated set and ask how varied it is, as the Vendi Score does. Others score one piece at a time. Tests against human choices since 2023 show that the most used measure agrees poorly with listeners, that newer ones do better, and that all of them depend on the chosen reference and on the number of samples.

| **Measuring generated music** | |
|---|---|
| Field | Computer music; machine learning |
| Set against set | Fréchet distance; MAUVE divergence |
| Variety of one set | Vendi Score; number of different forms |
| One piece at a time | Trained raters; distance of each song |
| Agreement with listeners | FAD 0.14, MAD 0.62 (Kendall's tau, 2025) |
| Final judge | Listening tests |

**Contents**

- 1 Features and embeddings
- 2 A set against a set
  - 2.1 Fréchet distance
  - 2.2 Bias from small samples
  - 2.3 Newer distances
- 3 Variety
  - 3.1 The Vendi Score
  - 3.2 Expressive range
- 4 One piece at a time
- 5 What agrees with listeners
- 6 A practical set of measures
- 7 Limits
- 8 See also
- 9 References

## Features and embeddings

Every measure first turns music into numbers. For notes, the simplest are counted features: the pitch range, the number of different pitches, the share of notes in the key, the distribution of note lengths, the size of the chord vocabulary.[1] A 2025 survey by Alexander Lerch and colleagues warns that raw pitch numbers mean little, and that scale degrees, which count from the home note, say more.[1] For sound, most measures use embeddings, which are lists of some hundreds of numbers taken from inside a network that was trained for another task. The choice of network decides what the measure can hear.[2]

## A set against a set

### Fréchet distance

The Fréchet distance treats each set as a cloud of points and compares the two clouds by their centers and shapes. With means `m1`, `m2` and covariance matrices `S1`, `S2`, it is `|m1 - m2|^2 + trace(S1 + S2 - 2 (S1 S2)^(1/2))`.[2] With an embedding of sound it is called the Fréchet Audio Distance (FAD). A version for notes, the Fréchet Music Distance, uses an embedding that reads MIDI and ABC notation; it reacts to wrong pitches but hardly at all to changes in loudness. It is a preprint.[3]

### Bias from small samples

The distance is too large when the sets are small, and by how much depends on the program under test.[2] Random samples from a collection of 1,276 piano pieces, compared with the collection itself, should have a distance near 0. They scored 0.28 with 1,000 pieces, 1.62 with 500 and 11.14 with 100.[3] Azalea Gui and colleagues at Microsoft proposed a remedy: compute the distance at several sample sizes `N`, fit a straight line, and read off the value for an endless sample.[2] Two programs should at least be compared at the same sample size.

### Newer distances

MAUVE Audio Divergence (MAD), presented at the ISMIR conference in 2025, groups the points of both sets into clusters and compares how full each cluster is in each set. In tests with music made worse on purpose, by noise, wrong notes, lost context or less variety, it put the levels in the right order far better than FAD did (0.84 against 0.49 on average, where 1 is a perfect order). It kept working with 625 samples.[4]

## Variety

### The Vendi Score

The Vendi Score, by Dan Friedman and Adji Bousso Dieng, answers the question "how many really different pieces are in this set?" It needs only a function that says how alike two pieces are, from 0 to 1, and no reference set. Put these values for `n` pieces in a table `K`, divide by `n`, and take the eigenvalues `e(1)` to `e(n)`. The score is `exp(-sum of e(i) x ln e(i))`. It is `n` when no two pieces are alike and 1 when all are the same.[5] A set of 200 pieces with a score of 9 is about as varied as nine entirely different pieces.

*Vendi Score, in pseudocode[5]*

```text
K[i][j] = similarity(piece i, piece j), with K[i][i] = 1
e = eigenvalues of K / n
score = exp( - sum over e > 0 of e * ln(e) )
```

The similarity must be of a kind that gives no negative eigenvalues, such as the cosine of the angle between two feature lists. The cost grows with the cube of `n`. When each piece is a list of `d` features, the eigenvalues can be taken from a `d` by `d` table instead, which makes thousands of pieces easy.[5] Copies of one piece do not raise the score.

### Expressive range

Another view of variety is a map. Each piece becomes a point by two or more of its features, and the plot shows where the program crowds its output and what it never makes ([[Seeded variety that stays good|Background/Seeded variety that stays good]]). A count of different forms does the same for structure. In a study of 60,014 songs, human recordings had 6,020 different orders of sections, and two AI services 3,814 and 3,349.[6]

## One piece at a time

The Fréchet distance can also be taken between one song and the reference, which is a good way to find outliers. In a test on tracks labeled as classical piano, only one of ten random tracks fitted the label. After sorting by the distance of each song, all ten from the best end did.[3]

Trained raters go further and predict the score that people would give. MuQ-Eval, a preprint of 2026, puts a small network on top of a large one that is left as it was, and learned from 13,740 human ratings of 2,748 clips. It put 31 systems in nearly the same order as people did (a rank correlation of 0.96), and single clips less well (0.84). It hardly noticed changes of pitch or tempo, and it was tested only on the collection that it learned from.[7] A more general rater of sound quality, tested by others on 2,515 human choices, picked the clip that people preferred only 62% of the time at best, where chance is 50%.[8]

## What agrees with listeners

The same collection of human choices between seven open systems was used to test the distances. MAD ordered the systems with an agreement of 0.62, and FAD with its usual embedding reached 0.14, close to none.[4] In Microsoft's test with ten listeners, the usual embedding also followed neither sound quality nor musical quality, and two others did better.[2]

The questions put to listeners have no standard either. A 2026 study sorted 284 questions from papers of the ISMIR conference into six groups: rhythm, melody, sound, composition, structure and lyrics.[9] Lerch and colleagues advise against tests in which people guess whether a computer made the music as proof of quality, because these show only that a style was met.[1]

## A practical set of measures

The sources agree on several habits. More than one measure should be used, and the reference set should be the music that the program aims for, not a general one.[1][2] A measure that a program is tuned to reach stops being a good measure.[1] A program that copies its source scores well against a reference, so a test for copying belongs beside every distance.[1] For programs that write notes, counted features on scale degrees, a Vendi Score over a few hundred seeds and a map of two features give a view of variety that needs no network and gives the same numbers on each run.

## Limits

Measures of form and repetition are the weakest part of the field; the 2025 survey found no accepted one.[1] Embeddings carry the taste of their training data, so quiet, slow or unusual music may be far from every reference without being bad. Three of the measures here were read as preprints.[3][7][9]

## See also

- [[Listening tests|Background/Listening tests]]
- [[Audio feature extraction|Background/Audio feature extraction]]
- [[Structure in generated music|Background/Structure in generated music]]
- [[Checking generated worlds|Background/Checking generated worlds]]

## References

1. Lerch, A.; Arthur, C.; Bryan-Kinns, N.; et al. (2025). ["Survey on the Evaluation of Generative Models in Music"](https://arxiv.org/pdf/2506.05104). Authors' copy.
2. Gui, A.; Gamper, H.; Braun, S.; et al. (2024). ["Adapting Frechet Audio Distance for Generative Music Evaluation"](https://arxiv.org/html/2311.01616v2). *IEEE International Conference on Acoustics, Speech and Signal Processing*. Authors' copy.
3. Retkowski, J.; Stępniak, J.; Modrzejewski, M. (2025). ["Frechet Music Distance: A Metric For Generative Symbolic Music Evaluation"](https://arxiv.org/html/2412.07948v2). Preprint, not peer reviewed.
4. Huang, Y.; Novack, Z.; Saito, K.; et al. (2025). ["Aligning Text-to-Music Evaluation with Human Preferences"](https://arxiv.org/html/2503.16669v1). *Proceedings of the 26th International Society for Music Information Retrieval Conference*. Authors' copy.
5. Friedman, D.; Dieng, A. B. (2023). ["The Vendi Score: A Diversity Evaluation Metric for Machine Learning"](https://arxiv.org/html/2210.02410). *Transactions on Machine Learning Research*. Authors' copy.
6. Dalmazzo, D.; Cros Vila, L.; Casini, L.; et al. (2026). ["Data-Driven Analysis of Musical Form and Harmonic Structure in AI-Generated Popular Music: A Case Study with Suno and Udio"](https://doi.org/10.5334/tismir.348). *Transactions of the International Society for Music Information Retrieval*. 9 (1): 491–509. doi:10.5334/tismir.348.
7. Zhu, D.; Li, Z. (2026). ["MuQ-Eval: An Open-Source Per-Sample Quality Metric for AI Music Generation Evaluation"](https://arxiv.org/html/2603.22677v1). Preprint, not peer reviewed.
8. Zhang, H.; Liang, J.; Phan, H.; et al. (2025). ["From Aesthetics to Human Preferences: Comparative Perspectives of Evaluating Text-to-Music Systems"](https://arxiv.org/html/2504.21815). *IEEE International Workshop on Machine Learning for Signal Processing*. Authors' copy.
9. Silveira, J. C. S.; Morais, C. V. R.; Ferreira, L. N.; et al. (2026). ["Evaluating the Evaluation of Music Generation Models with Generative Psychometrics"](https://arxiv.org/pdf/2611.21809v1). *2nd Latin American Music Information Retrieval Workshop*. Authors' copy.
