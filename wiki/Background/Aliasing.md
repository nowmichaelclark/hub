# Aliasing

---

In digital signal processing, **aliasing** is the error that occurs when a signal holds energy above half the sampling rate: in the sampled signal, that energy appears at a lower frequency, which was not in the original. In sound synthesis, aliasing is one of the main problems of oscillators that copy the sawtooth, square and triangle waves of analog synthesizers. These waves have sudden jumps or sharp corners, so in theory their harmonics go on without end. A simple digital oscillator that samples the ideal wave directly folds every harmonic above the limit back below it, where it is no longer in tune with the note. The result is heard as hiss, hum, beating or roughness, and it is worst for high notes.

Many methods reduce the problem, at different costs. Wavetable and additive synthesis add only harmonics below the limit, but they need tables or many oscillators. Oversampling runs the oscillator at a higher rate and then filters, but the harmonics of these waves fall off slowly, so the rate must be very high. A family of correction methods instead smooths each jump: the bandlimited impulse train (BLIT) of Tim Stilson and Julius Smith in 1996, the bandlimited step (BLEP) and its minimum-phase form of Eli Brandt in 2001, and the polynomial PolyBLEP, which Vesa Välimäki and his colleagues developed from 2007 to 2012. PolyBLEP needs no table and only a few operations for each jump, and a model of hearing shows that its aliasing is masked over most of the musical range.

| **Aliasing in oscillators** | |
|---|---|
| Field | Digital signal processing; sound synthesis |
| Cause | Energy above half the sampling rate |
| Limit | Nyquist limit, half the sampling rate |
| Affected waveforms | Sawtooth; square and rectangular pulse; triangle |
| Main remedies | Wavetables; oversampling; BLIT; BLEP; PolyBLEP; DPW |
| Key papers | Stilson and Smith (1996); Brandt (2001); Välimäki, Pekonen and Nam (2012) |

**Contents**

- 1 Definition
- 2 Aliasing in oscillators
  - 2.1 Why simple waveforms alias
  - 2.2 How aliasing sounds
- 3 History
- 4 Methods
  - 4.1 Additive and wavetable synthesis
  - 4.2 Oversampling
  - 4.3 Bandlimited impulse trains
  - 4.4 Bandlimited steps
  - 4.5 Polynomial bandlimited steps
  - 4.6 Other methods
- 5 Audibility and cost
- 6 See also
- 7 References

## Definition

A digital system stores a sound as a series of samples taken at a fixed rate. The sampling theorem says that a signal that is properly bandlimited can, in principle, be sampled and then rebuilt from its samples without error. Julius O. Smith III of Stanford University's Center for Computer Research in Music and Acoustics (CCRMA) notes that an early derivation is often credited to a 1928 paper by Harold Nyquist, and that Claude Shannon revived interest in the theorem after World War II. Smith calls half the sampling rate the Nyquist limit.[1]

When a signal has energy above the Nyquist limit, that energy aliases to a lower frequency. For a real signal, a component at a distance `e` above the limit appears at the same distance `e` below it, as a mirror image about half the sampling rate. In the formula `fa = Fs/2 - e`, `Fs` is the sampling rate, `Fs/2 + e` is the original frequency and `fa` is the aliased frequency. At a sampling rate of 44,100 Hz, for example, the limit is 22,050 Hz, and a component at 25,000 Hz is heard at 19,100 Hz. Smith adds that this mirror picture is incomplete. For complex signals, aliasing adds copies of the whole spectrum, shifted by multiples of the sampling rate, into the base band.[2]

## Aliasing in oscillators

### Why simple waveforms alias

The oscillators of analog synthesizers usually give sawtooth, square and triangle waves. Their rich spectra come from discontinuities, sudden jumps in the waveform or sudden changes in its slope, and so in theory they have infinite bandwidth.[3] Miller Puckette of the University of California San Diego describes these classical waveforms as made of line segments, and says that they ruled analog synthesizers from about 1965 to 1985. The sawtooth has one jump in each cycle and the rectangle wave two, while the triangle has no jump but changes its slope twice in each cycle. He adds that they are much more prone to foldover, another name for aliasing, than smooth waveforms.[4] The harmonics of the sawtooth and square waves fall off at about 6 decibels (dB) per octave, and those of the triangle wave at about 12 dB per octave. A digital oscillator that simply computes the ideal wave at each sample instant, which the literature calls trivial sampling, therefore folds all the harmonics above the Nyquist limit back below it.[3] Jussi Pekonen and his colleagues call the aliasing of such trivially sampled oscillators harsh, and trace it to the jumps in the waveform or in its slope.[5]

Stilson and Smith explained the error in the time domain. A simple digital pulse train must place each pulse on a whole sample, but the period of a musical pitch is rarely a whole number of samples. Rounding each pulse to the nearest sample acts as a jitter of the pitch period, and it adds noise. Seen in the frequency domain, each pulse of one sample width has a spectrum that falls off only as one over the frequency, so sampling the pulse train aliases an infinite number of harmonics across the whole band. They note that the aliasing is milder for low notes. There, the rounding is a small part of the period, and the aliased components that the ear would notice most, at or under the fundamental, are weakened the most.[6]

### How aliasing sounds

Välimäki, Jussi Pekonen and Juhan Nam say that listeners hear the aliasing as an unpleasant hiss, a hum or beats.[7] Brandt, writing about the hard sync effect, hears it as roughness, tones below the fundamental, and inharmonicity, because the aliased components do not fall on the harmonics of the note. He says that simple sawtooth oscillators suffer in the same way.[8] Nam and his colleagues add that the noise is most unpleasant at high fundamental frequencies.[3]

## History

Digital copies of oscillators and filters go back to the Music N programs of the 1950s and 1960s. The first complete digital copy of an analog synthesizer came in the 1990s, starting with the Nord Lead of 1995, and the term virtual analog synthesis came into use.[3] Wavetable synthesis was one of the earliest techniques of computer music, and Stilson and Smith trace it to Max Mathews in 1969.[6] In the 1970s, the first bandlimited methods used closed-form formulas for a sum of harmonics, such as discrete summation formulae.[7] James A. Moorer of Stanford University published such formulas in 1976 as cheap synthesis methods. Unlike frequency modulation, they can limit a signal to an exact number of partials.[9]

Stilson and Smith presented the BLIT method at the International Computer Music Conference (ICMC) in Hong Kong in 1996. Brandt presented the BLEP method at the ICMC in Havana in 2001.[7] Välimäki described the differentiated parabolic waveform (DPW) method in 2005.[3] Välimäki and Huovilainen proposed a polynomial approximation of the BLEP in 2007, and Välimäki, Pekonen and Nam extended it in 2012 to a general family that they named PolyBLEP.[7]

## Methods

### Additive and wavetable synthesis

The direct way to avoid aliasing is to make only the harmonics that lie below the Nyquist limit. In additive synthesis, each harmonic comes from a separate sine oscillator. Wavetable synthesis stores one period of the wave in a table, for example of 512 samples, and reads it over and over. The step through the table, the phase increment, sets the pitch, and it equals the table length times the fundamental frequency divided by the sampling rate. When the step falls between two entries, the oscillator rounds it or interpolates, most often with linear interpolation.[6]

A wavetable is bandlimited only while its highest harmonic stays below the Nyquist limit. With a step of more than one sample, reading the table is a form of decimation, so the highest harmonic in the table sets an upper limit on the step. Stilson and Smith make a similar point about exact sinc interpolation of a wavetable: the table contents must change with the frequency, so a synthesizer must either compute them again during playback or store them for every pitch.[6] Nam and his colleagues give wavetables in general the same limit: they can be perfectly bandlimited, but not easily over a wide range of fundamental frequencies.[3]

### Oversampling

An oscillator can run at a higher sampling rate, pass its output through a digital low-pass filter, and then reduce the rate again.[3] In an example in his textbook, Puckette runs a sawtooth at 16 times the base sampling rate and filters it with a three-pole Butterworth filter before he reduces the rate. He notes that transition splicing, a correction applied at each jump, is usually less costly than this up-sampling.[10] The method is simple, but Nam and his colleagues call it inefficient for these waveforms, because their spectra fall off at only about 6 or 12 dB per octave.[3] Välimäki, Pekonen and Nam agree that the rate must be raised many times over before the aliasing is well suppressed.[7]

### Bandlimited impulse trains

The BLIT method uses the fact that the derivative of a sawtooth or square wave is a train of impulses, one at each jump. Stilson and Smith replace each impulse with a bandlimited pulse, a windowed sinc function, which is the impulse response of a low-pass filter. They then integrate the result to get the bandlimited waveform. A square or rectangular pulse wave comes from the difference of two such trains that are out of phase, and the triangle wave comes from one more integration.[6] Each integration tilts the spectrum down by about 6 dB per octave.[5] It adds no new harmonics, so the result stays bandlimited.[3]

In the original form, an oversampled pulse is stored in a table, and the synthesizer reads samples from the table for each pulse and adds the pulses where they overlap. The integration causes problems in finite precision. Nam and his colleagues use a leaky integrator, a one-pole filter whose leak keeps numerical errors from growing without limit. A small leak, however, boosts aliasing below the fundamental, by 6 dB for a component one octave below it, and the output drifts by a temporary offset when the pitch changes. Their own method of 2010 replaces the table with low-order fractional delay filters, which place each pulse between samples with simple arithmetic. They found that with a third-order B-spline filter, listeners would hear no aliasing at the pitches that music normally uses.[3]

### Bandlimited steps

Brandt avoided the integration stage. He integrated the windowed sinc in advance to get a bandlimited step function, or BLEP, and placed one of these steps at each jump of the wave instead of an impulse.[8] In practice, a BLEP oscillator first makes the trivial waveform, then adds a correction, the BLEP residual, to the samples around each jump. The residual is the bandlimited step minus the ideal, instant step. Välimäki, Pekonen and Nam showed that the ideal bandlimited step has a closed form. It is one half plus the sine integral of the scaled time, divided by pi, so it can be written as `h(t) = 1/2 + Si(pi a Fs t)/pi`. Here `Si` is the sine integral, `t` is time, `Fs` is the sampling rate, and `a` is a factor between zero and one that scales the cutoff frequency.[7]

To apply the correction, the oscillator must know where each jump falls between two samples, its fractional delay, and the height and direction of the jump. A simple oscillator built on a phase counter, which counts up from zero to one and wraps around, gives the fractional delay directly from the counter value after the wrap. The triangle wave has no jumps, only corners, so its correction uses the integral of the bandlimited step instead.[7]

The windowed sinc is symmetric, with most of its energy at its center, so the oscillator must look ahead to place it. Brandt removed this delay with a minimum-phase filter that has the same amplitude response, computed in the cepstral domain. The integral of this filter is a minimum-phase bandlimited step, or MinBLEP. A MinBLEP is enough for waves whose slope and higher derivatives are continuous across the jump, such as the square, the sawtooth and their hard-synced forms. A hard-synced triangle also needs bandlimited ramps.[8]

### Polynomial bandlimited steps

The polynomial bandlimited step, or PolyBLEP, replaces the stored BLEP with a short polynomial that approximates it. Välimäki and Huovilainen first integrated the triangular basis function of linear interpolation, which gives a second-order polynomial step. Välimäki, Pekonen and Nam generalized the idea to the integrals of Lagrange and B-spline interpolation polynomials of any order. The second-order PolyBLEP computes only two correction samples for each jump, and the fourth-order forms correct four samples. Because the polynomial is computed at the exact fractional delay, the method needs no table and no oversampling. The polynomials are also sparse, with some coefficients that are zero and others that share terms, so they are cheap to evaluate. Of the forms that they tested, the authors found that the B-spline versions suppress aliasing better than the Lagrange versions of the same order.[7]

### Other methods

The DPW method of Välimäki generates a parabolic wave, the square of a sawtooth, from an integrated phase counter. Differencing this wave gives a sawtooth with less aliasing than the trivial one, and other waveforms follow from changes to the basic algorithm.[3][7] In 2010, Välimäki, Nam, Smith and J. S. Abel extended DPW to higher-order polynomials, and they found the fourth-order form perceptually free of aliasing over the whole range of a grand piano.[11] Distortion methods, such as waveshaping and phase distortion of a sine wave, can give nearly bandlimited waves, but Välimäki, Pekonen and Nam point out that they are in general not bandlimited. Filters such as high-pass and comb filters applied after the oscillator can also reduce aliasing.[7]

## Audibility and cost

Quasi-bandlimited methods, such as BLIT and BLEP, do not remove all the aliasing. They lower it only until it is less of a disturbance. Hearing makes some aliasing inaudible, and this leaves room for cheaper algorithms.[3] A weak aliased component can be hidden by [[masking|Background/Loudness perception]] from a strong harmonic near it, and a very weak one can fall below the threshold of hearing. This is common above 15 kHz, where the threshold rises steeply.[7] Pekonen and his colleagues also note that most aliasing lies at high frequencies, where hearing is less sensitive. In one of their examples masking made it inaudible, but they warn that this does not hold for every fundamental frequency.[5] Välimäki, Pekonen and Nam chose a computational model of hearing over a [[listening test|Background/Listening tests]], because the results of such tests depend on the listening conditions. They counted a sawtooth wave as aliasing-free if no aliased component rose above the larger of the hearing threshold and the masking threshold of its harmonics, for playback at 96 dB sound pressure level.[7]

*Highest fundamental frequency of a perceptually aliasing-free sawtooth wave at 44.1 kHz. Table BLEP uses a table oversampled 64 times; K is the number of samples corrected. Source: Välimäki, Pekonen and Nam (2012).[7]*

| Correction method | Highest fundamental |
|---|---|
| Table BLEP, K = 4 | 358 Hz |
| Table BLEP, K = 32 | 2,036 Hz |
| Second-order PolyBLEP | 2,135 Hz |
| Third-order Lagrange PolyBLEP | 3,236 Hz |
| Third-order B-spline PolyBLEP | 4,591 Hz |
| Table BLEP, K = 64 | 4,595 Hz |
| Fourth-order Lagrange PolyBLEP | 5,134 Hz |
| Fourth-order B-spline PolyBLEP | 7,845 Hz |

The top key of a piano is at about 4.2 kHz, so the authors consider the second-order PolyBLEP aliasing-free for most musical uses, and the third-order B-spline and both fourth-order forms over the whole piano range. By comparison, a BLIT built on a third-order B-spline pulse stays aliasing-free up to 4,593 Hz.[7] In a later study of the Moog sawtooth, Pekonen and his colleagues also describe the fourth-order B-spline form as free of aliasing up to almost 8 kHz.[5] A second measure, the noise-to-mask ratio, gave similar results. At 2 kHz, the second-order PolyBLEP was more than 30 dB better than the second-order DPW and about 70 dB better than trivial sampling. The authors also tried the standard PEAQ measure of audio quality, but dropped it because its results did not agree with the audibility of the aliasing.[7]

Välimäki, Pekonen and Nam count the extra work for each period of the wave beyond the trivial oscillator. The second-order PolyBLEP needs 4 multiplications and 4 additions, the fourth-order Lagrange form 14 multiplications and 15 additions, and the fourth-order B-spline form 13 multiplications and 15 additions. A multiplication also finds the fractional delay, or a division if the pitch has changed. A table BLEP that corrects `K` samples with linear interpolation needs `2K` table reads, `2K + 1` multiplications and `2K` additions, and `K` more additions to apply the correction. For the same quality as the second-order PolyBLEP, a table BLEP of 32 samples needs almost 450 operations in total against 8. Tables also cost memory: for accurate placement, a BLEP or BLIT table must be oversampled, for example 32 times, and the authors note that large tables do not suit platforms with little memory. When the correction is `K` samples long, two corrections overlap at fundamentals above `Fs/K` unless the code handles the overlap at extra cost, so short polynomial corrections also allow higher notes.[7]

Brandt gives a similar rule for the MinBLEP in hard sync. If each step is 32 samples long and the synced oscillator runs at one thirty-second of the sampling rate, about 1.4 kHz at 44.1 kHz, the cost is one table lookup for each sample plus some bookkeeping, including a branch. The cost rises in step with that frequency, and Brandt notes that very high frequencies are a problem for [[real-time|Background/Real-time audio programming]] use.[8]

## See also

- [[FM synthesis|Background/FM synthesis]]
- [[Voice budget|Background/Voice budget]]
- [[Dynamics processing|Background/Dynamics processing]]

## References

1. Smith, Julius O., III (2007). ["Sampling Theory"](https://ccrma.stanford.edu/~jos/mdft/Sampling_Theory.html). *Mathematics of the Discrete Fourier Transform (DFT), with Audio Applications*, second edition. W3K Publishing. ISBN 978-0-9745607-4-8. Retrieved December 19, 2026.
2. Smith, Julius O., III (2007). ["Aliasing of Sampled Signals"](https://ccrma.stanford.edu/~jos/mdft/Aliasing_Sampled_Signals.html). *Mathematics of the Discrete Fourier Transform (DFT), with Audio Applications*, second edition. W3K Publishing. ISBN 978-0-9745607-4-8. Retrieved December 19, 2026.
3. Nam, J.; Välimäki, V.; Abel, J. S.; Smith, J. O. (2010). ["Efficient Antialiasing Oscillator Algorithms Using Low-Order Fractional Delay Filters"](https://mac.kaist.ac.kr/pubs/jnam-taslp2010.pdf). *IEEE Transactions on Audio, Speech, and Language Processing*. 18 (4): 773-785. doi:10.1109/TASL.2009.2035039.
4. Puckette, Miller (2006). ["Classical waveforms"](https://msp.ucsd.edu/techniques/latest/book-html/node184.html). *msp.ucsd.edu, University of California San Diego*. Retrieved December 19, 2026.
5. Pekonen, J.; Lazzarini, V.; Timoney, J.; et al. (2011). ["Discrete-Time Modelling of the Moog Sawtooth Oscillator Waveform"](https://doi.org/10.1155/2011/785103). *EURASIP Journal on Advances in Signal Processing*. 2011: 785103. doi:10.1155/2011/785103.
6. Stilson, T.; Smith, J. (1996). ["Alias-Free Digital Synthesis of Classic Analog Waveforms"](https://ccrma.stanford.edu/~stilti/papers/blit.pdf). *Proceedings of the International Computer Music Conference*. Hong Kong. Retrieved December 19, 2026.
7. Välimäki, V.; Pekonen, J.; Nam, J. (2012). ["Perceptually informed synthesis of bandlimited classical waveforms using integrated polynomial interpolation"](https://mac.kaist.ac.kr/pubs/ValimakiPeknenNam-jasa2012.pdf). *Journal of the Acoustical Society of America*. 131 (1): 974-986. doi:10.1121/1.3651227.
8. Brandt, Eli (2001). ["Hard Sync Without Aliasing"](https://www.cs.cmu.edu/~eli/papers/icmc01-hardsync.pdf). *Proceedings of the International Computer Music Conference*. Havana: 365-368. Retrieved December 19, 2026.
9. Moorer, James A. (1976). ["The Synthesis of Complex Audio Spectra by Means of Discrete Summation Formulas"](https://secure.aes.org/forum/pubs/journal/?elib=2590). *Journal of the Audio Engineering Society*. 24 (9): 717-727.
10. Puckette, Miller (2006). ["Strategies for band-limiting sawtooth waves"](https://msp.ucsd.edu/techniques/latest/book-html/node199.html). *msp.ucsd.edu, University of California San Diego*. Retrieved December 19, 2026.
11. Välimäki, V.; Nam, J.; Smith, J. O.; et al. (2010). ["Alias-suppressed oscillators based on differentiated polynomial waveforms"](https://doi.org/10.1109/TASL.2009.2026507). *IEEE Transactions on Audio, Speech, and Language Processing*. 18 (4): 786. doi:10.1109/TASL.2009.2026507.
