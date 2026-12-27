# Optimal transport between sounds

---

In audio signal processing, **optimal transport between sounds** is a way to turn one sound into another by moving its partials. A crossfade makes the first sound quieter and the second louder, so for a moment both are heard. Transport instead treats the spectrum of each sound as a pile of sand along the frequency axis and finds the cheapest way to reshape one pile into the other. Halfway through, the energy lies at frequencies between the two, as in the slide of a voice or a string.

The idea comes from a branch of mathematics that measures the distance between two distributions by the work of moving one onto the other. For spectra the problem has one dimension, and the best plan can be found in a single pass over the bins. The same distance has become useful in another job, tuning the settings of a synthesizer to match a recording, because it still points the right way when two spectra do not overlap at all.

| **Optimal transport between sounds** | |
|---|---|
| Field | Audio signal processing |
| Basic effect | Audio transport, a generalized portamento (Henderson and Solomon, 2019) |
| Cost of a plan | Grows with the number of bins, one pass |
| Needs | A short-time Fourier transform and its inverse |
| Best for | Held sounds with similar brightness |
| Weak on | Drums and other sharp attacks |
| Second use | A loss for matching synthesizers |

**Contents**

- 1 Moving a spectrum
  - 1.1 The transport plan
  - 1.2 Sounds in between
- 2 Keeping the sound clean
  - 2.1 Moving whole partials
  - 2.2 Phase
- 3 Later work
- 4 The distance as a guide
- 5 For partials instead of spectra
- 6 Cost and repeatability
- 7 Limits
- 8 See also
- 9 References

## Moving a spectrum

### The transport plan

Trevor Henderson and Justin Solomon presented the effect at the DAFx conference in 2019.[1] A short-time Fourier transform cuts both sounds into short windows and gives, for each, the strength `X(i)` at frequencies `f(i)` and `Y(j)` at `f(j)`. The strengths are scaled to the same total. A transport plan `P(i, j)` says how much of bin `i` goes to bin `j`. The best plan makes the sum of `P(i, j) x (f(i) - f(j))^2` as small as possible, while every bin gives away all that it has and receives all that it needs.[1]

On a line, the best plan never lets two portions cross. The lowest energy of one sound goes to the lowest energy of the other, and so on upward.[1] So the plan can be written down in one pass, with one pointer for each spectrum.

*The best plan for one window, in pseudocode[1]*

```text
i = 0, j = 0, x = X[0], y = Y[0]
while i < n and j < m:
  portion = min(x, y)
  write (i, j, portion)
  x = x - portion;  y = y - portion
  if x == 0: i = i + 1, x = X[i]
  if y == 0: j = j + 1, y = Y[j]
```

The loop runs at most `n + m` times. With numbers that are not exact, the test for 0 needs a small margin, or the strengths can be turned into whole numbers first.

### Sounds in between

For a setting `k` between 0 and 1, each portion is placed at the frequency `(1 - k) x f(i) + k x f(j)`, and portions that land together are added.[1] At `k = 0` the result is the first sound, at `k = 1` the second. Between them the pitch slides, and each partial goes its own way. A chord slides into another chord as if several players moved at once, although the method knows nothing about notes.

## Keeping the sound clean

### Moving whole partials

A steady tone does not fill one bin. It spreads over several, and their phases fit together. If the bins of one tone are moved apart, the tone breaks up. The 2019 method therefore first groups the bins that belong to one partial. It estimates the true frequency of each bin from a second transform, finds the places where many bins point to the same frequency, and moves each group as one block.[1]

### Phase

If the old phases are kept while the frequency changes, one window no longer continues the last. The method gives the center of each group a new phase, the phase of the last window plus the average of the old and new frequency times the step between windows. The other bins of the group keep their phase relative to the center.[1] The authors used windows of 50 milliseconds with half overlap at 44.1 kHz, and padded them so that bins lie about 5 Hz apart.[1]

## Later work

A paper at the DAFx conference in 2020 joined transport with a method that splits a sound into a few basic spectra, each with its own loudness over time. It pairs the parts of two sounds by likeness and moves each pair separately. It also lets the user treat the pitched and the noisy part of a sound with different settings.[2] The paper reports impressions and no listening test.

A paper of 2025 by David Valdivia and colleagues moves energy over time as well as over frequency, but forbids moves of more than a few windows. It also lets some energy appear or vanish at a price, a variant called unbalanced transport. Without these two changes, notes of a piano and a guitar smeared into each other in time; with them, each note kept its place and the result sounded like a mixed instrument. The computation is heavy and limits the method to a few seconds of sound.[3]

## The distance as a guide

To match a synthesizer to a recording, a program changes the settings until the two spectra agree. The usual measure compares them bin by bin. If the two tones do not overlap, that measure is the same whether they are 50 Hz or 500 Hz apart, so it gives no direction. The transport distance grows with the gap.[4]

In one dimension it is easy to compute. For each spectrum, take the running total from low to high frequency, scaled to end at 1. The inverse of this curve gives the frequency below which a share `r` of the energy lies. The distance is the average over `r` of the squared difference between the two inverse curves.[4]

In tests on 4,000 synthetic tones, a network trained with this distance and a small part of the usual one found the right note name 99% of the time and the right octave 75% of the time. With the usual measure alone, the figures were 27% and 20%.[4] The distance has its own weak side: it reacts to noise and to small side peaks, and the authors doubt that it would be enough for real recordings.[4] DiffSound, a system for the sounds of struck objects, uses transport first, until it stops helping, and then the usual measure for the details. The mix worked best in all its tests.[5]

## For partials instead of spectra

A synthesizer that already knows its partials needs no Fourier transform. A sound made of modes or harmonics is a short list of frequencies and strengths, and the plan for two such lists comes from the same loop, with tens of entries instead of thousands. Each portion becomes one sine wave that glides from `f(i)` to `f(j)` while its share of the strength is kept. The phase of a sine wave that glides is simply summed, so the problems of windows and phase do not arise. Partials that split or join in the plan become two sine waves that start or end together.

A gliding partial is heard as a pitch, so the ear follows the slide. Interpolating the logarithm of the frequency, `f(i)^(1-k) x f(j)^k`, makes the slide even in musical steps. The 2020 paper names the uneven feel of a slide that is linear in frequency as a weakness of its own method.[2]

## Cost and repeatability

The plan costs one pass over the bins, less than the Fourier transform that comes before it.[1] The effect on whole recordings needs three transforms for each window, two in and one out, and a delay of at least one window. The authors ran it live, with a fader as the control, but give no processor load.[1] The version for partials costs one sine wave for each entry of the plan while the change lasts. For two sounds with `n` and `m` partials, there are fewer than `n + m` of them.

The loop uses only comparisons and subtraction, so it repeats exactly wherever the strengths do. Fourier transforms from different libraries can differ in the last digits.

## Limits

The effect suits held sounds of like brightness. It blurs sharp attacks such as a hi-hat. The plan is made anew for each window, so a restless spectrum can make the pitch waver, and the volume can drop near the ends of a slide when one partial spreads over many.[1] No study in this article measured whether listeners prefer transport to a crossfade.

## See also

- [[Subtractive synthesis|Background/Subtractive synthesis]]
- [[Bells and struck metal|Background/Bells and struck metal]]
- [[Fitting a synthesizer to a sound|Background/Fitting a synthesizer to a sound]]
- [[Adaptive music|Background/Adaptive music]]

## References

1. Henderson, T.; Solomon, J. (2019). ["Audio Transport: A Generalized Portamento via Optimal Transport"](https://arxiv.org/pdf/1906.06763.pdf). *Proceedings of the 22nd International Conference on Digital Audio Effects (DAFx-19)*. Authors' copy.
2. Roma, G.; Green, O.; Tremblay, P. A. (2020). ["Audio Morphing Using Matrix Decomposition and Optimal Transport"](https://dafx2020.mdw.ac.at/proceedings/papers/DAFx2020_paper_42.pdf). *Proceedings of the 23rd International Conference on Digital Audio Effects (DAFx-20)*. 147–154.
3. Valdivia, D.; Renaud, M.; Cazelles, E.; et al. (2025). ["Audio signal interpolation using optimal transportation of spectrograms"](https://arxiv.org/html/2502.15430v2). Authors' copy.
4. Torres, B.; Peeters, G.; Richard, G. (2024). ["Unsupervised Harmonic Parameter Estimation Using Differentiable DSP and Spectral Optimal Transport"](https://arxiv.org/pdf/2312.14507). *IEEE International Conference on Acoustics, Speech and Signal Processing*. Authors' copy.
5. Jin, X.; Xu, C.; Gao, R.; et al. (2024). ["DiffSound: Differentiable Modal Sound Rendering and Inverse Rendering for Diverse Inference Tasks"](https://doi.org/10.1145/3641519.3657493). *SIGGRAPH Conference Papers '24*. ACM. doi:10.1145/3641519.3657493.
