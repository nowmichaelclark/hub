# Geometry of chords

---

In music theory, the **geometry of chords** treats each chord as a point in a space and each move between two chords as a line through it. The length of the line is the total distance that the voices travel. The idea turns a rule of thumb, that voices should move as little as possible, into a quantity that a program can minimize. A second geometry, based on the Fourier transform, measures the character of a chord, such as how close it is to a diatonic scale or to a stack of thirds.

Both kinds of geometry reduce to small sums over at most twelve pitch classes. The smallest move between two chords can be found exactly by trying each rotation of one of them, and the best voicing of a whole progression can be found exactly with dynamic programming. Studies of chorales, jazz and pop, and of listeners, support small voice movement as a strong part of what makes a progression sound connected, though not the only part.

| **Geometry of chords** | |
|---|---|
| Field | Music theory; mathematics |
| Main objects | Chords as points; voice leadings as line segments |
| Space of chords | Orbifold (Tymoczko, 2006) |
| Size of a move | Sum of the semitones moved by all voices |
| Exact search for one move | Rotations of the sorted chord |
| Exact search for a progression | Dynamic programming over voicings |
| Second geometry | Discrete Fourier transform of pitch classes |

**Contents**

- 1 Chords as points
- 2 The smallest move between two chords
  - 2.1 Chords of the same size
  - 2.2 Chords of different sizes
- 3 The best voicing of a whole progression
- 4 Chords through the Fourier transform
  - 4.1 Six components
  - 4.2 Distances and the link to voice leading
- 5 Evidence from music and listeners
- 6 Cost and repeatability
- 7 Limits and newer work
- 8 See also
- 9 References

## Chords as points

Dmitri Tymoczko showed in 2006 that a chord can be a point in a geometrical space of the kind called an orbifold, and that a line segment in that space maps the notes of one chord to the notes of another. Composers of many styles use short segments between chords of similar structure. Such short segments exist only when a chord is nearly symmetrical under transposition, reflection or a reordering of its notes.[1] In the space of three-note chords, familiar harmonies such as major chords gather near the center, and clusters lie toward the edges.[2] A 2008 paper in *Science* extended the idea to all the ways in which musicians ignore differences between chords. Five such operations lead to 32 kinds of chord equivalence and 32 families of spaces.[3]

A voice leading is a rule that sends each note of one chord to a note of the next. Its size is commonly the total number of semitones that all voices move, also called the taxicab distance.[4] The move from C major (C, E, G) to F major (C, F, A) has the size 3: C stays, E rises one semitone and G rises two.

## The smallest move between two chords

### Chords of the same size

For the usual ways of measuring size, one of the smallest voice leadings between two chords always has no crossing voices.[4] This leaves few candidates. With both chords in ascending order, the crossing-free candidates send note `i` of the first chord to note `i + r` of the second, for one rotation `r`. A chord of `n` notes has `n` rotations, so the search tests `n` candidates instead of every pairing.[4] The open R package musicMCT does the same: it rotates the goal, turns each difference into a signed interval between -6 and 6, sums the sizes and keeps the smallest.[5]

*The search for chords of equal size, in pseudocode*

```text
smallest_move(X, Y):        X, Y: pitch classes 0..11, sorted,
  n = length(X)                   both of length n
  best = infinity
  for r in 0 .. n-1:
    size = 0
    for i in 0 .. n-1:
      d = (Y[(i+r) mod n] - X[i]) mod 12
      if d > 6: d = d - 12        the shorter way round
      move[i] = d
      size = size + abs(d)
    if size < best: best = size, keep move
  return best, move
```

From C major to A-flat major, the search finds the size 2: C stays, E falls to E-flat and G rises to A-flat. From Dm7 to G7 it finds 3: D and F stay, A falls two semitones to G, and C falls one to B.

### Chords of different sizes

When the chords have different numbers of notes, some voices must start or end on the same note. Tymoczko's method allows this by letting several voices share a pitch.[6] The search can then be written as a table, as when two sequences are aligned. Each cell adds the distance between one note of each chord to the cheapest of the three cells before it, so notes may double but never cross.

*The search for chords of unequal size, in pseudocode*

```text
dist(a, b) = min((a-b) mod 12, (b-a) mod 12)

smallest_move_any(X, Y):     n notes and m notes, both sorted
  best = infinity
  for r in 0 .. m-1:
    Z = Y rotated by r
    D[0][0] = dist(X[0], Z[0])
    for i in 0 .. n, j in 0 .. m, not both 0:
      D[i][j] = dist(X[i mod n], Z[j mod m])
                + min(D[i-1][j], D[i][j-1], D[i-1][j-1])
    best = min(best, D[n][m] - dist(X[0], Z[0]))
  return best
```

The table closes the circle: its last cell pairs the first notes again, and that pair is subtracted because it was counted twice. The work grows as `n x m x m`, which for four-note chords is about 100 cells.

## The best voicing of a whole progression

A voicing places the notes of a chord in octaves. The best next voicing depends on the last one, and a choice that is best for one step can lead to a poor place later. Peter Harrison and Marcus Pearce published a model in 2020 that scores each voicing by a weighted sum of features and finds the best sequence for a whole progression. They fitted the weights to 370 chorales by J. S. Bach.[6]

The probability of a voicing is `exp(L) / sum of exp(L)` over all allowed voicings of that chord, where `L` is the weighted sum of the features.[6] Voice movement was by far the most important feature, then the movement of the top voice. After these came the height of the top and bottom notes, roughness between partials, and parallel octaves and fifths. The weights for the total movement and for the top voice were 0.375 and 0.240 for each semitone, so a semitone in the melody costs about 1.6 times as much as one in an inner voice.[6]

*The model's main features, in order of importance[6]*

| Feature | Weight | Meaning |
|---|---|---|
| Voice movement | 0.375 | total semitones moved |
| Movement of the top voice | 0.240 | semitones moved by the melody |
| Treble height | 0.237 | semitones above C5 |
| Bass height | 0.173 | semitones below C3 |
| Interference | 8.653 | roughness between partials |
| Parallel octaves or fifths, any parts | 2.489 | yes or no |
| Wrong number of notes | 1.321 | distance from four notes |
| Mean height | 0.128 | distance from middle C |
| Overlapping parts | 0.669 | yes or no |

Each feature looks back only one chord, so dynamic programming finds the best sequence exactly. The program keeps, for each voicing of the current chord, the best score of any path that ends there and the voicing before it. It then reads the best path backward. With `a` voicings for each chord and `n` chords, it compares about `a x a x n` pairs. For 80 chords with 100 voicings each, that is 800,000 comparisons in place of 10 to the power 160 sequences.[6] The model chose Bach's own voicing 63% of the time, from about 103 candidates.[6]

*Exact search over voicings, in pseudocode[6]*

```text
for each voicing j of chord 1:  score[1][j] = f(none, j)
for i in 2 .. n:
  for each voicing j of chord i:
    k = the voicing of chord i-1 with the largest
        score[i-1][k] + f(k, j)
    score[i][j] = score[i-1][k] + f(k, j)
    from[i][j] = k
choose the best j of chord n, then follow from[][] back
```

## Chords through the Fourier transform

### Six components

A chord can also be written as twelve numbers, one for each pitch class, with 1 where a note sounds. The discrete Fourier transform of this list is `F(k) = sum over n of a(n) x e^(-2 pi i k n / 12)`.[7] Each result is a complex number with a size and an angle. Moving the chord up or down changes only the angles, and turning it upside down also keeps the sizes, so the sizes describe the type of the chord and not its key.[7] Components 7 to 11 repeat components 5 to 1, which leaves six.[7]

Each component measures how strongly the notes gather at one spacing. Component 1 is strong in chromatic clusters, component 3 follows the triadic side of harmony, component 5 is the measure of how diatonic a set is, and component 6 is the whole-tone component.[7] In averaged note counts from pieces by several composers, component 5 is always very large, followed by component 3 and then component 2.[8]

### Distances and the link to voice leading

The software library TIV.lib weights the six components before it compares chords. Its weights are 3, 8, 11.5, 15, 14.5 and 7.5. The ordinary distance between two such vectors is meant to follow how close two chords are when one comes after the other, and the angle between them how well they mix.[9] Because the transform is a sum, the vector of two parts that sound together is the weighted average of their vectors.[9]

The two geometries are related. Tymoczko and Jason Yust showed that, for one type of chord with `n` notes, the angle of component `n` carries the same information as the sum of the chord's pitch classes, which is one of the coordinates of the voice-leading space. The match breaks down as soon as two types of chord are mixed.[10]

## Evidence from music and listeners

A model of chord sequences in 1,022 classical, 739 popular and 1,186 jazz pieces compared four features. Voice movement was the most important overall. Likeness to the harmonic series mattered most in popular music, and shared overtones between neighboring chords mattered most in classical music and not at all in jazz.[11]

A 2024 study played pairs of chord sequences to 436 people and asked them to spot a change. The strongest cue was a difference in overtones: one unit of spectral distance raised the odds of a correct answer by 62%. Each semitone of voice movement changed the odds by only 3%.[12] An earlier study, reported in a 2026 review by Andrew Milne, likewise found that shared overtones predicted the perceived distance between triads better than voice-leading models did.[13] So small voice movement describes well what composers write, while shared overtones describe better what listeners notice.

## Cost and repeatability

The searches in this article use whole numbers only, apart from the optional weights, so they give the same result on every computer when ties are broken in a fixed order. The search between two chords costs tens of small steps. The search over voicings costs the square of the number of voicings for each chord, and a narrower range of notes or a limit on the spread of the hands makes that number small.[6] The Fourier components need twelve products each, and their angles can be replaced by table values, since `k x n / 12` takes only twelve different values.

## Limits and newer work

The Bach model leaves out passing notes and suspensions, and it was tested by numbers only on Bach; its use in pop and jazz was shown only by examples.[6] The basic geometry describes pitch alone. In 2022 James Hughes extended the space with loudness, so that a voice at rest is a point in the same space and chords with different numbers of voices can be compared, but the paper leaves the size of such moves for later work and gives no algorithm.[14] A 2025 study learned grammars of jazz chords from chord symbols alone, with no annotated examples, and reports parse trees that often overlap with those of experts; it concerns the order of chords and not their voicing.[15]

## See also

- [[Lo-fi and jazz harmony|Background/Lo-fi and jazz harmony]]
- [[Progressions by style|Background/Progressions by style]]
- [[Modes|Background/Modes]]
- [[Tuning and detuning|Background/Tuning and detuning]]
- [[Constrained Markov models in music|Background/Constrained Markov models in music]]

## References

1. Tymoczko, Dmitri (July 7, 2006). ["The Geometry of Musical Chords"](https://collaborate.princeton.edu/en/publications/the-geometry-of-musical-chords/). *Science*. 313 (5783): 72–74.
2. Boutin, Chad (July 6, 2006). ["Composer reveals musical chords' hidden geometry"](https://www.princeton.edu/news/2006/07/06/composer-reveals-musical-chords-hidden-geometry). *Princeton University*. Retrieved December 27, 2026.
3. ["Generalized voice-leading spaces"](https://collaborate.princeton.edu/en/publications/generalized-voice-leading-spaces/). *Science*. 320 (5874): 346–348. April 18, 2008.
4. Tymoczko, Dmitri (2005). ["Voice Leadings as Generalized Key Signatures"](https://mtosmt.org/classic/mto.05.11.4/mto.05.11.4.tymoczko.pdf). *Music Theory Online*. 11 (4).
5. ["minimize_VL.R"](https://rdrr.io/cran/musicMCT/src/R/minimize_VL.R). *musicMCT*, an R package. Retrieved December 27, 2026.
6. Harrison, P. M. C.; Pearce, M. T. (2020). ["A Computational Cognitive Model for the Analysis and Generation of Voice Leadings"](https://www.marcus-pearce.com/assets/papers/HarrisonPearce2020-MP.pdf). *Music Perception*. 37 (3): 208–224. doi:10.1525/MP.2020.37.3.208.
7. Yust, Jason (2015). ["Applications of DFT to the Theory of Twentieth-Century Harmony"](https://people.bu.edu/jyust/MCM2015.pdf). *Mathematics and Computation in Music*. Author's copy at Boston University.
8. Yust, Jason. ["Probing Questions about Keys: Tonal Distributions through the DFT"](https://people.bu.edu/jyust/tonalDist_rev.pdf). Author's copy at Boston University. Retrieved December 27, 2026.
9. Ramires, A.; Bernardes, G.; Davies, M. E. P.; et al. (2020). ["TIV.lib: An Open-Source Library for the Tonal Description of Musical Audio"](https://arxiv.org/pdf/2008.11529). *Proceedings of the 23rd International Conference on Digital Audio Effects (DAFx-20)*. Authors' copy.
10. Tymoczko, Dmitri; Yust, Jason. ["Fourier Phase and Pitch-Class Sum"](https://people.bu.edu/jyust/vl-dftFINAL-Rev.pdf). Authors' copy at Boston University. Retrieved December 27, 2026.
11. Harrison, Peter M. C.; Pearce, Marcus T. (2018). ["An energy-based generative sequence model for testing sensory theories of Western harmony"](https://arxiv.org/pdf/1807.00790). *Proceedings of the 19th International Society for Music Information Retrieval Conference*. Authors' copy.
12. Eitel, M.; Ruth, N.; Harrison, P.; et al. (2024). ["Perception of Chord Sequences Modeled with Prediction by Partial Matching, Voice-Leading Distance, and Spectral Pitch-Class Similarity"](https://journals.sagepub.com/doi/10.1177/20592043241257654). *Music & Science*. doi:10.1177/20592043241257654.
13. Milne, Andrew J. (2026). ["The Music Perception Toolbox: Analytical Methods for Pitch and Rhythm Similarity, Consonance, Complexity, and Structure"](https://doi.org/10.5334/tismir.392). *Transactions of the International Society for Music Information Retrieval*. 9 (1): 526–543. doi:10.5334/tismir.392.
14. Hughes, James R. (2022). ["Generalizing the Orbifold Model for Voice Leading"](https://doi.org/10.3390/math10060939). *Mathematics*. 10 (6): 939. doi:10.3390/math10060939.
15. Cartuyvels, R.; Koslovsky, J.; Moens, M.-F. (2025). ["The Potential of Unsupervised Induction of Harmonic Syntax for Jazz"](https://doi.org/10.5334/tismir.217). *Transactions of the International Society for Music Information Retrieval*. 8 (1): 165–178. doi:10.5334/tismir.217.
