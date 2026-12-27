# Echo filters for the reverb

**Echo filters for the reverb** is an experiment on the reverb of Ballad Falls (December 27, 2026). The reverb has six delay lines side by side, and its echoes stay thin: one can hear a flutter instead of a room. An idea from the hub, to let the lines feed each other through a table, did not pass. A much older cure did: four very short allpass filters after the lines. They fill the echo to the density of noise within a tenth of a second for 2 percent more work in the mix. In most loops the reverb is so quiet that the difference will be hard to hear.

**This was not new, and it is closed.** The hub missed that Ballad Falls had tried the same cure three weeks earlier. On December 6, 2026 Mikey heard the reverb with four allpasses beside the one without them and chose the one without ([[The mix, reviewed|Ballad Falls/What the ears found/The mix, reviewed]], item 129). So the reverb stays as it is.

## The question

[[New methods for the composer|Ballad Falls/New methods for the composer]] called the table of a [[feedback delay network|Background/Feedback delay networks]] the strongest idea for the sound. That first test used the default settings in the code, a gain of 0.8 and a lowpass at 2,400 Hz. The loops never use them. Over 3,000 loops the gain is 0.74 in most and 0.71 in the lowest one percent, and the lowpass lies between 2,100 and 3,800 Hz.

The yes was fixed beforehand: at the real settings, an echo density of 0.7 or more after 0.2 s, a tail at least 2 dB more even, the same decay and loudness, and at most 10 percent more work in the mix.

## Two ways

1. **The table.** The six lines feed each other through 36 fixed numbers that keep energy, and each line gets the gain that fits its length. A search looked for the best table at the real settings.
2. **The allpasses.** The sum of the lines goes through four allpass filters of 4.2, 5.8, 7.6 and 12.2 ms with gains of 0.56, 0.65, 0.66 and 0.59. An allpass repeats a sound in a thick row of small echoes and leaves the level of every held tone alone ([[Reverb and delay|Background/Reverb and delay]]). The delays came from a search too. They keep away from the four that the stereo side uses, or both sides would play the same room and the width would shrink.

## Results

A click through the core's own mix, 48 kHz. Density is 1 for noise.

| | Density at 0.05, 0.1, 0.2, 0.4 s | Unevenness of the tail, 100 to 400 and 400 to 1,500 Hz | Spread of held notes | Work of a mix block |
|---|---|---|---|---|
| Full, now | 0.08, 0.17, 0.19, 0.11 | 6.5, 6.9 dB | 3.7 dB | 1 |
| Full, table | 0.23, 0.47, 0.69, 0.71 | 6.7, 7.0 dB | 3.8 dB | 1.05 to 1.06 |
| **Full, four allpasses** | 0.61, 0.89, 1.14, 0.97 | 6.4, 7.0 dB | 3.7 dB | 1.02 |
| Lite, now | 0.04, 0.15, 0.09, 0.10 | 10.4, 10.7 dB | 3.2 dB | 1 |
| Lite, table | 0.10, 0.25, 0.30, 0.66 | 8.7, 8.2 dB | **6.0 dB** | 1.02 |
| **Lite, four allpasses** | 0.48, 0.91, 0.89, 0.71 | 10.7, 11.0 dB | 3.2 dB | 1.02 to 1.03 |
| Noise that decays | 1 | 5.5, 5.6 dB | | |

- **Neither way made the tail more even.** That part of the yes failed. A tail of one second is short, and six lines have few tones to fill it with.
- **The table makes Lite worse.** Some held notes would ring twice as loud as others. Nothing in the first test had looked at that.
- **Decay and loudness stay.** The tail still falls by 60 dB in 0.93 to 1.01 s. Over 80 loops of 40 s the loudness moved by 0.01 dB on average and 0.17 dB at most, and the true peak by 0.23 dB at most.
- **Whole loops cost the same.** In WebAssembly, six loops took the same share of the time with and without the allpasses, within the noise of the clock.
- **Memory:** 40 kB more in a mix of 4.5 MB, in the build for 192 kHz.

## How much of it can be heard

Over 24 loops the changed sound lay between 15 and 39 dB under the loop, and 31 dB in the middle one. The reverb of Ballad Falls is quiet, so only sparse loops with bells or a lone tune show it. Three such loops went to Mikey as files, with the versions in a shuffled order.

## For the app

Nothing to build. Item 129 of Ballad Falls made the same change with other delays (4.3, 9.7, 15.1 and 20.3 ms), and its test and this one agree: the echoes become as dense as noise, for work that is hard to measure. Two things spoke against it there. Mikey's answer to the clips was "for Mix 4, the reverb, B is fine", and B had no allpasses. And in one long piece the step in loudness between two sections grew from 2.99 to 3.28 LU, past the limit of 3. This lab did not run that check.

The patch stays in the lab as flag 8 of `lab/sound/lab.patch`, for commit 00341dd. The lesson for the next test is to search a project's decisions before the question is written.

## Repeat it

`lab/sound/setup.sh`, then `python3 lab/sound/reverb.py` and the example `labcost`. The output is in `lab/results/s1-reverb.txt` and `s1-s3-cost.txt`.

## Related pages

- [[Lab]]
- [[New methods for the composer|Ballad Falls/New methods for the composer]]
- [[Reverb and delay|Background/Reverb and delay]]
- [[Feedback delay networks|Background/Feedback delay networks]]

## Sources

- The runs of December 27, 2026, with rustc 1.99.0 for Ballad Falls and 1.100.1 for Broken Friends.
