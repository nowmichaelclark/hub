# Plucked strings

---

In sound synthesis, the physical modeling of **plucked strings** makes the sound of a guitar or a similar instrument by simulating a vibrating string in a few simple steps, instead of playing back recordings. The basic method is the Karplus-Strong algorithm. It fills a short delay line with random numbers, reads it in a loop, and smooths it a little on each pass. The length of the loop sets the pitch, and the smoothing makes the high harmonics die away sooner than the low ones, much as they do on a real string. The method does a small, fixed amount of work for each sample, and its first form needs no multiplications.

Kevin Karplus and Alex Strong found the method at Stanford University, and it was published in 1983 together with an extended version by David Jaffe and Julius O. Smith. The extensions added filters for tuning, pick position, pick direction and loudness. Smith later showed that the loop is a special case of a digital waveguide, which models a string as two waves that travel in opposite directions. With the losses of a string lumped at a few points, a waveguide costs very little to compute, and Yamaha used waveguides in its VL1 synthesizer of 1994. Commuted synthesis then folds the instrument body into the excitation signal. Waveguide models have also been made for the harpsichord, and for the concert harp, whose strings ring in sympathy with each other through its body. Not every plucked or struck instrument fits a string model: the tines of a kalimba vibrate like thin bars, with an overtone that is not a whole-number multiple of the fundamental.

| **Plucked-string synthesis** | |
|---|---|
| Field | Sound synthesis; physical modeling |
| Basic method | Karplus-Strong algorithm |
| Inventors | Kevin Karplus and Alex Strong, Stanford University |
| First papers | 1983, Computer Music Journal |
| Patent | US 4,649,783, granted March 17, 1987 |
| General form | Digital waveguide |
| Early commercial waveguide synthesizer | Yamaha VL1 (1994) |

**Contents**

- 1 Definition
- 2 History
  - 2.1 Karplus and Strong
  - 2.2 Extensions and waveguides
- 3 Principles
  - 3.1 The Karplus-Strong loop
  - 3.2 Pitch, tuning and decay
  - 3.3 The extended algorithm
  - 3.4 Digital waveguides
  - 3.5 Commuted synthesis
- 4 Acoustic plucked strings
- 5 Struck tines and bars
- 6 Cost
- 7 Limits
- 8 See also
- 9 References

## Definition

A plucked-string model imitates four parts of a real string. A delay line stands for the travel of the wave along the string, feedback stands for its reflection at the ends, a gain and a low-pass filter stand for the loss of energy, and a short burst of noise stands for the pluck.[1] In the Karplus-Strong algorithm in its strict sense, the "pluck" is the starting content of the delay line, which is a set of [[random numbers|Background/Seeded randomness]], or white noise. In practice the noise is often low-pass filtered first.[2] The delay line, the same part that [[delay and reverb effects|Background/Reverb and delay]] are built from, is a table of `M` samples that the algorithm reads in a loop.[1]

## History

### Karplus and Strong

Kevin Karplus and Alex Strong were computer science students at Stanford University who were trying out wavetable synthesis on an 8-bit microcomputer. Strong's idea was to average each sample with its neighbor every time the table was read, so that the timbre would change during the note. The result sounded strangely like a string, whatever the table held at the start, and the two settled on random numbers as the usual starting content.[3] On his own page at the University of California, Santa Cruz, Karplus dates the work to about 1979. He writes that the method made fairly realistic plucked-string sounds with almost no computation, and that it played two or three sounds at once, in real time, on an 8080A microprocessor. Their paper, "Digital Synthesis of Plucked-String and Drum Timbres", appeared in the Computer Music Journal, volume 7, number 2, in the summer of 1983. Karplus adds that several companies licensed the method from Stanford, but that he had not seen a product from them that used it.[4]

Their patent, "Wavetable-modification instrument and method for generating musical sound", names Strong and Karplus as inventors and Stanford as assignee. It has a priority date of February 2, 1983, was filed on May 24, 1984, and was granted on March 17, 1987, as US 4,649,783. Google Patents gives its expected expiry as March 17, 2004.[5] The patent describes the modification of each sample as an average of two neighboring delayed outputs, and it says that the filter simulates the string of a mechanical instrument.[5]

### Extensions and waveguides

In 1983 the Karplus-Strong algorithm and the Extended Karplus-Strong (EKS) algorithm of David Jaffe and Julius O. Smith were published in the same issue of the Computer Music Journal. Jaffe, a composition student at Stanford's Center for Computer Research in Music and Acoustics (CCRMA), had shown the extended algorithm in his piece "Silicon Valley Breakdown" of 1982.[3] Smith noticed that the filtered delay loop was built like the response of an ideal string that vibrates without loss. This insight later let him derive the whole algorithm from a waveguide model of a string, as one particular case of it.[3]

Digital waveguides were developed in 1985 and 1986, first as a stable kit for building reverberators, and in the next year they were extended to vibrating strings and to the single tubes of clarinet-like instruments. They were presented with sound examples at the International Computer Music Conference of 1986, where Yamaha's chief engineer was in the audience. Yamaha hired consultants to evaluate the method, began development in 1989, and introduced the resulting VL1 in the United States at the NAMM show of 1994 in Los Angeles.[6] Martin Russ, reviewing the VL1 in Sound On Sound in July 1994, wrote that its physical modeling was based on Smith's work and licensed from Stanford. The VL1 modeled blown and bowed instruments, played at most two notes at once, and sold in the United Kingdom for £3,999.[7]

## Principles

### The Karplus-Strong loop

The loop starts with one period of white noise in a table of `M` samples. Each new output sample is the average of the sample `M` steps back and the one `M + 1` steps back, times a gain `g`: `y[n] = x[n] + g * (y[n - M] + y[n - M - 1]) / 2`. Here `y` is the output, `x` is the input, which holds the noise only at the start, and `n` counts samples. In the original algorithm, `g` is one.[1] The two-point average is a simple low-pass filter, and in its plain form it needs no multiplications.[3]

The noise in the table is the excitation, and its exact values matter little, since almost any starting table sounded like a string.[3] Low-pass filtering the noise before the note gives a control of loudness, because real strings sound brighter when they are played harder.[2]

### Pitch, tuning and decay

The delay line holds one period of the note, so its length sets the pitch. The length in samples is the sample rate `fs` divided by the frequency `f`, rounded to a whole number: `M = round(fs / f)`. At 44,100 samples a second, a delay of 100 samples gives 441 hertz.[1] Rounding has a cost. A loop of whole samples can play only the frequencies `fs / M`, and the error grows with pitch: at the same sample rate, 11 samples give about 4,009 hertz and 10 samples give 4,410 hertz, a step of about ten percent.[1] Jaffe and Smith solved this with an allpass filter in the loop, a filter that delays a signal without changing its level, although its delay is exact only at low frequencies.[1] In the extended algorithm, a first-order allpass filter adds a delay of between 0.2 and 1.2 samples, which tunes the loop between whole sample lengths.[8]

Every trip around the loop passes the signal through the low-pass filter once, so the higher a harmonic is, the more it loses on each trip. A plucked note therefore starts bright and becomes mellow as it rings, as on a real string.[1] The patent describes the same effect.[5] High notes also die faster than low ones, because their short loops make more trips each second. To make a note last for a set time, the gain `g` must depend on both that time and the pitch.[1]

### The extended algorithm

The EKS adds a set of filters to the loop. A pick-direction filter, a one-pole low-pass filter, models whether the string is plucked one way or the other. A pick-position comb filter imitates the point along the string where it is plucked. A string-damping filter models the losses of the string, and its gain must not exceed one at any frequency, or the loop becomes unstable. A string-stiffness allpass filter models a stiff string, the tuning allpass filter sets the pitch between whole samples, and a dynamic-level low-pass filter has a bandwidth that follows the loudness of the note. In the extended algorithm the loop length `N` is the pitch period in samples, which is twice the length of the string.[8]

### Digital waveguides

It has been known since 1747 that the motion of an ideal string equals two traveling waves that move in opposite directions, added together. A lossless digital waveguide follows this idea directly. It is a delay line that runs in both directions, with one line for the wave that goes left and one for the wave that goes right.[9] At each fixed end of a string, the wave reflects with opposite sign, so the model multiplies it by minus one.[10] Smith says that such a two-way delay line can model any linear acoustic system that has only one dimension.[9]

Real strings lose energy and spread their frequencies a little, so a physical model needs some filtering inside the waveguide.[9] In about 1985 Smith found that a simple traveling-wave model, with its losses and dispersion lumped at a few points, keeps the musical expression of a string at very low computational cost.[3] For efficiency, a run of delay-line sections between two points of interest can be merged into one delay of `M` samples, with a single filter that stands for the losses and dispersion along it. A further step, the single delay loop, replaces the two delay lines with one feedback loop. Välimäki and colleagues note that its signals no longer match physical waves, so it is a source-filter model and not a strict physical one, although it is often still called a waveguide. They place extensions of the Karplus-Strong model between waveguides and source-filter models.[10]

### Commuted synthesis

In a real instrument the strings pass their vibration through a bridge to a resonating body, which shapes the spectrum of the sound. Since the string and the body behave as nearly linear systems that do not change in time, their order in the model can be swapped. The impulse response of the body, which is its reply to a single click, can then be stored and used as the excitation of the string. The simplest form "plucks" the string with the windowed body response. This replaces an expensive body filter with a table lookup, which matters most in synthesizers that play many [[voices|Background/Voice budget]] on one processor. The excitation table can be shortened by converting it to minimum phase or by fading it out with an exponential window.[11]

Vesa Välimäki and colleagues used the same ideas for the harpsichord, a keyboard instrument whose strings are plucked, in a paper of 2004. Their string model is a digital waveguide with a changed loss filter that gives finer control over how fast each note decays, and it uses a version of commuted waveguide synthesis. A digital filter stands for the soundboard. It was designed from impulse responses recorded at the bridge, and it takes the output of the string models and imitates the reverberant soundbox. A recorded sample, triggered when a key is let go, supplies the thump at the end of each note.[12]

## Acoustic plucked strings

Gordon Reid, writing in Sound On Sound in August 2001, describes the physics of a plucked string. A string plucked at its center begins with a triangular shape, whose spectrum has only odd harmonics. A string plucked a third of the way along lacks every third harmonic, and moving the plucking point has the effect of a swept comb filter.[13] The fingertip or pick is not a sharp point, and its rounded shape acts as a low-pass filter on the higher harmonics. A string plucked parallel to the top plate of a guitar decays fairly slowly. The top plate vibrates at its own preferred frequencies, and Reid says that the body is a system of resonances that ordinary equalizers and filters cannot imitate.[13]

The concert harp adds sympathetic vibration. Jean-Loïc Le Carrou, François Gautier and Roland Badeau, writing in Acta Acustica united with Acustica in 2009, describe the harp as 47 strings, a soundboard, and a hollow body pierced by sound holes. A plucked string drives other strings through the body of the instrument, so that they ring in sympathy and give the note what the authors call a "halo of sound". As a result, each partial of the note holds several spectral components that lie too close together for Fourier analysis to tell apart, and the authors separated them with a high-resolution method called ESPRIT. A simplified waveguide model of 35 strings, joined to a beam that stands for the soundboard, matched the sympathetic modes that they measured very well.[14]

## Struck tines and bars

A kalimba, or African thumb piano, has thin metal blades, called keys, fixed over a soundbox. The player strikes the free end of each key with a thumb. David Chapman recorded and analyzed a small kalimba in a paper of 2006. Its notes had a clear pitch, began sharply and died away quickly. Each note had a strong fundamental and one main overtone at about 5.3 to 5.9 times its frequency. On the note D3, the fundamental was at 304 hertz and the overtone at 1,780 hertz.[15] The overtone is not a whole-number multiple of the fundamental. Chapman explains that, unlike the modes of a string or an organ pipe, the modes of a thin bar are anharmonic, which gives the tone a mild harshness.[15]

Lord Rayleigh's theory of a thin bar clamped at one end and free at the other, the nearest simple system to a kalimba key, gives an overtone at 6.2669 times the fundamental. Chapman measured lower ratios, which differed from note to note. Each key rests on a support partway along, and the ratio was lower on keys whose free part was short compared with the part between that support and the bar that holds the key down.[15] He built a synthetic kalimba note from just two sine waves at the measured frequencies, each with an exponential decay, and set the amplitude and decay of the overtone by listening. He assumed that the overtone dies faster than the fundamental, and the recorded waveforms supported this. Casual listeners judged the synthetic notes a fair copy of the real ones.[15]

Rodolfo Coelho de Souza built a similar kalimba in the Csound language for the composition "O Livro dos Sons". He used additive synthesis based on a spectral model, inspired by papers of Välimäki from 1996 and Serra from 1997, because a classical physical model would have needed new operators in Csound.[16] The thumb's impact is a short burst of white noise with an exponential decay, followed by the partials of the key. Souza notes that the key passes energy through its bridge to the top plate and the resonator, so the envelope of a note is not a simple exponential decay.[16] He also tuned the keys from a spectral analysis of a real kalimba.[16]

## Cost

The Karplus-Strong algorithm does a fixed amount of work for each sample and uses a fixed amount of memory, however long the note lasts.[1] Kevin Karplus, one of its two inventors, describes it as a way to make moderately realistic plucked-string sounds with almost no computation.[19] Välimäki and colleagues write that, for linear systems in one dimension, digital waveguides are usually better than other methods in efficiency and robustness, and that the low cost of their basic forms is why they became popular.[10] In 1994 Russ wrote that digital waveguides seemed to be a very efficient way to simulate a pipe or a string.[7]

Models in two or three dimensions cost more. A digital waveguide mesh can model a drum membrane in two dimensions or a room in three, but such a mesh cannot be merged into single delays as a string can, and its computation can grow costly for large structures.[10] Commuted synthesis avoids most of the cost of the body, because a table lookup takes the place of the body filter.[11] Välimäki and colleagues write that this change can lower the computing cost of the complete model by orders of magnitude.[10]

## Limits

Fredrik Eckerholm and Gianpaolo Evangelista wrote in 2008 that the plucked string is often regarded as the simplest acoustic system for a physical model, but that this is true only as a crude approximation. Such models ignore nonlinear effects and the contact of the finger or pick with the string.[17] They describe one practical system that avoids modeling the contact. It feeds signals from two databases of excitation and damping into a string filter of the Karplus-Strong kind through a pluck-shaping filter and a comb filter for the plucking point. Eckerholm and Evangelista instead take up an earlier model by Cuzzucoli and Lombardo, in which the finger or pick is a damped mass on a spring that touches a short part of the string. They correct an inconsistency in that model, and they implemented it with a guitar body in a VST plugin.[17]

Other work adds detail for expressive playing. Mikael Laurson, Cumhur Erkut and Välimäki presented a real-time guitar synthesizer in 2000, based on digital waveguides and commuted waveguide synthesis and written in the Lisp language. Their case study was the classical guitar, and they added methods for transients, pizzicato notes and better dynamics.[18]

## See also

- [[FM synthesis|Background/FM synthesis]]
- [[Real-time audio programming|Background/Real-time audio programming]]
- [[Physical models with nonlinear parts|Background/Physical models with nonlinear parts]]

## References

1. Donahue, Chris. ["12.1 Physical modeling"](https://www.cs.cmu.edu/~15322/book/ch12/01.html). *Principles of Computer Music*. Carnegie Mellon University. Retrieved December 25, 2026.
2. Smith, Julius O., III. ["The Karplus-Strong Algorithm"](https://ccrma.stanford.edu/~jos/pasp/Karplus_Strong_Algorithm.html). *Physical Audio Signal Processing*. CCRMA, Stanford University. Retrieved December 6, 2026.
3. Smith, Julius O., III. ["Karplus-Strong Algorithms"](https://ccrma.stanford.edu/~jos/pasp/Karplus_Strong_Algorithms.html). *Physical Audio Signal Processing*. CCRMA, Stanford University. Retrieved December 6, 2026.
4. Karplus, Kevin. ["The digitar algorithm"](https://users.soe.ucsc.edu/~karplus/digitar.html). *University of California, Santa Cruz*. Retrieved December 19, 2026.
5. Strong, Alexander R.; Karplus, Kevin J. (March 17, 1987). ["Wavetable-modification instrument and method for generating musical sound"](https://patents.google.com/patent/US4649783A). *US Patent 4,649,783*. Google Patents. Retrieved December 6, 2026.
6. Smith, Julius O., III. ["Digital Waveguide Models"](https://ccrma.stanford.edu/~jos/pasp/Digital_Waveguide_Models_I.html). *Physical Audio Signal Processing*. CCRMA, Stanford University. Retrieved December 6, 2026.
7. Russ, Martin (July 1994). ["Yamaha VL1"](https://www.soundonsound.com/reviews/yamaha-vl1). *Sound On Sound*. Retrieved December 6, 2026.
8. Smith, Julius O., III. ["The Extended Karplus-Strong Algorithm"](https://ccrma.stanford.edu/~jos/pasp/Extended_Karplus_Strong_Algorithm.html). *Physical Audio Signal Processing*. CCRMA, Stanford University. Retrieved December 6, 2026.
9. Smith, Julius O., III. ["Digital Waveguides"](https://ccrma.stanford.edu/~jos/pasp/Digital_Waveguides.html). *Physical Audio Signal Processing*. CCRMA, Stanford University. Retrieved December 6, 2026.
10. Välimäki, V.; Pakarinen, J.; Erkut, C.; et al. (2006). ["Discrete-time modelling of musical instruments"](https://doi.org/10.1088/0034-4885/69/1/R01). *Reports on Progress in Physics*. 69 (1): 1-78. doi:10.1088/0034-4885/69/1/R01.
11. Smith, Julius O., III. ["Commuted Synthesis"](https://ccrma.stanford.edu/~jos/pasp/Commuted_Synthesis.html). *Physical Audio Signal Processing*. CCRMA, Stanford University. Retrieved December 6, 2026.
12. Välimäki, V.; Penttinen, H.; Knif, J.; et al. (2004). ["Sound Synthesis of the Harpsichord Using a Computationally Efficient Physical Model"](https://link.springer.com/article/10.1155/S111086570440211X). *EURASIP Journal on Advances in Signal Processing*. 2004 (7): 860718. doi:10.1155/S111086570440211X.
13. Reid, Gordon (August 2001). ["Synthesizing Plucked Strings"](https://www.soundonsound.com/techniques/synthesizing-plucked-strings). *Sound On Sound*. Retrieved December 19, 2026.
14. Le Carrou, J.-L.; Gautier, F.; Badeau, R. (2009). ["Sympathetic string modes in the concert harp"](https://researchportal.ip-paris.fr/en/publications/sympathetic-string-modes-in-the-concert-harp/). *Acta Acustica united with Acustica*. 95 (4): 744-752.
15. Chapman, David M. F. (2006). ["Investigating the sound of an African thumb piano (kalimba)"](https://jcaa.caa-aca.ca/index.php/jcaa/article/view/1805). *Canadian Acoustics*. 34 (3): 26-27.
16. Souza, Rodolfo Coelho de (2011). ["Um modelo de kalimba em Csound usado em O Livro dos Sons"](https://doi.org/10.5216/mh.v11i1.21668). *Música Hodie*. 11 (1): 87-102. doi:10.5216/mh.v11i1.21668.
17. Eckerholm, Fredrik; Evangelista, Gianpaolo (2008). ["The PluckSynth touch string"](https://dafx.de/paper-archive/details/XJTIoSIXj3qqer3WzLlEHQ). *Proceedings of the 11th International Conference on Digital Audio Effects (DAFx-08)*. Espoo, Finland.
18. Laurson, Mikael; Erkut, Cumhur; Välimäki, Vesa (2000). ["Methods for modeling realistic playing in plucked-string synthesis: analysis, control and synthesis"](https://vbn.aau.dk/en/publications/methods-for-modeling-realistic-playing-in-plucked-string-synthesi). *Proceedings of the COST G-6 Conference on Digital Audio Effects (DAFx-00)*. Verona, Italy.
19. Karplus, Kevin. ["The digitar algorithm"](https://users.soe.ucsc.edu/~karplus/digitar.html). *University of California, Santa Cruz*. Retrieved December 25, 2026.
