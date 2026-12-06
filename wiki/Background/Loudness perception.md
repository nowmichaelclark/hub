# Loudness perception

---

In psychoacoustics, **loudness** is the perceived strength of a sound, from soft to strong. It depends mainly on sound pressure, but also on frequency, bandwidth and duration, so two sounds at the same physical level can differ widely in loudness. The ear is most sensitive between about 1 and 5 kHz, and equal-loudness contours show how much the level of a pure tone at another frequency must change to sound as loud as a tone at 1 kHz. The phon and the sone are the classic units of loudness. Masking, in which one sound makes another harder to hear, and the summation of loudness across critical bands also change the loudness of complex sounds.

Broadcasters and streaming services measure loudness with the algorithm of Recommendation ITU-R BS.1770. It filters the signal with a simple frequency weighting, averages its power, and leaves out quiet passages with a gate. The results are in LUFS (Loudness Units relative to Full Scale), and differences are in LU, where one LU equals one decibel. The European Broadcasting Union (EBU) recommendation R 128 sets a target of -23 LUFS for broadcast programmes and adds a measure of the variation of loudness within a programme, the Loudness Range. Spotify normalizes music to -14 LUFS in its Normal setting.

**Contents**

- 1 Definition and units
- 2 Equal-loudness contours
- 3 Why equal levels can differ in loudness
  - 3.1 Bandwidth and critical bands
  - 3.2 Masking
  - 3.3 Duration
- 4 Loudness models
- 5 Measurement with ITU-R BS.1770
  - 5.1 The algorithm
  - 5.2 Validation
  - 5.3 True peak
- 6 Meters and loudness range
- 7 Loudness normalization
- 8 See also
- 9 References

## Definition and units

Loudness is a subjective impression of how intense a sound is. Besides the intensity or pressure of the sound, it depends on its frequency, its waveform and its duration.[1]

The loudness level of a sound is the sound pressure level of a 1 kHz tone that a listener judges equally loud, and its unit is the phon.[2] At 1 kHz, the phon and the decibel scales are the same. At other frequencies they differ, and a rumble at 30 Hz with a level of 110 dB is heard as only 90 phons. The phon only tells which sounds are equally loud. It is not a ratio scale, so a sound at 40 phons does not seem double the loudness of one at 20 phons.[3]

The sone is a unit for comparing the loudness of different sounds. One sone is defined as a loudness level of 40 phons at any frequency,[4] which is the loudness of a 1 kHz tone at 40 dB.[5] A rise of 10 phons makes a sine tone seem about twice as loud, so two sones correspond to 50 phons and four sones to 60 phons.[4] In formula form, `P = 40 + 10 log2(S)`, where `P` is the loudness level in phons and `S` is the loudness in sones.[3]

## Equal-loudness contours

An equal-loudness contour is a curve of the sound pressure levels at which pure tones of different frequencies sound equally loud. The curves are drawn in steps of 10 dB, with a 1 kHz tone as the reference, and are also called Fletcher-Munson curves.[6] Harvey Fletcher and W. A. Munson of Bell Telephone Laboratories published "Loudness, its definition, measurement and calculation" in the Journal of the Acoustical Society of America in 1933.[7]

The contours are lowest between 1 and 5 kHz, with a dip near 4 kHz, so hearing is keenest in that range. Tones above or below it need a much higher level to sound equally loud. The lowest contour is the threshold of hearing, and the highest is the threshold of pain. The A, B and C weighting networks of sound level meters were derived as the inverses of the Fletcher-Munson curves at 40, 70 and 100 dB.[6]

From 1956, contours based on free-field measurements by Robinson and Dadson were widely accepted. Questions about their general use were published in 1987, and new measurements of the contours then began in several countries. In 2004, Yôiti Suzuki and Hisashi Takeshima combined the results of 12 studies from the mid-1980s onward into a new set of contours. These differ most from the Robinson and Dadson curves below 500 Hz, where the gap often reaches 14 dB. Up to 60 phons, the new contours are broadly similar to those of Fletcher and Munson at middle frequencies.[8] The University of Salford states that the standard BS ISO 226, published in 2003, builds its contours from twelve references from Denmark, Germany, Japan and elsewhere, published between 1983 and 2002. It replaced a 1987 version based largely on Robinson and Dadson.[2]

## Why equal levels can differ in loudness

### Bandwidth and critical bands

A critical band is the narrowest band of frequencies around a given frequency that excites one and the same region of the basilar membrane in the inner ear. It sets how well the ear resolves tones that sound at the same time, and the audible range holds 24 critical bands of about one third of an octave each.[9] If two tones lie within one critical band and the total sound pressure level stays the same, the pair is no louder than one tone. If they lie more than a critical band apart, their combination is louder.[9] For components further apart than a critical band, the loudness of each, in sones, adds to the total.[1] Beats between close components also tend to make a sound louder.[1]

### Masking

Masking is the effect of one sound that makes another harder or impossible to hear. Its amount is the shift in threshold, in decibels, that makes the masked sound audible again. Masking also acts for some milliseconds before and after the sound that is masked, and these effects are called forward and backward masking.[10] One tone masks another most strongly when the other tone is higher in frequency, and this effect complicates the loudness of most complex sounds.[1] When two tones are closer together than one critical bandwidth, each partly masks the other, and the ear does not hear them as two separate sounds.[2]

### Duration

Below a duration of about half a second, short sounds seem softer, so they need more intensity to sound as loud as longer ones. The brain averages sound over about 35 ms, so a very short and intense impact sound is heard as less loud than its energy suggests, although its full energy still reaches the inner ear.[1] Exposure to a constant tone also lowers its apparent loudness over time, an effect called adaptation.[1]

## Loudness models

A loudness model predicts perceived loudness from a signal. The University of Salford describes a method that computes a specific loudness for each band of about one third of an octave, a width close to a critical band. The method then integrates the specific loudness over the critical-band scale, in Bark, to give a total loudness in sones.[2]

In a 2021 editorial in Frontiers in Psychology, Sabine Meunier, Maaike Van Eeckhoutte and Brian C. J. Moore discussed the most recent version of the time-varying loudness (TVL) model of Moore and colleagues. They reported studies in which temporal weights in loudness judgments were specific to frequency, a result that suggests that the ear integrates over time before it integrates across frequency. They also reported results that give some support to the 750 ms time constant of the TVL model.[11] The ITU recognizes that more complex methods built on psychoacoustic models could in future measure loudness better than its own simpler method.[12]

## Measurement with ITU-R BS.1770

### The algorithm

Recommendation ITU-R BS.1770 gives algorithms to measure the loudness and the true-peak level of audio programmes. Its first version dates from 2006, and the current version, BS.1770-5, from November 2023.[12] The ITU states that listeners want the loudness of programmes from different sources to be uniform, and that the usual level meters in production do not show subjective loudness.[12]

The algorithm for up to five main channels has four stages. The first is K-weighting, a filter of two stages. A shelving filter models the acoustic effect of the head as a rigid sphere, and a high-pass filter, the revised low-frequency B-curve (RLB), follows it. The second stage takes the mean square, or average power, of each channel. The third adds the channels with weights of 1.0 for the left, right and center channels and 1.41, about +1.5 dB, for the surround channels, and leaves out the low-frequency effects (LFE) channel. The last stage applies a gate to blocks of 400 ms that overlap by 75%.[12]

The loudness is `L = -0.691 + 10 log10(sum of G_i z_i)`, where `z_i` is the mean square of channel `i` after K-weighting and `G_i` is its channel weight. The constant -0.691 cancels the gain of the K-weighting at 997 Hz, the exact reference frequency, so a full-scale sine wave at that frequency in the left, center or right channel reads -3.01 LKFS. The ITU unit is LKFS, "Loudness, K-weighted, relative to nominal full scale". It behaves like a decibel, so a rise of 1 dB in signal level raises the reading by 1.[12] The EBU uses the name LUFS for the same unit.[13]

The gate has two thresholds. Blocks below an absolute threshold of -70 LKFS are dropped first. The loudness of the blocks that remain, less 10, gives a relative threshold, and the final loudness uses only the blocks above both thresholds.[12] The EBU states that this gated measure reflects the foreground loudness of a programme, and that it improves loudness matching for programmes whose loudness varies widely.[13]

### Validation

The method grew from a study of loudness meters for mono signals, in which a mean-square measure with the RLB weighting performed best of the meters tested, although some meters based on psychoacoustic models were as good within statistical significance. Plain unweighted mean square performed almost as well. The ITU wrote that these results suggest that, for typical mono broadcast material, a simple measure based on energy was about as reliable as more complex perceptual models.[12]

To test the multichannel algorithm, listeners matched the loudness of programme material to a reference played at 60 dBA, a typical level for watching television at home. They adjusted the level of each item in steps of 0.25 dB. The material came from television, radio, CDs and DVDs, and included music, drama, sport, news, sound effects, advertisements and speech in several languages. Over all 336 sequences of the three datasets, the correlation between the measured and the perceived loudness was 0.977.[12]

The ITU notes that measured loudness is only an estimate of subjective loudness, with some uncertainty that depends on the listeners, the material and the listening conditions. It also states that the algorithm is not in general suitable for estimating the loudness of pure tones.[12]

### True peak

The true-peak level is the highest point of the waveform in continuous time, and it can be higher than the largest sample. BS.1770 estimates it in five stages: an attenuation of 12.04 dB, which floating-point arithmetic does not need, four-times oversampling from 48 kHz to 192 kHz, a low-pass filter, an absolute value and a conversion to decibels true peak (dBTP).[12] The ITU notes that processes such as filtering and bit-rate reduction can raise peak levels, and that digital media overload abruptly.[12]

## Meters and loudness range

EBU Tech 3341, in its November 2023 version, defines "EBU Mode" for loudness meters, so that meters from different makers use the same terms, scales and methods. It has three time scales. Momentary loudness uses a sliding window of 0.4 s, short-term loudness a sliding window of 3 s, and integrated loudness the gated measurement of BS.1770 over a whole programme or segment. The momentary and short-term values are not gated.[14] A relative value or a range is given in LU, and an absolute value in LUFS. One LU equals one decibel. An EBU Mode meter offers a relative scale on which the target of -23 LUFS reads 0 LU.[14]

Loudness Range (LRA), defined in EBU Tech 3342, measures how much the loudness of a programme varies over a long time scale, in LU. It is computed from short-term loudness values in 3 s windows. Values below -70 LUFS are dropped, and then values more than 20 LU below the loudness of the remaining values. LRA is the difference between the 10th and the 95th percentiles of the values that remain.[15] The lower percentile stops a fade-out at the end of a track from dominating the result, and the upper percentile does the same for one very loud sound, for example a gunshot in a film. The gate keeps quiet background sounds and noise from inflating the range.[15]

The EBU states that LRA is not the same as dynamic range or crest factor. In its example, the DVD version of the film The Matrix has an LRA of 25 LU.[15] The EBU does not recommend LRA for programmes shorter than one minute, because they give too few short-term values.[13]

## Loudness normalization

EBU R 128 recommends that broadcasters normalize programmes by their average loudness, not by their peaks. The EBU states that normalization by peak level caused large differences in loudness between programmes and between channels, and that these differences cause most complaints from viewers and listeners.[13] In its 2023 version, R 128 sets a target of -23.0 LUFS for the programme loudness. A tolerance of ±1.0 LU is permitted where the target cannot be reached in practice, as in live programmes, and ±0.2 LU allows for measurement error in quality control. The true peak must not exceed -1 dBTP in production.[13] The whole signal is measured, with no special weight for speech, music or effects. The EBU also suggests the Loudness Range to describe how much a programme varies, and the maximum momentary and short-term loudness to find programmes that are too loud for their audience.[13]

Streaming services apply their own targets. As of December 2026, Spotify states that it normalizes tracks to -14 LUFS according to ITU 1770, in its Normal setting. Premium listeners can choose a Loud setting of -11 LUFS or a Quiet setting of -19 LUFS. In the Loud setting, a [[limiter|Background/Dynamics processing]] that starts at -1 dB stops distortion and clipping.[16] Spotify advises a master at -14 LUFS integrated, with a true peak below -1 dBTP, or below -2 dBTP for masters louder than -14 LUFS. It turns down louder tracks to reach the target, and its web player and third-party devices do not normalize.[16]

## See also

- [[Listening tests|Background/Listening tests]]
- [[Web Audio API|Background/Web Audio API]]
- [[Real-time audio programming|Background/Real-time audio programming]]

## References

1. ["Loudness"](https://www.sfu.ca/sonic-studio-webdav/handbook/Loudness.html). *Handbook for Acoustic Ecology, Simon Fraser University*. Retrieved December 6, 2026.
2. ["Loudness"](https://acoustics.salford.ac.uk/?p=712). *Acoustics Innovation Institute, University of Salford*. Retrieved December 6, 2026.
3. ["Phon"](https://www.sfu.ca/sonic-studio-webdav/handbook/Phon.html). *Handbook for Acoustic Ecology, Simon Fraser University*. Retrieved December 6, 2026.
4. ["Sone"](https://www.sfu.ca/sonic-studio-webdav/handbook/Sone.html). *Handbook for Acoustic Ecology, Simon Fraser University*. Retrieved December 6, 2026.
5. ["Perceptual Aspects of Hearing"](https://ccrma.stanford.edu/courses/150-2001/perceptual.html). *CCRMA, Stanford University, Music 150 course notes*. 2001. Retrieved December 6, 2026.
6. ["Equal Loudness Contours"](https://www.sfu.ca/sonic-studio-webdav/handbook/Equal_Loudness_Contours.html). *Handbook for Acoustic Ecology, Simon Fraser University*. Retrieved December 6, 2026.
7. Fletcher, H.; Munson, W. A. (1933). ["Loudness, Its Definition, Measurement and Calculation"](https://doi.org/10.1121/1.1915637). *Journal of the Acoustical Society of America*. 5 (2): 82–108. doi:10.1121/1.1915637.
8. Suzuki, Y.; Takeshima, H. (2004). ["Equal-loudness-level contours for pure tones"](https://doi.org/10.1121/1.1763601). *Journal of the Acoustical Society of America*. 116 (2): 918–933. doi:10.1121/1.1763601.
9. ["Critical Band and Critical Bandwidth"](https://www.sfu.ca/sonic-studio-webdav/handbook/Critical_Band.html). *Handbook for Acoustic Ecology, Simon Fraser University*. Retrieved December 6, 2026.
10. ["Mask or Masking"](https://www.sfu.ca/sonic-studio-webdav/handbook/Mask.html). *Handbook for Acoustic Ecology, Simon Fraser University*. Retrieved December 6, 2026.
11. Meunier, S.; Van Eeckhoutte, M.; Moore, B. C. J. (2021). ["Editorial: Loudness: From Neuroscience to Perception"](https://doi.org/10.3389/fpsyg.2021.785093). *Frontiers in Psychology*. 12: 785093. doi:10.3389/fpsyg.2021.785093.
12. ["Recommendation ITU-R BS.1770-5: Algorithms to measure audio programme loudness and true-peak audio level"](https://www.itu.int/dms_pubrec/itu-r/rec/bs/R-REC-BS.1770-5-202311-I!!PDF-E.pdf). *International Telecommunication Union*. November 2023. Retrieved December 6, 2026.
13. ["EBU R 128: Loudness normalisation and permitted maximum level of audio signals"](https://tech.ebu.ch/docs/r/r128.pdf). *European Broadcasting Union*. November 2023. Retrieved December 6, 2026.
14. ["EBU Tech 3341: Loudness Metering: 'EBU Mode' metering to supplement EBU R 128 loudness normalization"](https://tech.ebu.ch/docs/tech/tech3341.pdf). *European Broadcasting Union*. November 2023. Retrieved December 6, 2026.
15. ["EBU Tech 3342: Loudness Range: A measure to supplement EBU R 128 loudness normalization"](https://tech.ebu.ch/docs/tech/tech3342.pdf). *European Broadcasting Union*. November 2023. Retrieved December 6, 2026.
16. ["Loudness normalization on Spotify"](https://support.spotify.com/us/artists/article/loudness-normalization/). *Spotify for Artists*. Retrieved December 6, 2026.
