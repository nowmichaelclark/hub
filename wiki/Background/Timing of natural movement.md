# Timing of natural movement

---

The **timing of natural movement** follows a few simple laws. A hand that reaches from one place to another speeds up and slows down in a smooth bell shape. A hand that draws a curve goes slower where the curve is tight and faster where it is flat, by a fixed power of the curvature. Both can be derived from one principle: people seem to move in the smoothest way, the one with the least jerk, which is the rate at which acceleration changes.

For animation, the laws give timing from a path. An animator or a program chooses where something moves, and a short formula says how fast it should be at each point. The laws describe living movement with a goal. Things that are thrown, that hang or that fall follow the laws of mechanics instead, and people notice the difference.

| **Timing of natural movement** | |
|---|---|
| From rest to rest | `10u^3 - 15u^4 + 6u^5` |
| Top speed | 1.875 times the average |
| On a curve | Speed proportional to `curvature^(-b)` |
| `b` for an ellipse | 30/91, about 1/3 |
| `b` for other shapes | From 2/3 (spiral) to 0 (fine ripples) |
| Beat of the music | Falls on the end of a movement, not its start |

**Contents**

- 1 From rest to rest
- 2 Along a curve
  - 2.1 The one-third law
  - 2.2 Other shapes
  - 2.3 Doubts
- 3 Timing a path in a program
- 4 Meeting a beat
- 5 Small movements at rest
- 6 Where the laws do not hold
- 7 See also
- 8 References

## From rest to rest

Tamar Flash and Neville Hogan proposed in 1985 that the arm moves so that the square of the jerk of the hand, added up over the whole movement, is as small as possible. The predicted paths are straight, with a speed that follows a bell, and both agreed with measured movements.[1] If the movement starts and ends at rest, the best solution is a polynomial of the fifth degree. With `u` for the share of the time that has passed:[2]

```text
place(u) = start + (end - start) * (10*u^3 - 15*u^4 + 6*u^5)
```

Its speed is highest in the middle, at 1.875 times the average, and both the speed and the acceleration are zero at the two ends.[2] The usual smooth ease of computer graphics, `3u^2 - 2u^3`, has a top speed of only 1.5 times the average, and its acceleration starts with a jump. The two curves never differ by more than 5.4% of the way. On small or fast moves the eye cannot tell them apart; on a slow move of a large object the soft start of the first can be seen.

## Along a curve

### The one-third law

When people draw, the speed `v` and the curvature `k` (one divided by the radius of the circle that fits the curve) are tied by `v = g x k^(-b)`. The factor `g` sets the general tempo, and `b` is close to 1/3.[3] The same rule written with the turning speed has the exponent 2/3, so it is also called the two-thirds law.[3] On a curve with a radius eight times smaller, the hand moves at half the speed.

### Other shapes

Dongsung Huh and Terrence Sejnowski showed in 2015 that 1/3 is only one value of many. They looked at shapes whose curvature swings `n` times in each full turn, and derived from the least jerk that

```text
b(n) = 2/3 * (1 + n^2/2) / (1 + n^2 + n^4/15)
```

An ellipse has `n = 2` and gives 30/91, or 0.33. A spiral, where `n` is near 0, gives 2/3. A rounded triangle has `n = 3` and gives 0.24, and shapes with more corners come closer to 0. People who drew such shapes kept to the formula without any fitted number; for spirals they had 0.70.[4] A path with several rhythms is a sum in the logarithm of the curvature, and each part follows its own exponent.[4]

### Doubts

A review of 2025 by Dagmar Fraser and colleagues warns that the usual way of measuring the law can create it. A common filter applied to noisy data gives an exponent near 1/3 even when there is none. The review recommends other filters and a fit without logarithms, and lists cases where the law fails, such as slow movements.[3] It does not reject the law.[3]

## Timing a path in a program

The law turns a drawn path into a timed one in a single pass:

```text
sample the path at points p[0..n], close together
for each i: k[i] = curvature at p[i], but at least k_min
            v[i] = k[i]^(-1/3)
time[0] = 0
time[i] = time[i-1] + distance(p[i-1], p[i]) * 2 / (v[i-1] + v[i])
scale all times so that time[n] is the wanted length
```

The lower limit `k_min` keeps straight parts from becoming endlessly fast; the inverse of the length of the whole path is a usable value. A start and an end at rest need the bell shape on top: replace the finished time `t` by the moment at which the polynomial above reaches the share `t / time[n]`. The result depends only on the path, so it repeats exactly.

## Meeting a beat

Akira Takehana and colleagues played music to people who watched figures doing exercises, and shifted the sound until the two seemed to agree. The hands and feet agreed with the beat when they came to the end of a movement or passed their lowest point. The start of a movement never did.[5] Peaks of the force on the floor fell on the beat in all exercises.[5]

People judged the two as together within a window of about 300 to 450 ms, but their best points lay close together, within about 200 ms for all viewers.[5] A movement that should be on the beat therefore has to begin before it, by its whole length.

## Small movements at rest

A figure that stands still looks dead. Ken Perlin and Athomas Goldberg gave their virtual actors of 1996 slow, smooth noise in many joints at once: small shifts of balance, wandering eyes, blinks.[6] In their gestures the upper arm moved about once a second, the forearm with noise of twice that rate and the hand with four times that rate, and they reported that these ratios looked right.[6]

The amount matters. In a study of simulated runners, 50 people chose the clip that looked most natural from a series with more and more disturbance of the arms. The choice for the male runner was on average about 17% of the arm's own range, not zero. For the female runner opinions split.[7] Noise that was not in step with the run looked wrong, so the authors tied it to the rhythm of the arms and scaled it with the size of each joint's movement.[7]

## Where the laws do not hold

- **Thrown and falling things** follow a parabola at the pace of gravity. [[Launching a character|Background/Launching a character]] gives the formulas.
- **Hanging things** swing as pendulums or springs, as in [[Springs and smoothing|Background/Springs and smoothing]].
- **Walking** has a rhythm set by the length of the legs, as in [[Body size and gait|Background/Body size and gait]].
- **Comic movement** breaks the laws on purpose, with holds and sudden changes. [[Automatic anticipation and follow-through|Background/Automatic anticipation and follow-through]] describes formulas for that.

## See also

- [[Automatic anticipation and follow-through|Background/Automatic anticipation and follow-through]]
- [[Animating on twos|Background/Animating on twos]]
- [[Music-synced sound effects|Background/Music-synced sound effects]]
- [[Pink noise and smooth randomness|Background/Pink noise and smooth randomness]]
- [[Procedural animation|Background/Procedural animation]]

## References

1. Flash, T.; Hogan, N. (1985). ["The coordination of arm movements: an experimentally confirmed mathematical model"](https://doi.org/10.1523/JNEUROSCI.05-07-01688.1985). *Journal of Neuroscience*. 5 (7): 1688–1703. doi:10.1523/JNEUROSCI.05-07-01688.1985. Abstract read.
2. Duarte, Marcos. ["The minimum jerk hypothesis"](https://nbviewer.jupyter.org/github/demotu/BMC/blob/master/notebooks/MinimumJerkHypothesis.ipynb). *Notes on Scientific Computing for Biomechanics and Motor Control*. Retrieved December 27, 2026.
3. Fraser, D. S.; Di Luca, M.; Cook, J. L. (2025). ["Biological kinematics: a detailed review of the velocity-curvature power law calculation"](https://doi.org/10.1007/s00221-025-07065-0). *Experimental Brain Research*. 243 (5): 107. doi:10.1007/s00221-025-07065-0.
4. Huh, D.; Sejnowski, T. J. (2015). ["Spectrum of power laws for curved hand movements"](https://doi.org/10.1073/pnas.1510208112). *Proceedings of the National Academy of Sciences*. 112 (29): E3950–E3958. doi:10.1073/pnas.1510208112.
5. Takehana, A.; Uehara, T.; Sakaguchi, Y. (2019). ["Audiovisual synchrony perception in observing human motion to music"](https://doi.org/10.1371/journal.pone.0221584). *PLoS ONE*. 14 (8): e0221584. doi:10.1371/journal.pone.0221584.
6. Perlin, K.; Goldberg, A. (1996). ["Improv: A System for Scripting Interactive Actors in Virtual Worlds"](https://mrl.cs.nyu.edu/publications/sig96-improv/sig96-improv.pdf). *SIGGRAPH '96*. New York University copy.
7. Bodenheimer, B.; Shleyfman, A. V.; Hodgins, J. K. ["The Effects of Noise on the Perception of Animated Human Running"](https://eecs.vuse.vanderbilt.edu/People/bobbyb/pubs/variability99.pdf). Georgia Institute of Technology. Authors' copy.
