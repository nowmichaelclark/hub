# Fitting a synthesizer to a sound

---

In sound synthesis, **fitting a synthesizer to a sound**, also called sound matching, is the search for the settings that make a synthesizer sound like a given recording. It can be done by a person at the knobs, by a program that tries many settings and keeps the best, or by a program that computes in which direction each knob should turn. The last way needs a synthesizer whose every step can be differentiated, an approach known since 2020 as differentiable digital signal processing (DDSP).

The search runs before a program is shipped, so its cost does not matter to the player. What remains is an ordinary synthesizer with a few dozen numbers, which is as light and as repeatable as before. The hard part is the measure of likeness. Pitch confuses the simplest measures, different synthesizers need different ones, and many settings can give the same sound.

| **Fitting a synthesizer to a sound** | |
|---|---|
| Field | Sound synthesis; machine learning |
| Also called | Sound matching; synthesizer inversion |
| Search without derivatives | Evolution strategies, such as CMA-ES |
| Search with derivatives | Differentiable signal processing (since 2020) |
| Usual measure | Multi-scale spectral loss |
| Hard parameters | Oscillator frequency; FM ratio and index |
| Result | A few numbers for an ordinary synthesizer |

**Contents**

- 1 The task
- 2 Measures of likeness
  - 2.1 Spectra at several scales
  - 2.2 Which measure for which synthesizer
- 3 Search without derivatives
- 4 Search with derivatives
  - 4.1 Differentiable synthesizers
  - 4.2 Why frequency is hard
- 5 Networks that guess the settings
- 6 A working recipe
- 7 Limits
- 8 See also
- 9 References

## The task

A synthesizer is a function that turns settings `p` into sound `x = g(p)`. Given a target sound `t`, the task is to find the `p` for which `D(g(p), t)` is smallest, where `D` measures how different two sounds are. Settings are commonly scaled to run from 0 to 1. The settings themselves are a poor yardstick: two sets of numbers that lie far apart can sound the same, as when two equal oscillators are swapped.[1]

## Measures of likeness

### Spectra at several scales

Comparing two waves sample by sample fails, because a small shift in time or phase makes equal sounds look different. The usual measure compares the strengths of short-time spectra instead, at several window lengths. Long windows separate close partials, and short ones show attacks. For each window length it adds up the differences between the two spectra, often once for the strengths and once for their logarithms, so that quiet partials count too.[2] There is no agreed set of window lengths, and authors tune them for each task.[2]

*A multi-scale spectral loss, in pseudocode*

```text
loss = 0
for w in 2048, 1024, 512, 256, 128, 64:
  A = strengths of the short-time spectrum of x, window w
  B = the same for t
  loss = loss + mean|A - B| + mean|log(A + e) - log(B + e)|
```

### Which measure for which synthesizer

Amir Salimi and colleagues tested four measures on four small synthesizers, with 300 trials for each pair, and let listeners rank the results. No measure won everywhere. For filtered noise, spectra did best. For a mix of a sine wave and a sawtooth, a measure that follows patterns in time and frequency together won. For sounds that pulse in loudness, the best measure compared only the loudness curves and allowed them to stretch in time.[3] The measure that ranked first by numbers was nearly always the one that listeners chose, but the authors still advise a listening check.[3]

Another choice is the transport distance, which measures how far energy must move along the frequency axis. It gives a direction when the pitch is wrong, which spectral differences do not ([[Optimal transport between sounds|Background/Optimal transport between sounds]]).

## Search without derivatives

Evolution strategies need nothing but the finished sound. The program keeps a cloud of settings, renders a sound for each, moves the center of the cloud toward the best ones, and widens or narrows it in the directions that helped. CMA-ES, the best-known method of this kind, also learns which settings change together.

A 2026 preprint by Philipp Bogdan used it to copy the lead sound of a pop song on a subtractive synthesizer with 28 settings. About 90% of the gain came in the first 10,000 tries, which took 18 seconds on a laptop with ten cores. The starting point came from an analysis of the target, not from chance. CMA-ES beat a gradient method, which got stuck at more than twice the error.[4] More settings did not always help: with 29 instead of 28, the search fell apart. The test covered one sound only, and the synthesizer never matched one feature of it, a third harmonic stronger than the second, because a filtered sawtooth cannot make it.[4]

## Search with derivatives

### Differentiable synthesizers

If each step of a synthesizer is written with functions that have derivatives, software can compute how the loss changes with every setting at once and move all of them downhill. A 2024 review by Ben Hayes and colleagues describes the main types.[2]

- **Harmonics plus noise.** A bank of sine waves at whole multiples of one pitch, plus noise through a filter that changes over time. The loudness of each harmonic enters as a simple factor, so finding it is easy once the pitch is known. The pitch comes from a separate pitch tracker.[2]
- **Oscillators and filters.** A mix of a sawtooth and a square wave through a filter.[2]
- **Wavetables,** where a sound is a weighted mix of a few learned single-cycle waves. One system was about 12 times faster than the harmonic bank.[2]
- **FM.** The frequency ratios are set by hand, and only the strengths are learned. The review calls FM an open problem.[2]
- **Struck objects.** Each mode is a decaying sine wave, and its pitch, decay and strength can be fitted, or the material and shape that cause them.[5]

### Why frequency is hard

When a sine wave has the wrong frequency, a tiny change up or down hardly alters how well it lines up with the target. The loss is flat with many small ripples, and its slope says nothing about the true frequency. The review reports that this holds for nearly all common measures, even for a single sine wave.[2] For this reason most systems take the pitch from elsewhere, start close to the answer, or first use a transport distance. DiffSound starts with transport and changes to spectra for the fine work.[5]

## Networks that guess the settings

A network can be trained on millions of random settings and their sounds until it guesses settings from a sound in one step. Such networks struggle when many settings sound the same, because they learn the average of several right answers, which is wrong. A 2025 paper by Ben Hayes and colleagues lets the network describe a whole family of answers instead, and builds the possible swaps of oscillators and filters into it. On Surge XT, a large open-source synthesizer, its spectral error was less than half that of a network that gave single guesses. It has about 40 million parameters.[1] Another paper of the same year has the network draw several candidates; keeping the best of ten beat the single best guess when tuning an equalizer (18.7 against 14.8 decibels).[6]

These networks serve libraries of presets and quick guesses. For a handful of sounds, a direct search is simpler and needs no training.

## A working recipe

The sources suggest an order of steps for fitting one instrument.

1. Measure the pitch, the loudness curve and the brightness of the target, and set these directly.[4]
2. Choose a synthesizer that can make the main features at all. An evolution search that levels off early points to the synthesizer, not to the search.[4]
3. Keep the settings few, and limit each to its sensible range. Without limits, a search finds odd corners that score well and sound wrong.[4]
4. Search with an evolution strategy or, for sums of partials, with derivatives. Repeat from several starting points.[4][5]
5. Use several notes at once, low and high, soft and loud, so that the settings do not fit a single recording.
6. Round the numbers to what the synthesizer stores, and listen.

*One round of a simple evolution search, in pseudocode*

```text
center = settings from the analysis;  width = 0.2 for each
repeat until the best loss stops falling:
  make 32 candidates: center + width * random normal numbers,
    cut to 0..1
  render each at 3 pitches and 2 strengths, and add the losses
  best = the 8 candidates with the smallest loss
  center = mean of best
  width  = spread of best, but at least 0.01
```

## Limits

A close fit to a recording is not the same as a pleasant sound, and copying one note does not give an instrument that can be played. The loss hears neither the room nor the player as separate things, so reverb and noise in the target end up in the settings. Much of the evidence comes from synthetic targets that the synthesizer could make exactly.[2][3]

## See also

- [[Subtractive synthesis|Background/Subtractive synthesis]]
- [[FM synthesis|Background/FM synthesis]]
- [[Audio feature extraction|Background/Audio feature extraction]]
- [[Physical models with nonlinear parts|Background/Physical models with nonlinear parts]]
- [[Neural audio models|Background/Neural audio models]]
- [[Feedback delay networks|Background/Feedback delay networks]]
- [[Fitting a generator to examples|Background/Fitting a generator to examples]]

## References

1. Hayes, B.; Saitis, C.; Fazekas, G. (2025). ["Audio synthesizer inversion in symmetric parameter spaces with approximately equivariant flow matching"](https://arxiv.org/pdf/2506.07199). *Proceedings of the 26th International Society for Music Information Retrieval Conference*. Authors' copy.
2. Hayes, B.; Shier, J.; Fazekas, G.; et al. (2024). ["A review of differentiable digital signal processing for music and speech synthesis"](https://frontiersin.org/articles/10.3389/frsip.2023.1284100/full). *Frontiers in Signal Processing*. 3. doi:10.3389/frsip.2023.1284100.
3. Salimi, A.; Hindle, A.; Zaïane, O. R. ["Evaluating Sound Similarity Metrics for Differentiable, Iterative Sound-Matching"](https://sites.ualberta.ca/~zaiane/postscript/sound_matching_IEEE.pdf). Authors' copy at the University of Alberta. Retrieved December 27, 2026.
4. Bogdan, Philipp (2026). ["Instrumental: Automatic Synthesizer Parameter Recovery from Audio via Evolutionary Optimization"](https://arxiv.org/html/2603.15905v1). Preprint, not peer reviewed.
5. Jin, X.; Xu, C.; Gao, R.; et al. (2024). ["DiffSound: Differentiable Modal Sound Rendering and Inverse Rendering for Diverse Inference Tasks"](https://doi.org/10.1145/3641519.3657493). *SIGGRAPH Conference Papers '24*. ACM. doi:10.1145/3641519.3657493.
6. Peladeau, C.; Fourer, D.; Peeters, G. (2025). ["Audio Processor Parameters: Estimating Distributions Instead of Deterministic Values"](https://dafx25.dii.univpm.it/wp-content/uploads/2025/09/DAFx25_paper_19.pdf). *Proceedings of the 28th International Conference on Digital Audio Effects (DAFx25)*. 275–282.
