# Dynamics processing

---

In audio engineering, **dynamics processing** is the automatic control of the level of a signal by a gain that follows the signal itself. A **compressor** turns the gain down when the level rises above a threshold, so the loud parts come closer to the quiet parts. A **limiter** is a fast compressor with a very high ratio, which keeps the peaks of a signal under a fixed ceiling. A clipper flattens the waveform at a ceiling, and a soft clipper rounds the corners of that flattening. Expanders and gates do the opposite of a compressor and make quiet signals quieter.

Compressors began in film sound in the 1930s and then spread to music recording. Every compressor measures the level of its input in a side chain, maps that level to a gain with a curve set by a threshold, a ratio and a knee, and smooths the gain with an attack and a release time. Fast changes of gain distort the sound, and slow ones let peaks through or make the level audibly rise and fall, an effect called pumping. Digital limiters solve part of this conflict with lookahead: they delay the signal a little, so that the gain can start to fall before a peak arrives.

When another signal drives the side chain, the result is sidechain compression. It can duck music under a voice-over, and dance music producers use a kick drum to push the rest of a mix down on each beat, so that the track pumps in time. On the master bus, the final stage of a mix, a gentle compressor often binds the parts together, and a limiter at the end keeps the output from clipping in the digital-to-analog converter.

**Contents**

- 1 Definitions
- 2 History
- 3 Compressors
  - 3.1 The gain curve
  - 3.2 Level detection
  - 3.3 Attack and release
  - 3.4 Gain elements
- 4 Limiters
  - 4.1 Lookahead
  - 4.2 Inter-sample peaks
- 5 Clipping and soft clipping
- 6 Expanders and gates
- 7 Sidechain compression
  - 7.1 Ducking and de-essing
  - 7.2 Pumping against a kick drum
- 8 The master bus
- 9 Compressors in software
- 10 See also
- 11 References

## Definitions

The dynamic range of a signal is the difference in level between its loudest and its quietest parts. Paul White, writing in Sound On Sound in 1997, describes a compressor as a device that reduces this range by applying gain reduction whenever the input goes above a set level. A part of the circuit called the side chain watches the level of the input and makes the control signal for a gain element, which sits in the path of the audio. Most compressors also have an output control, called makeup gain, to restore the level that the compression took away. With makeup gain, a compressor can also be thought of as a device that makes the quiet sounds louder.[1]

Compression has costs as well. White notes that when makeup gain brings the signal back to its former peak level, each decibel of compression makes the signal-to-noise ratio one decibel worse.[1] The reference manual of Ableton Live warns that more than about 6 dB of gain reduction can change a sound strongly and damage its dynamic structure, and that this damage cannot be undone at a later stage of production.[2]

## History

Compressors were first made to keep the levels of location sound for films under control, soon after the film industry turned to talking pictures. Music recording took them up later.[1] In an account on Ableton's blog, David Abravanel credits the first uses of a side chain to the film sound engineer Douglas Shearer in the 1930s. Shearer wanted to tame the sibilance of dialogue, and he designed a compressor whose side chain contained an equalizer, which made it an early de-esser.[3]

Heavy compression as a sound in its own right came later. Abravanel cites the drums on the Beatles' "Tomorrow Never Knows" (1966), which the engineer Geoff Emerick compressed heavily.[3] Solid State Logic added a stereo bus compressor with voltage-controlled amplifiers to its G-series mixing consoles in the 1980s, and it came to be known as a "mix glue" compressor.[4] Ableton's Glue Compressor, made with the plug-in company Cytomic, models a bus compressor from a well-known mixing console of the 1980s.[2]

## Compressors

### The gain curve

The threshold is the level at which compression starts. The ratio sets how much a signal above the threshold is turned down. It is given in decibels: at a ratio of 3:1, a rise of 3 dB in the input above the threshold gives a rise of only 1 dB in the output, and a rise of 6 dB gives 2 dB. In general, a compressor with threshold `T`, ratio `R` and a hard knee gives an output level of `T + (L - T) / R` for an input level `L` above `T`, with all levels in decibels. A ratio of 1:1 does nothing.[2]

The knee sets how the curve bends at the threshold. With a hard knee, nothing happens below the threshold and the full ratio applies at once above it. With a soft knee, the compressor starts gently below the threshold, at a low ratio, and the ratio rises over a range of about 10 dB.[1] Ableton gives an example: with a knee of 10 dB and a threshold of -20 dB, light compression starts at -30 dB, and signals at -10 dB get the full ratio.[2] White wrote in 1996 that soft-knee settings are popular for whole mixes.[5]

The Web Audio API states the curve precisely. Its compressor's curve has three parts: the identity below the threshold, then a soft knee that must rise steadily, and then a straight line with a slope of `1/ratio` above the knee. With a knee of 0 dB, the node is a hard-knee compressor.[6]

### Level detection

The side chain must decide what the level of the signal is. A peak detector reacts to each peak, however short. A detector of the root-mean-square (RMS) level reacts to an average over a short time.[1] White writes that an RMS detector behaves rather like the human ear, and that the two kinds differ most on music with percussion.[5] Ableton's manual says that its Peak mode is more aggressive and precise and suits limiting, while its RMS mode is closer to the way people hear loudness and is usually considered more musical.[2]

In a digital design, the detector is often a simple lowpass filter on the absolute value of the signal. Perttu Hämäläinen, in a 2002 paper on digital peak limiters, gives the usual form as `e(n) = a * |x(n)| + (1 - a) * e(n - 1)`. Here `x` is the input, `e` is the detected envelope, `n` is the sample number, and the coefficient `a` sets how fast the detector follows the signal. The coefficient usually has one value while the level rises and another while it falls, which gives separate attack and release times.[7]

### Attack and release

The attack time is how long the compressor takes to reach full gain reduction after the signal passes the threshold. The release time is how long it takes to return to normal after the signal falls below the threshold.[2] White gives 1 to 20 milliseconds as a typical first attack setting for music, and 0.2 to 0.6 seconds as a good first release setting.[5] Ableton's manual says that a short attack of 10 to 50 milliseconds lets peaks pass unprocessed and stresses the start of each sound, which keeps some of its dynamics.[2]

Very short times distort the sound. Ableton's manual says that extremely short attack times take the life out of a signal and can give a slight buzz of distortion.[2] White describes a hold time, a pause before the release begins, that prevents distortion when the attack and release are very fast, most of all on bass. In his example, a hold of 50 milliseconds keeps this kind of distortion away down to 20 Hz.[5] A release that is too short makes the level audibly rise and fall, which is called pumping. White's rule is to set the release as short as possible without pumping.[1] Ableton's manual adds that some engineers use pumping on purpose on a full drum kit, for a sucking effect.[2]

Some compressors set their own release time from the program material. Ableton's Glue Compressor uses two release times in its Auto mode: a slow one as a base and a fast one that reacts to transients.[2]

### Gain elements

Analog compressors differ in the part that changes the gain. Will Haas, in a 2008 guide in Sound On Sound, describes four kinds that are common on a mix bus. An optical compressor uses a photo-optical detector. A variable-mu compressor changes the bias of a vacuum tube to change its gain, as in the Fairchild 660 and 670. A VCA compressor uses a voltage-controlled amplifier, as in the SSL G-series bus compressor and the API 2500. A FET compressor uses a field-effect transistor much as a triode tube is used, and its attack is much faster, so FET units are often treated as limiters.[8] White writes that tube and FET compressors add a little even-harmonic distortion, that photocell designs tend to sound gentle, and that a good VCA design can be almost fully transparent.[1]

## Limiters

A limiter keeps the output from going above a set level. Ableton's manual calls a limiter in essence a compressor with an infinite ratio, and recommends one on the master track to prevent clipping in the digital-to-analog converter.[2] Hugh Robjohns, the technical editor of Sound On Sound, writes in 2026 that a limiter is mainly a protective device. A limiter senses peaks, where a compressor usually senses an average level. Its release, around 50 milliseconds in his example, is faster than a compressor's. Most limiters have a ratio of about 20:1, and the ideal "brickwall" limiter has an infinite ratio.[9]

A fast limiter faces a conflict. Its output is the input multiplied by a gain that changes over time. Hämäläinen notes that, by the convolution theorem, this multiplication smears the spectrum of the input with the spectrum of the gain, so a faster and sharper gain gives stronger artifacts. An instant attack gives sharp changes of gain that are heard as clicks. A slower attack lets the start of a peak through, and the output clips.[7] Robjohns states the same trade-off: an attack that is too fast distorts transients, and one that is too slow lets short peaks overshoot. Analog limiters rarely have an attack faster than just under one millisecond.[9]

### Lookahead

A digital limiter can delay the audio by a short time while its side chain sees the signal at once. The gain can then start to fall before a peak reaches the output, with an attack that is not zero.[7] Robjohns writes that the delay is usually a few hundred microseconds, and that it is easy to build in digital form but hard in analog form.[9] Ableton's Limiter offers lookahead times of 1.5, 3 and 6 milliseconds. Shorter times allow more compression but can add distortion, most of all on bass sounds, and a longer lookahead adds more latency.[2]

Hämäläinen shows that a delay alone does not stop all clipping. A peak shorter than the delay can still pass, because the gain starts to fall and then rises again before the peak reaches the output. His design adds a running maximum filter to the side chain, so that the detector aims a little above the highest sample in the delay line. He calls the result fail-safe: no input can make the output clip. He wrote it for interactive programs such as games, where the sound depends on the player and cannot be predicted. He had not run listening tests on the length of the delay, but in his own view a delay of 64 samples already gave good results.[7]

### Inter-sample peaks

A digital signal can reach a higher level between its samples than at any sample, when a converter rebuilds the continuous waveform. Robjohns writes in 2016 that such inter-sample peaks arise only when the waveform is reconstructed: in digital-to-analog conversion, in sample-rate conversion and in lossy codecs such as MP3. A true-peak meter and a true-peak limiter help to avoid them.[10] The European Broadcasting Union's tests for loudness meters include a sine wave at a quarter of the sample rate, with an amplitude of 1.41 times full scale and a phase of 45 degrees. Its samples fall where the wave is at about 71 percent of its height, so they come close to full scale, but the meter must read a true peak of +3.0 dBTP.[11] Ableton's Limiter has a True Peak mode that prevents inter-sample peaks.[2] The measurement itself is described in [[Loudness perception|Background/Loudness perception]].

## Clipping and soft clipping

A hard clipper sets every sample above a ceiling to the ceiling. A soft clipper is like a hard clipper with its corners smoothed. Julius O. Smith of Stanford's Center for Computer Research in Music and Acoustics (CCRMA) gives a common cubic form: `f(x) = x - x^3 / 3` for `x` between -1 and 1, with the output held at 2/3 above 1 and at -2/3 below -1. A gain before the clipper sets how much distortion it gives.[12]

A nonlinear element of this kind widens the bandwidth of a signal. In a digital system, the new frequencies above half the sample rate fold back as aliasing, and in a feedback loop the effect grows on each pass.[13] Oversampling, processing at a higher sample rate, is one remedy: Ableton's Glue Compressor can run at twice the sample rate, which may reduce aliasing and harshness on transients. Its soft clip switch is a fixed waveshaper that limits the maximum output to -0.5 dB, and the manual warns that it is not a transparent limiter and will distort the signal.[2] Ableton's Limiter also has a Soft Clip mode that adds soft clipping as signals near the ceiling.[2]

## Expanders and gates

An expander turns quiet signals down further, so it widens the dynamic range. In Ableton's Compressor in Expand mode, a ratio of 1:2 means that the output rises by 2 dB for each 1 dB rise in the input.[2] A gate is an extreme expander: it closes below its threshold. Its attack time sets how fast it opens, a hold time keeps it open after the signal falls, and a release time sets how fast it closes. A floor control sets how far the closed gate turns the signal down, from full silence to no change. A very short attack can give clicks.[2]

## Sidechain compression

### Ducking and de-essing

A compressor with a side-chain input can take its control signal from a second source, so that one signal sets the gain of another.[5] White wrote in 1996 that this is often used to lower background music while a voice-over speaks, and he suggested a release of about a second as a start.[5] Abravanel describes this use, called ducking, as the reduction of one signal in proportion to the level of another, with the example of a song that drops while a radio DJ talks.[3]

A filter in the side chain makes the compressor react to one band of frequencies. A de-esser uses an equalizer in the side chain, tuned to the sibilance of a voice. White placed most sibilance between 5 and 10 kHz in 1996, and in the 4 to 8 kHz part of the spectrum in 1997.[5][1] White adds that a plain compressor with such a side chain works, but it turns down the whole voice on each sibilant, and that dedicated de-essers exist for the task.[1]

### Pumping against a kick drum

In dance music, the kick drum often drives a compressor on the rest of the mix, so that each beat pulls the mix down and the track pumps around the kick.[14] Abravanel connects the sound with the French house scene, which he calls French Touch, and names Daft Punk, Motorbass and Cassius. Their music was built on samples of older funk and pop records. Sidechaining let a full sample sit next to a loud kick, with low thresholds and high ratios. He reports that Daft Punk's albums Homework and Discovery used an Alesis 3630 compressor for the effect, and he names Eric Prydz's "Call On Me" as a pumping pop hit.[3] He also names Andy Stott and Emptyset for tracks that breathe in the same way.[3]

Simon Price, writing in Sound On Sound in 2008, gives settings for the effect: a threshold near -25 dB and a ratio of 16:1 or more. An attack that is too fast flattens and distorts the mix, and one that is too slow weakens the effect. A short release brings out the kick, and a longer one makes the rest of the mix pump more. In his patch, the kick is split, so that one copy plays in the mix and another feeds the side chain.[14] Robin Vincent, in 2024, gives a threshold of about -30 dB for the strong pumping of EDM, and about -20 dB with shorter attack and release for a gentler result. A trigger that should not be heard, such as a click track, can feed the side chain without reaching the mix.[15]

## The master bus

The master bus, also called the mix bus, is the main stereo bus of a mix. Haas describes mix-bus compression as mixing through a stereo compressor on this bus from the start, not adding one just before the mix is printed, and writes that it can glue the parts of a mix together. He suggests a low ratio such as 1.5:1 or 2:1, medium attack and release, and a threshold that gives only about 1 to 3 dB of gain reduction. The mastering engineer Peter J. Moore, quoted by Haas, suggests an attack of about 50 milliseconds and a release of about 250 milliseconds, and says that even 1 dB of gain reduction makes a difference. A release that is too fast pumps, and one that is too slow on a fast track chokes the mix. A filter in the side chain can keep the kick from driving the compressor.[8] A review of SSL's Bus+ in 2022 describes the usual glue setting as light gain reduction at 2:1 with automatic release.[4]

A limiter usually comes last. Ableton's manual advises that a limiter on the master track should be the last device in its chain, with the master volume below 0 dB, because any later effect can add gain.[2] Haas warns against a limiter added to a final mix only to make it sound louder, and notes that the mastering engineer adds compression if it is needed.[8] Robjohns suggests that where the true-peak level of the output is critical, the threshold should sit one or two decibels below the highest allowed peak.[9] In a 2016 answer about a mix that distorted in a car, he suggested, as a test, a new master with the limiter at -3 dBFS to leave more headroom.[10]

## Compressors in software

The Web Audio API, a standard of the World Wide Web Consortium (W3C) for audio in browsers, defines a `DynamicsCompressorNode`. The specification says that compression helps to control the overall level and to avoid clipping when a game or musical application plays many sounds at once. The node has five parameters, with these defaults: a threshold of -24 dB, a knee of 30 dB, a ratio of 12, an attack of 0.003 seconds and a release of 0.25 seconds. The attack is defined as the time to reduce the gain by 10 dB, and the release as the time to raise it by 10 dB. A read-only value, `reduction`, reports the current gain reduction in decibels for metering.[6]

The specification describes the node as a fixed delay of 0.006 seconds, a gain stage and an envelope follower. The delay is a fixed lookahead, so the node adds latency to the chain. The envelope follower works out the gain reduction for each sample from the compression curve, the attack and the release. The browser may choose the exact shapes of the knee and of the attack and release curves, within stated limits, and it may release faster under harder compression. The node then applies a fixed makeup gain, which depends only on the threshold, knee and ratio: the curve is applied to a full-scale input of 1.0, and the makeup gain is the inverse of the result raised to the power 0.6. The node has no side-chain input.[6]

## See also

- [[Loudness perception|Background/Loudness perception]]
- [[Reverb and delay|Background/Reverb and delay]]
- [[Web Audio API|Background/Web Audio API]]
- [[Real-time audio programming|Background/Real-time audio programming]]
- [[Listening tests|Background/Listening tests]]

## References

1. White, Paul (April 1997). ["Compressors"](https://www.soundonsound.com/techniques/compressors). *Sound On Sound*. Retrieved December 6, 2026.
2. ["Live Audio Effect Reference"](https://www.ableton.com/en/manual/live-audio-effect-reference/). *Ableton Reference Manual Version 12*. Ableton. Retrieved December 6, 2026.
3. Abravanel, David (March 27, 2018). ["Sidechain Compression: Part 1 – Concepts and History"](https://www.ableton.com/en/blog/sidechain-compression-part-1/). *Ableton*. Retrieved December 6, 2026.
4. Houghton, Matt (May 2022). ["Solid State Logic The Bus+"](https://www.soundonsound.com/reviews/ssl-the-bus-plus). *Sound On Sound*. Retrieved December 6, 2026.
5. White, Paul (April 1996). ["Compression & Limiting"](https://www.soundonsound.com/techniques/compression-limiting). *Sound On Sound*. Retrieved December 6, 2026.
6. Adenot, Paul; Choi, Hongchan, eds. (September 22, 2026). ["Web Audio API 1.1"](https://www.w3.org/TR/webaudio-1.1/). *W3C Working Draft*. World Wide Web Consortium. Retrieved December 6, 2026.
7. Hämäläinen, Perttu (2002). ["Smoothing of the Control Signal without Clipped Output in Digital Peak Limiters"](https://dafx.de/paper-archive/2002/DAFX02_Hamalainen_smoothing_peak_limiters.pdf). *Proceedings of the 5th International Conference on Digital Audio Effects (DAFx-02)*. Hamburg. 195-198.
8. Haas, Will (May 2008). ["The SOS Guide To Mix Compression"](https://www.soundonsound.com/techniques/sos-guide-mix-compression). *Sound On Sound*. Retrieved December 6, 2026.
9. Robjohns, Hugh (March 2026). ["Q. Is there more to a Limiter than a Compressor with an infinite ratio?"](https://www.soundonsound.com/sound-advice/q-there-more-limiter-compressor-infinite-ratio). *Sound On Sound*. Retrieved December 6, 2026.
10. Robjohns, Hugh (December 2016). ["Q. Are inter-sample peaks causing my mix to distort in my client's car?"](https://www.soundonsound.com/sound-advice/q-inter-sample-peaks-causing-mix-distortion). *Sound On Sound*. Retrieved December 6, 2026.
11. ["Tech 3341: Loudness Metering: 'EBU Mode' Metering to Supplement EBU R 128 Loudness Normalization"](https://tech.ebu.ch/docs/tech/tech3341.pdf). *European Broadcasting Union*. November 2023. Retrieved December 6, 2026.
12. Smith, Julius O., III. ["Soft Clipping"](https://ccrma.stanford.edu/~jos/pasp/Soft_Clipping.html). *Physical Audio Signal Processing*. CCRMA, Stanford University. Retrieved December 6, 2026.
13. Smith, Julius O., III. ["Nonlinear Elements"](https://ccrma.stanford.edu/~jos/pasp/Nonlinear_Elements.html). *Physical Audio Signal Processing*. CCRMA, Stanford University. Retrieved December 6, 2026.
14. Price, Simon (September 2008). ["Side-chain Compression In Reason"](https://www.soundonsound.com/techniques/side-chain-compression-reason). *Sound On Sound*. Retrieved December 6, 2026.
15. Vincent, Robin (September 2024). ["Studio One: How To Do Side-chaining"](https://www.soundonsound.com/techniques/studio-one-how-do-side-chaining). *Sound On Sound*. Retrieved December 6, 2026.
