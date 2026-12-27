# Feedback delay networks

---

A **feedback delay network** is a way to make reverberation: several delay lines whose outputs are mixed with each other and fed back to the inputs. It is the general form of the older design in which each delay line feeds only itself. Because every echo is split over all lines on each round, the echoes grow denser with time, as they do in a room.

The mixing is described by a square table of numbers, the feedback matrix. If the matrix keeps energy and each line has a gain below one, the network can never run away, whatever the delays. The hard part is the sound: few delay lines leave single frequencies ringing, which is heard as a metallic color. Work since 2020 has given formulas for networks whose response is exactly flat, and since 2023 programs that search for the numbers with the least color, so that four to eight lines now do the work of sixteen or more.

| **Feedback delay networks** | |
|---|---|
| Type | Artificial reverberation |
| Parts | `N` delay lines, an `N x N` matrix, input and output gains |
| Always stable if | The matrix keeps energy and all gains are below 1 |
| Usual size | 4 to 16 lines |
| Cost of the matrix | `N x N` products a sample; about `2N` additions for special forms |
| Main fault | Color from too few resonances |

**Contents**

- 1 The network
  - 1.1 Equations
  - 1.2 Equal decay
  - 1.3 Matrices that keep energy
- 2 Measuring the sound
  - 2.1 Echo density
  - 2.2 Color
- 3 Better networks from few lines
  - 3.1 Searching for the numbers
  - 3.2 Networks that are exactly flat
  - 3.3 Mixing with delays inside
- 4 Reverb from sparse noise
- 5 Limits
- 6 See also
- 7 References

## The network

### Equations

Each line `i` holds the last `m[i]` samples. In every sample, the network reads the ends of the lines, adds them for the output, mixes them, and writes the result back together with the input:[1]

```text
for each sample:
  for i: s[i] = end of line i                 (written m[i] samples ago)
         s[i] = damping filter of line i (s[i]) * g[i]
  out = sum of c[i] * s[i] + d * in
  for i: write into line i:  b[i] * in + sum over j of A[i][j] * s[j]
```

With a table `A` that has ones on the diagonal and zeros elsewhere, this is a set of separate feedback combs. The lines should have lengths with no common factor, spread evenly on a logarithmic scale; one published set for six lines at 48 kHz is 997, 1153, 1327, 1559, 1801 and 2099 samples.[1]

### Equal decay

If all lines have the same gain, the long lines ring longer than the short ones, because their echoes pass the gain less often. The tail then ends on a few long resonances. For one common decay, the gain must depend on the length: `g[i] = 10^(-3 x m[i] / (fs x T60))`, where `fs` is the sample rate and `T60` the time to fall by 60 dB.[1] A damping filter in each line should follow the same rule and be stronger in longer lines.[2]

### Matrices that keep energy

A matrix keeps energy if its columns have length one and stand at right angles to each other. Useful ones are:

- **Householder:** `A = I - (2/N) x (a table of ones)`. It needs one sum and one product: add all lines, multiply by `2/N`, and subtract the result from each line. For larger `N`, the diagonal is near one, so little is mixed.
- **Hadamard:** only plus and minus ones, scaled by `1/sqrt(N)`. It mixes fully and needs `N x log2(N)` additions, but exists only for some sizes, such as 4, 8 and 16.[3]
- **Any other:** with `W` a table of free numbers above the diagonal and zeros elsewhere, the matrix exponential of `W - transpose(W)` always keeps energy. This form is used when a program searches for the best matrix.[1]

If a filter in the loop never makes any frequency louder, the network stays stable with it, since no step of the loop adds energy.

## Measuring the sound

### Echo density

Jonathan Abel and Patty Huang proposed a simple measure. In a short window of the impulse response, about 20 ms, count how many samples are farther from zero than the window's own standard deviation, and divide by the share expected of noise, which is 0.317. The result is near 0 for single echoes and near 1 for a dense tail.[4] Separate combs never become denser, however long the tail; a mixing matrix makes the density rise until it reaches 1.

### Color

A network with `M` samples in its lines has about `M` resonances. If a few are much stronger than the others, they ring. Gloria Dal Santo and colleagues use the spread of the strengths of all resonances, in decibels, as a measure: the smaller the spread, the less color.[1] A simpler check is to compare the spectrum of a part of the tail with that of noise that decays at the same rate. The levels of even the best tail go up and down by 5 to 6 dB, as those of any noise do.

## Better networks from few lines

### Searching for the numbers

The paper of Dal Santo, Karolina Prawda, Sebastian Schlecht and Vesa Välimäki, published in 2025, keeps the delays fixed and lets a program change the matrix and the gains until the response at many random frequencies is as near to one as possible. A second term in the score rewards matrices with no small numbers, because these mix faster.[1]

```text
score = mean over random frequencies of (|H(f)| - 1)^2
      + (sum of |A[i][j]| - N*sqrt(N)) / (N*(1 - sqrt(N)))
H(f)  = c * inverse( diag(z^m[i]) - A*diag(g) ) * b,   z = exp(2*pi*i*f/fs)
```

For six lines, the spread of the resonances fell from 8.1 to 3.4 dB, and for eight from 7.9 to 2.8 dB. Eleven listeners rated the found networks closer to ideal noise than random ones of the same size.[1] The search runs once, on a computer, and the numbers belong to one set of delays: other delays need a new search.[1] In use, the network costs what any network of its size costs.

### Networks that are exactly flat

Schlecht described in 2020 when a network lets every frequency pass at the same level, for any choice of the delays. Write the matrix, the input gains, the output gains and the direct gain as one larger table. If that table keeps energy, perhaps after each line is rescaled by its own factor, the network is an allpass.[2] He also gave a construction in which, in addition, all resonances decay at the same rate. With `G[i] = g[i]` from the rule above:[2]

```text
choose X[1] = 1 and X[i] so that X[i-1] / X[i] < G[i]^2
R[i]     = G[i]^2 * X[i]
beta[i]  = product over k of (X[i] - R[k])  /  product over k != i of (X[i] - X[k])
alpha[j] = - product over k of (R[j] - X[k])  /  product over k != j of (R[j] - R[k])
U[i][j]  = sqrt(beta[i] * alpha[j]) / (X[i] - R[j])         keeps energy
At       = X^(-1/2) * U * G * X^(1/2)                       the matrix to use
b        = the one direction in which I - At*transpose(At) is not zero, scaled to fit
c        = the same for I - transpose(At)*At
d        = the number for which At*c = -d*b
```

The result looks like a triangle: each line feeds mainly itself and the lines on one side, as in a chain of allpass filters, which is a special case.[2] A flat response is not the whole story. The tail alone, without its first part, can still ring, so the flat network and the searched one are two different answers to the problem of color.

### Mixing with delays inside

Schlecht and Emanuël Habets put short delays between two mixing steps, so that each round of the loop scatters every echo into many. For four lines and two steps, a table with only plus and minus ones costs 16 additions, 4 products and 24 reads and writes. In their simulations such matrices reached a dense tail about ten times sooner than a plain matrix for sixteen lines.[3] The price is a small error in the decay time, which grows with the number of steps.[3]

## Reverb from sparse noise

Another family builds the tail from velvet noise, a series of mostly zeros with a few plus and minus ones at random places in a regular grid. A filter with such taps needs no products, only additions. Välimäki and Prawda interleave four of them, each with one delay line in a loop. In a listening test, four lines were rated as smooth as the reference, and the total cost was about 40% of a network with sixteen lines.[5] Loops shorter than about 110 ms were heard as a repetition.[5]

## Limits

- **Size.** Below about 6,000 resonances, a full band tail does not sound free of color.[1] Six lines of 50 ms at 48 kHz have about 14,000 samples and are above that.
- **The first moments.** The network builds up its echoes from nothing. Early reflections need taps of their own.
- **Moving parts.** A slow change of the delays hides ringing, but changes the pitch a little; for exact repeats it must come from a counter and not from a clock.
- **Learned delays.** A study of 2026 that let the program choose the delays as well got better numbers and, at times, a metallic tail. The authors advise fixed delays.[6]

Everything here is sums and products with fixed numbers, so the network repeats exactly where the order of the operations is fixed.

## See also

- [[Reverb and delay|Background/Reverb and delay]]
- [[Fitting a synthesizer to a sound|Background/Fitting a synthesizer to a sound]]
- [[Balance and evenness in rhythm|Background/Balance and evenness in rhythm]]
- [[Floating-point determinism|Background/Floating-point determinism]]
- [[Real-time audio programming|Background/Real-time audio programming]]

## References

1. Dal Santo, G.; Prawda, K.; Schlecht, S. J.; et al. (2025). ["Optimizing tiny colorless feedback delay networks"](https://doi.org/10.1186/s13636-025-00401-w). *EURASIP Journal on Audio, Speech, and Music Processing*. 2025: 13. doi:10.1186/s13636-025-00401-w.
2. Schlecht, S. J. (2020). ["Allpass Feedback Delay Networks"](https://arxiv.org/abs/2007.07337). Preprint copy read.
3. Schlecht, S. J.; Habets, E. A. P. (2020). ["Scattering in Feedback Delay Networks"](https://doi.org/10.1109/TASLP.2020.3001395). *IEEE/ACM Transactions on Audio, Speech, and Language Processing*. 28: 1915–1924. doi:10.1109/TASLP.2020.3001395. Authors' copy read.
4. Mezza, A. I.; Giampiccolo, R.; De Sena, E.; et al. (2024). ["Data-driven room acoustic modeling via differentiable feedback delay networks with learnable delay lines"](https://doi.org/10.1186/s13636-024-00371-5). *EURASIP Journal on Audio, Speech, and Music Processing*. 2024. doi:10.1186/s13636-024-00371-5.
5. Välimäki, V.; Prawda, K. (2021). ["Late-Reverberation Synthesis Using Interleaved Velvet-Noise Sequences"](https://doi.org/10.1109/TASLP.2021.3060165). *IEEE/ACM Transactions on Audio, Speech, and Language Processing*. 29: 1149–1160. doi:10.1109/TASLP.2021.3060165.
6. Ibnyahya, I.; Reiss, J. D. (2026). ["Gradient descent optimization of room impulse responses with parameter-efficient differentiable feedback delay networks"](https://dafx26.mit.edu/assets/papers/DAFx26_paper_10.pdf). *Proceedings of the 29th International Conference on Digital Audio Effects (DAFx26)*. pp. 80–87.
