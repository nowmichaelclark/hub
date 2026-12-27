# Balance and evenness in rhythm

---

In music theory and perception research, **balance and evenness** are two numbers that describe how the beats of a repeating rhythm are spread around its cycle. The rhythm is drawn on a circle, one turn for each repeat. It is balanced when the center of gravity of its beats lies at the center of the circle, and even when the beats lie at nearly equal distances. Both numbers come from the Fourier transform of the beat positions. A third number, the entropy of the gaps between beats, measures how predictable the lengths are, and a fourth, the syncopation index, measures how far a rhythm works against its meter.

A steady pulse scores highest on balance and evenness, and so do some uneven patterns, which makes the two useful for finding rhythms that are irregular but still hold together. A study of 1,252 rhythms found that balance, evenness and entropy each affect what people like and remember. Two constructions, sums of regular polygons and well-formed rhythms, make endless new patterns of this kind from a few whole numbers.

| **Balance and evenness in rhythm** | |
|---|---|
| Field | Music theory; music perception |
| Balance | 1 minus the length of the mean beat vector |
| Evenness | Size of the next Fourier coefficient |
| Gap entropy | Shannon entropy of the lengths between beats, in bits |
| Syncopation index | Longuet-Higgins and Lee (1984) |
| Constructions | Polygons; well-formed rhythms |
| Main study | Milne and Herff, *Cognition* (2020) |

**Contents**

- 1 Beats on a circle
- 2 The four measures
  - 2.1 Balance
  - 2.2 Evenness
  - 2.3 Entropy of the gaps
  - 2.4 Syncopation
- 3 Making new rhythms
  - 3.1 Balanced rhythms from polygons
  - 3.2 Well-formed rhythms
- 4 Evidence
  - 4.1 Liking and memory
  - 4.2 Groove
  - 4.3 Tapping along
- 5 Cost and repeatability
- 6 Limits
- 7 See also
- 8 References

## Beats on a circle

A rhythm that repeats has `K` beats at the positions `x(0)` to `x(K-1)`, in rising order, each a share of the cycle between 0 and 1. Each beat becomes a point on a circle of radius 1, the complex number `z(k) = e^(2 pi i x(k))`. The Fourier transform of these `K` points is `F(t) = (1/K) x sum over k of z(k) x e^(-2 pi i t k / K)`.[1] The same picture works for scales, with one octave as the full turn, so the measures compare rhythms and scales alike.[2]

## The four measures

### Balance

Balance is `1 - |F(0)|`. The number `F(0)` is the average of the beat points, which is the center of gravity of the rhythm. If all beats fall together, balance is 0. If the center of gravity is the center of the circle, balance is 1, and the rhythm is called perfectly balanced.[1] Beats of different strength can be given weights, and the average is then a weighted one. Among chords, an augmented triad has a balance of 1.000, a major triad 0.827, and three neighboring semitones only 0.089.[2]

### Evenness

Evenness is `|F(1)|`. It is 1 only when all gaps are equal, and it falls as the beats move away from equal spacing.[1][2] The whole-tone scale has an evenness of 1.000 and the major scale 0.989.[2] Perfect evenness always gives perfect balance, but not the reverse: a balanced pattern can be quite uneven and need not repeat inside the cycle.[3]

### Entropy of the gaps

Take the lengths of the gaps between beats and count how often each occurs. The Shannon entropy of these shares, `-sum of p x log2 p`, is 0 bits when all gaps are equal and rises with the number of different lengths. The son clave, `x . . x . . x . . . x . x . . .`, has gaps of 3, 3, 4, 2 and 4 steps, which gives 1.522 bits.[2] The same count can be made over pairs or triples of neighboring gaps, which also catches their order.[2]

### Syncopation

Christopher Longuet-Higgins and Christopher Lee proposed a syncopation index in 1984 that is still in use.[4][5] Each step of a bar gets a weight. The first step has 0, and each halving of the bar lowers the weight by 1. For 16 steps the weights are 0, -4, -3, -4, -2, -4, -3, -4, -1, -4, -3, -4, -2, -4, -3, -4. A syncopation arises when a note on a weak step is held, or followed by silence, over a stronger step. Its strength is the weight of the silent step minus the weight of the note before it, and the index is the sum over the bar, with the end of the bar joined to its start.[4] One note on the second beat and silence elsewhere gives 1 for the empty third beat and 2 for the empty first beat, 3 in all.[4]

*All four measures, in pseudocode*

```text
measures(on, N):              on: the steps with a beat, sorted
  K = length(on);  z(k) = e^(2 pi i on[k] / N)
  balance  = 1 - |sum z(k)| / K
  evenness = |sum z(k) * e^(-2 pi i k / K)| / K
  gaps     = on[k+1] - on[k], and N + on[0] - on[K-1]
  entropy  = -sum over gap lengths of p * log2 p

  weight(0) = 0
  weight(i) = (times that 2 divides i) - log2 N
  sync = 0
  for each silent step r:
    n = the last step before r, going round, with a beat
    sync = sync + max(0, weight(r) - weight(n))
```

*Values for four rhythms of 16 steps, worked out from the formulas*

| Rhythm | Balance | Evenness | Entropy | Syncopation |
|---|---|---|---|---|
| `x...x...x...x...` | 1.000 | 1.000 | 0.000 | 0 |
| `x..x..x.x..x..x.` | 1.000 | 0.994 | 0.918 | 4 |
| `x..x..x...x.x...` | 0.984 | 0.988 | 1.522 | 4 |
| `..x...x...x...x.` | 1.000 | 1.000 | 0.000 | 7 |

The last row shows why the measures belong together. Beats that all fall on the offbeats are perfectly even and balanced, because the circle has no first step. Only the syncopation index knows where the bar begins.

## Making new rhythms

### Balanced rhythms from polygons

Beats at the corners of a regular polygon are perfectly balanced, and so is any sum of such polygons, each turned to its own angle. On a grid of `N` steps a polygon with `K` corners fits when `K` divides `N`, in `N / K` positions. When `N` has at most two different prime factors, as 12, 16 and 24 have, sums of polygons with a prime number of corners give every balanced pattern on the grid.[1] For other grids some patterns also need polygons that are taken away; on 30 steps there are six basic patterns of this irregular kind.[1] The program XronoMorph plays up to eight polygons at once, each with its own sound and its own rotation.[1]

*A balanced rhythm from a seed, in pseudocode*

```text
grid = N empty steps
repeat for 2 to 4 voices:
  K = a random divisor of N, at least 2
  s = a random step from 0 to N/K - 1
  put a beat on steps s, s + N/K, s + 2N/K, ...
```

The triangle and the square on 12 steps give the rhythm of three against four. Polygons with 2, 3 and 5 corners on 30 steps give a pattern in which no two neighboring gaps need be alike.

### Well-formed rhythms

A well-formed rhythm is as even as it can be with only two different gap lengths, a long one and a short one.[1] Such rhythms come in a ladder. Each level cuts every long gap into a long and a short one, so the slower levels are contained in the faster ones, like the parts of a drum kit. If `r` is the length of the long gap divided by that of the short one, the rule is: for `r` below 2, `L -> L s` and `s -> L`; for `r` of 2 or more, `L -> L s` and `s -> s`.[1] The new lengths follow from the old ones, because a long gap minus a short gap becomes one of the new pair. If `r` is a fraction of whole numbers, the ladder ends in a steady pulse. If `r` is related to the golden ratio, it never does, and all levels stay uneven.[1] Sliding `r` slowly morphs one rhythm into another without a jump.

## Evidence

### Liking and memory

Andrew Milne and Steffen Herff played 1,252 rhythms to 177 people and measured both liking and later recognition. They found strong evidence that balance, evenness and gap entropy each have a separate effect on both.[6] They propose that the Fourier measures suit perception because small errors in timing hardly change them.[6]

### Groove

Rhythms of middle syncopation make people want to move most. In a 2024 study by Arnaud Zalta and colleagues, 66 people rated 36 short melodies whose syncopation index ran from 0 to 15. The ratings followed an inverted U that explained 73% of the variance. The authors reproduced it with a model of oscillators in three layers: one follows the sound, one predicts the beat, and the third answers to the difference between the two.[5] A 2026 study with 30 students and drum patterns alone found the same order, with middle first, low second and high last.[7]

In an earlier study of 16 people, more syncopation made it harder to keep the pulse (a correlation of 0.82 between the index and tapping error), and highly syncopated rhythms were remembered worse a day later. The authors argue that listeners often shift the beat in their minds until the rhythm sounds simpler.[4]

### Tapping along

When 111 people tapped along to 91 well-formed rhythms, denser rhythms were tapped more accurately, and rhythms whose cycle divides by two or three were easier. Balance went with lower accuracy once the other measures were counted, and evenness was so close to balance in that set (a correlation of 0.94) that the two could not be told apart.[8]

## Cost and repeatability

Each measure needs a few operations for each beat or step. For a fixed grid the points on the circle come from a table of `N` values, and the syncopation index and the polygon method use whole numbers only, so a program that filters or builds rhythms this way gives the same result on every machine. The measures are cheap enough to score hundreds of candidate patterns while one bar plays.

## Limits

Balance and evenness ignore the meter, the loudness and the instruments. The syncopation index knows the meter but not which drum plays, and a review notes that it treats each syncopation apart from its context.[9] Most of the studies used Western listeners and synthetic sounds. A high score is no promise of a good rhythm: a plain pulse has the best balance and evenness of all, and the groove studies place the best rhythms in the middle of the syncopation scale.

## See also

- [[Meter, swing and groove|Background/Meter, swing and groove]]
- [[Polyrhythm and phase music|Background/Polyrhythm and phase music]]
- [[Algorithmic composition|Background/Algorithmic composition]]
- [[Expectation and surprise in music|Background/Expectation and surprise in music]]
- [[Geometry of chords|Background/Geometry of chords]]

## References

1. Milne, A. J.; Herff, S. A.; Bulger, D.; et al. (2016). ["XronoMorph: Algorithmic Generation of Perfectly Balanced and Well-Formed Rhythms"](https://nime.org/proceedings/2016/nime2016_paper0077.pdf). *Proceedings of the International Conference on New Interfaces for Musical Expression*. 388–393.
2. Milne, Andrew J. (2026). ["The Music Perception Toolbox: Analytical Methods for Pitch and Rhythm Similarity, Consonance, Complexity, and Structure"](https://doi.org/10.5334/tismir.392). *Transactions of the International Society for Music Information Retrieval*. 9 (1): 526–543. doi:10.5334/tismir.392.
3. Milne, A. J.; Bulger, D.; Herff, S. A.; et al. (2015). ["Perfect Balance: A Novel Principle for the Construction of Musical Scales and Meters"](https://doi.org/10.1007/978-3-319-20603-5_9). *Mathematics and Computation in Music*. Springer. doi:10.1007/978-3-319-20603-5_9.
4. Fitch, W. T.; Rosenfeld, A. J. (2007). ["Perception and Production of Syncopated Rhythms"](https://doi.org/10.1525/MP.2007.25.1.43). *Music Perception*. 25 (1): 43–58. doi:10.1525/MP.2007.25.1.43.
5. Zalta, A.; Large, E. W.; Schön, D.; et al. (2024). ["Neural dynamics of predictive timing and motor engagement in music listening"](https://pmc.ncbi.nlm.nih.gov/articles/PMC10917349). *Science Advances*. 10 (10): eadi2525. doi:10.1126/sciadv.adi2525.
6. Milne, A. J.; Herff, S. A. (2020). ["The perceptual relevance of balance, evenness, and entropy in musical rhythms"](https://infoscience.epfl.ch/entities/publication/b5bdb85a-9dd2-42bb-941a-ef0ebb154f19). *Cognition*. 203: 104233. doi:10.1016/j.cognition.2020.104233.
7. Tanabe, H.; Nakajima, M.; Shiratori, M.; et al. (2026). ["Embodied groove–synchrony model: movement context reshapes groove–synchrony coupling and its dominant timescale"](https://doi.org/10.3389/fpsyg.2026.1803480). *Frontiers in Psychology*. 17: 1803480. doi:10.3389/fpsyg.2026.1803480.
8. Milne, A. J.; Dean, R. T.; Bulger, D. (2023). ["The effects of rhythmic structure on tapping accuracy"](https://doi.org/10.3758/s13414-023-02778-2). *Attention, Perception, & Psychophysics*. 85: 2673–2699. doi:10.3758/s13414-023-02778-2.
9. Matthews, T. E.; Stupacher, J.; Vuust, P. (2023). ["The Pleasurable Urge to Move to Music Through the Lens of Learning Progress"](https://pmc.ncbi.nlm.nih.gov/articles/PMC10503533). *Journal of Cognition*. 6 (1): 55. doi:10.5334/joc.320.
