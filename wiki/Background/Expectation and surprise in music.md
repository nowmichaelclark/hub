# Expectation and surprise in music

---

In music psychology and information theory, **expectation and surprise in music** are measured with probabilities. A model that has learned from other music gives each possible next note a probability. A note that the model thought unlikely is a surprise, and a moment when many notes are about equally likely is uncertain. Surprise is called information content, and uncertainty is called entropy. Both are counted in bits.

The best-known model of this kind, IDyOM, joins what a listener knows from years of music with what the piece has taught so far. Its numbers follow listeners' own ratings closely. Several experiments since 2019 found that liking peaks at a middle level of surprise, that the best level depends on how uncertain the moment is, and that it differs from person to person. Since 2024 programs have also used the measure in the other direction, to generate music that follows a given curve of surprise.

| **Expectation and surprise in music** | |
|---|---|
| Field | Music psychology; information theory |
| Surprise of one note | Information content, `-log2 p` |
| Uncertainty before a note | Entropy, `-sum p log2 p` |
| Unit | Bits |
| Main model | IDyOM (Marcus Pearce) |
| Shape of liking | Often an inverted U |
| Largest recent study | Mas-Herrero and Marco-Pallarés (*PNAS*, 2025) |

**Contents**

- 1 Definitions
- 2 The IDyOM model
  - 2.1 Two memories
  - 2.2 Several views of one note
  - 2.3 Memory that fades
- 3 A small version of the model
- 4 Evidence from listeners
- 5 Surprise and pleasure
  - 5.1 The inverted U
  - 5.2 Surprise and uncertainty together
  - 5.3 Differences between people
- 6 Generating music with a curve of surprise
- 7 Surprise measured from sound
- 8 Limits
- 9 See also
- 10 References

## Definitions

The information content of a note with probability `p` is `IC = -log2 p`. A note that was certain carries 0 bits, one with an even chance carries 1 bit, and one with a chance of 1 in 16 carries 4 bits. The entropy of the moment before the note is the average information content over all possible notes, `H = -sum of p(x) x log2 p(x)`. It is largest, `log2 n`, when all `n` notes are equally likely.[1] Entropy belongs to the listener's state before the note, and information content belongs to the note that comes.[1] The two measures differ in use: a cadence that ends as expected in a tense, open passage has high entropy before it and low information content.

## The IDyOM model

### Two memories

IDyOM, short for Information Dynamics of Music, learns by counting. It is a Markov model whose context has no fixed length: for each note it chooses how far to look back, and it mixes the predictions of the shorter contexts into those of the longer ones.[2] It has two parts. The long-term model is trained on a large body of music in a style, as a stand-in for a lifetime of listening. The short-term model starts empty with each piece and learns the piece's own habits.[2] The two sets of probabilities are joined with a weighted geometric mean.[1] The weights follow entropy, so a part that is more certain counts for more.[2]

### Several views of one note

The model does not predict only from the names of notes. It can treat a melody as a string of intervals, of scale degrees, or of ratios between note lengths, and join the predictions of each view. A common setting pairs the pitch interval with the scale degree.[1][2] This lets a tune learned in one key help to predict a tune in another.

### Memory that fades

A version from 2020, PPM-Decay, lets old counts fade. In the setting that fitted listeners best, a pattern keeps its full weight while it is among the last 15 tones, drops to 0.6 on leaving that buffer, and then loses half of its weight every 3.5 seconds. Without the fading, the model found new repeating patterns after 6.2 tones on average, while people needed 12.9.[3] A fading made of exponentials needs only one or a few counters for each pattern, each multiplied by a fixed factor at every step, so its cost does not grow with the length of the piece.[3]

## A small version of the model

The core of such a model is a table of counts. For a context `s`, let `N(s, y)` be how often `y` followed `s`, and let `s'` be the context with its oldest note removed. A smoothed probability is `P(y | s) = w(s) x N(s, y) / N(s) + (1 - w(s)) x P(y | s')`, where `w(s)` is a weight between 0 and 1.[4] The empty context ends the chain, below which every note has the same probability.

*Surprise of each note of a tune, in pseudocode*

```text
P(y, s):                       s: the last k notes, k = 0 .. K
  if s is "below empty": return 1 / alphabet_size
  back = P(y, s without its oldest note)
  n = total count of s in the table
  if n == 0: return back
  t = number of different notes seen after s
  w = n / (n + t)              more evidence, more weight
  return w * N(s, y) / n + (1 - w) * back

for each note y with the K notes before it as s:
  p_long  = P(y, s) with counts from the style
  p_short = P(y, s) with counts from this piece so far
  combine the two, then IC = -log2(p)
  add y to the counts of this piece, for all k
```

The weight in the pseudocode is one simple choice, by which a context seen many times with few different followers is trusted more. The published models use this family of methods with several such rules.[3] The work for one note is `K` table reads for each possible note, which is small enough to run while music plays.

## Evidence from listeners

Listeners' ratings follow the numbers. In a review by Pearce, information content explained up to 83% of the variance in listeners' expectations of pitch, and 85% of the variance in how well sequences were remembered in one experiment with artificial material.[2] In a 2014 study of 34 people, average ratings of unexpectedness and the model's information content had a rank correlation of 0.70. The fit was closer for musicians than for other listeners.[1] Trained on Western and Chinese folk songs, two versions of the model told the songs of the two cultures apart in 98.5% of cases, by asking which version was less surprised.[2]

## Surprise and pleasure

### The inverted U

Benjamin Gold and colleagues played 55 real melodies to 43 people in 2019. Liking was highest for melodies of middle information content and fell toward both ends, and the same held for entropy. In a second experiment 27 people heard 12 of the melodies seven times. Liking fell with each hearing, but the middle stayed the favorite.[5] The authors note that very simple melodies were rare in their set, so the lower end is less certain.[5] A follow-up in 2023 with 24 people, who moved a joystick while they listened, found the arch for uncertainty, but for surprise it found only a steady fall.[6]

### Surprise and uncertainty together

Vincent Cheung and colleagues studied about 80,000 chords from American hit songs in 2019. A chord was pleasant in two cases: when it surprised the listener at a moment of low uncertainty, or when it came as expected at a moment of high uncertainty.[7] The 2023 study found the same saddle: people preferred low uncertainty with middle surprise, or high uncertainty with low surprise.[6]

A larger study appeared in the *Proceedings of the National Academy of Sciences* in 2025. Ernest Mas-Herrero and Josep Marco-Pallarés had 144 people, and then 262 others, choose between pairs of short melodies. The melodies were picked so that surprise and uncertainty did not go together, 15 from each of 16 combinations. The arch for surprise was clear, and its peak moved to higher surprise as the uncertainty rose.[8] The result does not fully match the earlier ones, in which high uncertainty favored low surprise.[6][8]

### Differences between people

In the same study each person had a favorite level of surprise, which stayed fairly stable over six months (a reliability of 0.67). People who liked jazz had higher favorite levels. The level also predicted, weakly but in both groups, how much a person liked excerpts of real sonatas.[8] In the 2019 study, people with better musical ears had sharper peaks.[5]

## Generating music with a curve of surprise

In 2024 Mathias Rose Bjare, Stefan Lattner and Gerhard Widmer turned the measure around. Their program takes a target curve of information content over time and writes piano music that follows it. From the music so far, it generates many short continuations, measures the surprise of each with a second model, keeps the one whose curve is closest to the target, and repeats. To turn separate notes into a curve, each note's surprise is spread over the next two seconds with a falling weight.[9]

The error fell as more continuations were tried and leveled off at about 64. The settings used with listeners were 128 continuations of 0.3 seconds each.[9] The program also raises or lowers the randomness of its choices to suit the target. In a test with 29 people, listeners matched generated pieces to one of five curve shapes better than chance, with a score of 0.52 against 0.2 for guessing.[9] A step up was the easiest to hear. In piano performances, the measured surprise rose with note density, with tension in the harmony and with irregular rhythm.[9]

*The search for one piece, in pseudocode[9]*

```text
music = empty
repeat until the length is reached:
  make k continuations of about 0.3 s from the generator
  for each: error = sum over time of |target(t) - IC(t)|,
            measured on the music so far plus the new part
  music = the continuation with the smallest error
```

The method needs only a generator that can continue a piece and a model that gives probabilities. A Markov model can fill both parts.

## Surprise measured from sound

Work since 2024 estimates surprise from recordings instead of notes. In a paper for the ISMIR conference of 2025, Bjare and colleagues read it from audio models that work on a compressed form of the sound. Adding some noise to the sound first helped the measure to ignore tone color. The agreement with IDyOM on pitch was still low, with rank correlations of 0.26 at best, and the peaks of the curve found section boundaries only poorly.[10]

## Limits

Most experiments used single-line Western melodies and Western listeners.[5][8] The numbers of a study depend on the music that the model learned from, so the best level of surprise cannot be moved from one model to another. The arch does not appear in every experiment.[6] The measure says nothing about tone color or loudness, and Pearce lists harmony and music in several voices as areas where the work was still in progress in 2018.[2]

## See also

- [[Melody|Background/Melody]]
- [[Pink noise and smooth randomness|Background/Pink noise and smooth randomness]]
- [[Constrained Markov models in music|Background/Constrained Markov models in music]]
- [[Music, emotion and words|Background/Music, emotion and words]]
- [[Balance and evenness in rhythm|Background/Balance and evenness in rhythm]]

## References

1. Hansen, N. C.; Pearce, M. T. (2014). ["Predictive uncertainty in auditory sequence processing"](https://pmc.ncbi.nlm.nih.gov/articles/PMC4171990). *Frontiers in Psychology*. 5: 1052. doi:10.3389/fpsyg.2014.01052.
2. Pearce, M. T. (2018). ["Statistical learning and probabilistic prediction in music cognition: mechanisms of stylistic enculturation"](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC6849749/). *Annals of the New York Academy of Sciences*. doi:10.1111/nyas.13654.
3. Harrison, P. M. C.; Bianco, R.; Chait, M.; et al. (2020). ["PPM-Decay: A computational model of auditory prediction with memory decay"](https://pmc.ncbi.nlm.nih.gov/articles/PMC7668605). *PLOS Computational Biology*. 16 (11): e1008304. doi:10.1371/journal.pcbi.1008304.
4. Pachet, François (2026). ["Exact Regular-Constrained Variable-Order Markov Generation via Sparse Context-State Belief Propagation"](https://arxiv.org/pdf/2605.07839). Author's copy of a paper at NeurIPS 2026.
5. Gold, B. P.; Pearce, M. T.; Mas-Herrero, E.; et al. (2019). ["Predictability and Uncertainty in the Pleasure of Music: A Reward for Learning?"](https://pmc.ncbi.nlm.nih.gov/articles/PMC6867811). *The Journal of Neuroscience*. 39 (47): 9397–9409. doi:10.1523/JNEUROSCI.0428-19.2019.
6. Gold, B. P.; Pearce, M. T.; McIntosh, A. R.; et al. (2023). ["Auditory and reward structures reflect the pleasure of musical expectancies during naturalistic listening"](https://pmc.ncbi.nlm.nih.gov/articles/PMC10625409/). *Frontiers in Neuroscience*. doi:10.3389/fnins.2023.1209398.
7. Cheung, V. K. M.; Harrison, P. M. C.; Meyer, L.; et al. (2019). ["Uncertainty and surprise jointly predict musical pleasure and amygdala, hippocampus, and auditory cortex activity"](https://cms.mus.cam.ac.uk/publications/cheung-uncertainty-surprise/). *Current Biology*. 29 (23): 4084–4092. doi:10.1016/j.cub.2019.09.067.
8. Mas-Herrero, E.; Marco-Pallarés, J. (2025). ["Predictive processes shape individual musical preferences"](https://pmc.ncbi.nlm.nih.gov/articles/PMC12304940/). *Proceedings of the National Academy of Sciences*. 122 (29): e2500494122. doi:10.1073/pnas.2500494122.
9. Bjare, M. R.; Lattner, S.; Widmer, G. (2024). ["Controlling Surprisal in Music Generation via Information Content Curve Matching"](https://arxiv.org/html/2408.06022v1). *Proceedings of the 25th International Society for Music Information Retrieval Conference*. Authors' copy.
10. Bjare, M. R.; Lattner, S.; Widmer, G. (2025). ["Estimating Musical Surprisal from Audio in Autoregressive Diffusion Model Noise Spaces"](https://arxiv.org/html/2508.05306v1). *Proceedings of the 26th International Society for Music Information Retrieval Conference*. Authors' copy.
