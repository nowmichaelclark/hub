# Audio feature extraction

---

In music information retrieval (MIR), **audio feature extraction** is the computation of numbers from a recording that describe some property of its sound, such as its tone color, level, rhythm or harmony. Most features are measured frame by frame: the program cuts the signal into short, overlapping windows, often from a spectrogram, and computes one value or one small vector for each window. The result is a curve or a matrix over time, which can be summed up for a whole track or fed to a classifier.

Five features are common starting points. The spectral centroid is the weighted mean frequency of the spectrum, and listening tests link it to the perceived brightness of a tone. RMS energy is the root-mean-square level of each frame, a simple measure of signal strength that is not the same as loudness. Onset detection finds where notes begin, and the number of onsets per second, the onset density, helps predict how fast the music sounds. Tempo estimation looks for a steady pulse among the onsets and reports it in beats per minute, but it can confuse a tempo with its double or half. Chroma folds the spectrum into the twelve pitch classes of the Western scale and so follows the harmony while it ignores octave and much of the timbre. Libraries such as librosa for Python and Essentia for C++ and Python provide functions for these features, and MIRtoolbox and MathWorks' Audio Toolbox offer many of them in MATLAB.

| **Audio feature extraction** | |
|---|---|
| Field | Music information retrieval |
| Usual input | Short overlapping frames of audio or a spectrogram |
| Typical frame (librosa) | 2048 samples, hop of 512 samples, at 22,050 Hz |
| Timbre feature | Spectral centroid |
| Level feature | RMS energy |
| Rhythm features | Onset density; tempo in beats per minute |
| Harmony feature | Chroma (12 pitch classes) |
| Common tools | librosa; Essentia; MIRtoolbox; MATLAB Audio Toolbox |

**Contents**

- 1 Definition
- 2 Spectral centroid
- 3 RMS energy
- 4 Onsets and onset density
- 5 Tempo estimation
- 6 Chroma
- 7 Other features
- 8 Tools
- 9 Limits
- 10 See also
- 11 References

## Definition

A feature is a value computed from audio that stands for some aspect of the music. The librosa paper of 2015 shows the usual conventions. Audio is a one-dimensional array of samples, which the library mixes down to mono and resamples to 22,050 Hz by default. It cuts the signal into frames of 2048 samples, with a hop of 512 samples between frame starts, so each frame lasts about 93 milliseconds and frames begin about 23 milliseconds apart. Each frame is shaped by a Hann window, and feature arrays keep time as their last axis. Analyses of pitch use a scale of 12 equal-tempered steps tuned to A at 440 Hz.[1]

Many features come from the short-time Fourier transform (STFT), which turns each frame into a spectrum of magnitudes at a set of frequency bins. Others, such as RMS energy, can be computed straight from the samples.[7] A frame-level feature gives a time series, and statistics such as the mean, the variance, the skewness and the kurtosis turn that series into a few numbers for a whole track. The Essentia library groups such statistics into a category of their own, beside its spectral, time-domain, tonal, rhythm and high-level descriptors.[2]

## Spectral centroid

The spectral centroid treats the magnitudes of one spectrum as weights spread across frequency and takes their mean, much like a center of mass. The librosa documentation writes it as `centroid[t] = sum_k S[k, t] * freq[k] / sum_j S[j, t]`. Here `S[k, t]` is the magnitude in frequency bin `k` of frame `t`, and `freq[k]` is the center frequency of that bin in hertz.[3]

MathWorks' Audio Toolbox, which added its `spectralCentroid` function in release R2019a, uses the same formula but works on power spectra unless the user asks for magnitude. It can also limit the sum to a band between two chosen bins. The page cites a 2004 technical report by G. Peeters at IRCAM, written for the CUIDADO project, as its reference.[4]

Many researchers link the centroid to brightness, one of the words that describe [[timbre|Background/Music, emotion and words]]. Emery Schubert and Joe Wolfe of the University of New South Wales tested this in 2006. They asked whether listeners judge brightness by the centroid alone or by the centroid divided by the fundamental frequency, which would mean that they allow for pitch. Sixteen listeners rated pairs of trumpet-like and piccolo-like sounds at four pitches and two levels.[5] The ratings followed the plain centroid far better, with a correlation of 0.513 in the abstract against 0.030 for the pitch-adjusted version. The authors concluded that a simple model based on the centroid of the power spectrum is a fair estimate of perceived brightness.[5]

## RMS energy

RMS energy measures the level of a frame. The MIRtoolbox manual describes it as the square root of the mean of the squared amplitudes of the signal.[6] In plain text, `RMS = sqrt((x_1^2 + x_2^2 + ... + x_N^2) / N)`, where `x_1` to `x_N` are the samples of one frame and `N` is the number of samples.

The librosa function `rms` can work from the raw samples or from a spectrogram. The librosa documentation says the samples give the faster result, because no STFT is needed, while a spectrogram gives a more accurate picture of energy over time, because its frames are windowed. The defaults are again a frame of 2048 samples and a hop of 512.[7]

RMS is a physical measure of the signal, while [[loudness|Background/Loudness perception]] is a percept of the listener. Some tools add a step towards perception. Essentia's `Loudness` algorithm, for example, raises the energy of the signal to the power 0.67, after Stevens's power law, and calls the result loudness.[8]

## Onsets and onset density

An onset is the single moment that marks the start of a note's transient, the short, noisy burst of energy at the start of many sounds. The attack is the phase in which the note builds up, and the onset is the first instant at which a detector can find the transient with confidence.[9] Müller's FMP notebooks describe onset detection in three steps. A program first turns the signal into a feature sequence, then takes a kind of derivative of it to get a novelty function whose peaks mark sudden change, and finally picks those peaks as onset candidates.[9]

Novelty can be based on energy, on the spectrum, on phase, or on a mix of phase and magnitude called the complex domain.[9] The spectral method, often called spectral flux, compresses the STFT magnitudes with a logarithm, `Y = log(1 + gamma * |X|)`, where `X` is the STFT and `gamma` is a constant of one or more that lifts weak components. It then takes the difference between each frame and the next, keeps only the increases, and adds them over all frequency bins.[10] Because it looks at each band on its own, a broadband transient such as a hi-hat can still show in some bands when a louder sound hides it in the overall level.[10] The librosa function `onset_strength` is a thresholded spectral flux of this kind, and its `onset_detect` picks peaks with a rule from Böck and colleagues (2012).[1]

Onset density is the number of onsets per second. Essentia's `OnsetRate` algorithm returns this number together with the onset times, using two detection functions, high frequency content and the complex domain. It works only on audio sampled at 44,100 Hz.[11] The measure matters because listeners do not judge speed by tempo alone. Anders Elowsson and colleagues modeled listener ratings of the speed of music in 2013 and found that tempo and the onset densities of several layers of a piece, among them its harmonic part and its bass, were the most important predictors. On their training set of 89 popular songs, each rated by 20 listeners, an eight-feature model explained about 91% of the variance in the ratings (R² = 0.909).[12] Justin London and colleagues likewise summarize earlier work in which rhythms with the same beat rate but different event densities were judged to have different tempos.[13]

## Tempo estimation

The beat is the pulse that a listener taps along to, and tempo is its rate, the inverse of the time from one beat to the next, given in beats per minute (BPM).[14] Music has several pulse levels at once. The tatum is the fastest level of musically meaningful accents, the tactus is the main beat, often the quarter note, and the measure, the unit of [[meter|Background/Meter, swing and groove]], is a slower level.[14] Most tempo estimators rest on two assumptions: that beats fall on note onsets, and that beats are spaced about evenly for a stretch of time. Both can fail in music with weak onsets, rubato or syncopation.[14]

A tempogram shows how strongly each tempo is present at each moment. It is usually computed from a novelty curve by looking for periodicity in local windows, with a Fourier transform or with autocorrelation.[14] Because pulse levels are related by whole-number ratios, a tempogram may show its strongest peak at twice or half the tempo that listeners hear. A pair of tempi that differ by a factor of two is called a tempo octave. Fourier tempograms favor the harmonics of the tempo, and autocorrelation tempograms favor its subharmonics.[14]

Tools handle this ambiguity in different ways. The librosa function `tempo` takes the autocorrelation of the onset strength over an eight-second window and weights the result by a prior over tempo, by default a near log-normal curve built around a first guess of 120 BPM, with an upper bound of 320 BPM. With its `aggregate` option set to none, it gives a separate estimate for each frame, so a changing tempo can be followed.[15] Its beat tracker first estimates a global tempo and then follows the method of Daniel Ellis (2007), which uses dynamic programming to place beats on peaks of the onset strength at about that spacing.[1] Essentia recommends its `RhythmExtractor2013` for beats and tempo. That algorithm offers a "multifeature" method, which gives a confidence value, and a "degara" method, which does not, and by default it searches between 40 and 208 BPM.[16] Essentia's tutorial calls the first method slower but more accurate and the second faster. It notes that the algorithm relies on statistics of the complete track and so does not suit real-time use. The same tutorial describes TempoCNN, a TensorFlow model that estimates tempo on 12-second slices and is meant for music with a constant tempo.[17]

## Chroma

Pitch perception repeats at the octave: two pitches an octave apart sound alike in "color" and play a similar harmonic role. A pitch class is the set of all pitches with the same chroma, so C in every octave belongs to the class C.[18] A chromagram maps each frame to 12 values, one for each pitch class from C to B, by adding up the energy of all pitches that share a chroma. In the FMP version, each STFT bin goes to the nearest pitch of the equal-tempered scale, and the pitches are then pooled by class.[18] Because the harmonics of a single note fall on other pitch classes, one note can show energy in several bands.[18]

Meinard Müller and Sebastian Ewert describe chroma as closely tied to harmony and as robust to changes of timbre and instrument. They note that almost every chord recognition method uses some form of chroma, and that chroma is also used for audio matching, cover song identification, music synchronization and the analysis of musical structure.[19] Their Chroma Toolbox adds smoothed variants, such as Chroma Energy Normalized Statistics (CENS), and CRP features, which drop timbre information further. The authors stress that no one variant works best for every task.[19] The librosa library computes chroma from an STFT or from a constant-Q transform, and it also offers Tonnetz features, which place the harmony in a six-dimensional space of intervals.[1] Essentia's equivalent is the harmonic pitch class profile (HPCP), computed from spectral peaks. Its size must be a multiple of 12, so that each semitone can be split into finer steps, and its reference frequency is 440 Hz by default.[20]

## Other features

Libraries offer many more features than these five. The librosa paper lists mel spectrograms and mel-frequency cepstral coefficients (MFCCs), as well as spectral bandwidth, rolloff and contrast.[1] The librosa documentation also has spectral flatness, zero-crossing rate and tempogram features.[21] Essentia adds band energies on several perceptual scales, inharmonicity, dissonance, predominant melody, key, chords, beat loudness and high-level descriptors such as danceability and mood.[2] The MIRtoolbox paper of 2007 lists brightness, roughness, key strength, mode and pulse clarity among its features.[22]

## Tools

The librosa package was presented at the SciPy conference in 2015 by Brian McFee and six co-authors. Its aim was to give MIR researchers a stable core library in Python. It keeps a flat layout of modules and passes plain NumPy arrays rather than objects. Beside its feature module it has modules for onsets and beats, structure analysis, decomposition into harmonic and percussive parts, and effects such as time-stretching.[1]

Essentia comes from the Music Technology Group of Universitat Pompeu Fabra in Barcelona. The 2013 paper on its version 2.0 says that it had been in use at the group since 2006 and had more than 20 contributors. It is written in C++ for speed, with Python bindings, and is licensed under the Affero GPL, with commercial licenses also on offer.[2] It runs in a standard mode, in which the user calls each algorithm in turn, and a streaming mode, in which algorithms are linked into a network that a scheduler runs. The paper names the Freesound site, Yamaha's BODiBEAT and Steinberg's LoopMash among services and products that used it.[2] As of December 2026, the project's home page lists Python and JavaScript bindings, platforms that include iOS, Android and the web, and TensorFlow models for tasks such as music annotation.[23]

MIRtoolbox, by Olivier Lartillot and Petri Toiviainen of the University of Jyväskylä, is a set of MATLAB functions built on a modular framework, in which each feature is a chain of stages that the user can choose and set.[22] The Essentia paper also names MARSYAS, jAudio and Aubio among earlier open tools, and it offers a plugin for the Sonic Visualiser program so that its results can be viewed beside the audio.[2]

## Limits

Feature values depend on their settings. The authors of librosa write that the default parameters they chose by tuning on test data are only estimates and depend on the data sets used.[1] Onsets are hard to find, or even to define, in music without clear attacks, such as slow swells on a violin, and in dense mixtures where one event masks another.[9] Tempo estimates can land on the wrong pulse level, as the section on tempo describes.[14] Physical measures also differ from percepts: the centroid is only a model of brightness, and RMS is only a model of level. Studies such as that of Elowsson and colleagues therefore test features against ratings that listeners give in [[listening tests|Background/Listening tests]].[12]

## See also

- [[Dynamics processing|Background/Dynamics processing]]
- [[Polyrhythm and phase music|Background/Polyrhythm and phase music]]
- [[Adaptive music|Background/Adaptive music]]
- [[Algorithmic composition|Background/Algorithmic composition]]

## References

1. McFee, Brian; Raffel, Colin; Liang, Dawen; et al. (2015). ["librosa: Audio and Music Signal Analysis in Python"](https://proceedings.scipy.org/articles/Majora-7b98e3ed-003.pdf). *Proceedings of the 14th Python in Science Conference (SciPy 2015)*. 18-24.
2. Bogdanov, Dmitry; Wack, Nicolas; Gómez, Emilia; et al. (2013). ["Essentia: An Audio Analysis Library for Music Information Retrieval"](https://archives.ismir.net/ismir2013/paper/000177.pdf). *International Society for Music Information Retrieval*. Retrieved December 19, 2026.
3. ["librosa.feature.spectral_centroid"](https://librosa.org/doc/main/generated/librosa.feature.spectral_centroid.html). *librosa documentation*. Retrieved December 19, 2026.
4. ["spectralCentroid"](https://au.mathworks.com/help/audio/ref/spectralcentroid.html). *Audio Toolbox Documentation*. MathWorks. Retrieved December 19, 2026.
5. Schubert, Emery; Wolfe, Joe (2006). ["Does Timbral Brightness Scale with Frequency and Spectral Centroid?"](https://www.phys.unsw.edu.au/jw/reprints/SchubertWolfe06.pdf). *Acta Acustica united with Acustica*. 92: 820-825.
6. Lartillot, Olivier (August 23, 2013). ["MIRtoolbox 1.5 User's Manual"](https://www.jyu.fi/hum/laitokset/musiikki/en/research/coe/materials/mirtoolbox/MIRtoolbox1.5Guide). *University of Jyväskylä*. Retrieved December 19, 2026.
7. ["librosa.feature.rms"](https://librosa.org/doc/main/generated/librosa.feature.rms.html). *librosa documentation*. Retrieved December 19, 2026.
8. ["Loudness"](https://essentia.upf.edu/reference/std_Loudness.html). *Essentia documentation*. Music Technology Group, Universitat Pompeu Fabra. Retrieved December 19, 2026.
9. Müller, Meinard. ["Onset Detection"](https://audiolabs-erlangen.de/resources/MIR/FMP/C6/C6S1_OnsetDetection.html). *FMP Notebooks*. International Audio Laboratories Erlangen. Retrieved December 19, 2026.
10. Müller, Meinard. ["Spectral-Based Novelty"](https://audiolabs-erlangen.de/resources/MIR/FMP/C6/C6S1_NoveltySpectral.html). *FMP Notebooks*. International Audio Laboratories Erlangen. Retrieved December 19, 2026.
11. ["OnsetRate"](https://essentia.upf.edu/reference/std_OnsetRate.html). *Essentia documentation*. Music Technology Group, Universitat Pompeu Fabra. Retrieved December 19, 2026.
12. Elowsson, Anders; Friberg, Anders; Madison, Guy; et al. (2013). ["Modelling the Speed of Music Using Features from Harmonic/Percussive Separated Audio"](https://archives.ismir.net/ismir2013/paper/000165.pdf). *International Society for Music Information Retrieval*. Retrieved December 19, 2026.
13. London, Justin; Burger, Birgitta; Thompson, Marc; et al. (2016). ["Speed on the dance floor: Auditory and visual cues for musical tempo"](https://jyx.jyu.fi/bitstream/handle/123456789/48527/london%20et%20al%20acta%20rev3.pdf?sequence=1). *Acta Psychologica*. 164: 70-80. doi:10.1016/j.actpsy.2015.12.005.
14. Müller, Meinard. ["Tempo and Beat"](https://audiolabs-erlangen.de/resources/MIR/FMP/C6/C6S2_TempoBeat.html). *FMP Notebooks*. International Audio Laboratories Erlangen. Retrieved December 19, 2026.
15. ["librosa.feature.tempo"](https://librosa.org/doc/main/generated/librosa.feature.tempo.html). *librosa documentation*. Retrieved December 19, 2026.
16. ["RhythmExtractor2013"](https://essentia.upf.edu/reference/std_RhythmExtractor2013.html). *Essentia documentation*. Music Technology Group, Universitat Pompeu Fabra. Retrieved December 19, 2026.
17. ["Beat detection and BPM tempo estimation"](https://essentia.upf.edu/tutorial_rhythm_beatdetection.html). *Essentia documentation*. Music Technology Group, Universitat Pompeu Fabra. Retrieved December 19, 2026.
18. Müller, Meinard. ["Log-Frequency Spectrogram and Chromagram"](https://audiolabs-erlangen.de/resources/MIR/FMP/C3/C3S1_SpecLogFreq-Chromagram.html). *FMP Notebooks*. International Audio Laboratories Erlangen. Retrieved December 19, 2026.
19. Müller, Meinard; Ewert, Sebastian (2011). ["Chroma Toolbox: MATLAB Implementations for Extracting Variants of Chroma-Based Audio Features"](https://archives.ismir.net/ismir2011/paper/000072.pdf). *12th International Society for Music Information Retrieval Conference*. Retrieved December 19, 2026.
20. ["HPCP"](https://essentia.upf.edu/reference/std_HPCP.html). *Essentia documentation*. Music Technology Group, Universitat Pompeu Fabra. Retrieved December 19, 2026.
21. ["Feature extraction"](https://librosa.org/doc/main/feature.html). *librosa documentation*. Retrieved December 19, 2026.
22. Lartillot, Olivier; Toiviainen, Petri (2007). ["MIR in Matlab (II): A Toolbox for Musical Feature Extraction from Audio"](https://archives.ismir.net/ismir2007/paper/000127.pdf). *Austrian Computer Society*. Retrieved December 19, 2026.
23. ["Essentia"](https://essentia.upf.edu/). *Music Technology Group, Universitat Pompeu Fabra*. Retrieved December 19, 2026.
