# Pink noise and smooth randomness

---

In signal processing and music research, **pink noise**, also called **1/f noise**, is a random signal whose power falls in inverse proportion to frequency, so that slow changes are strong and fast changes are weak. It lies between white noise, whose values have no link to each other, and Brownian noise, a random walk in which each value is the last one plus a small random step. Smooth randomness is the wider practice of making random values that wander from one to the next instead of jumping, for control signals, melodies and textures.

In 1975 the physicists Richard Voss and John Clarke reported that the slow changes of loudness and pitch in recorded music follow a 1/f spectrum, and in 1978 they found that melodies driven by 1/f noise sounded more pleasing than melodies driven by white or Brownian noise. Later studies found 1/f structure in the notated rhythms of classical music and in the timing of human players, and listeners preferred a song whose timing had been loosened with 1/f noise to one loosened with white noise. Some writers doubt what the result means for music. Common ways to make smooth randomness are random walks, filtered white noise, the Voss-McCartney method of adding random sources that change at different rates, sample and hold with slew, and Ken Perlin's gradient noise.

| **Pink noise** | |
|---|---|
| Also called | 1/f noise |
| Field | Signal processing; music research |
| Power spectrum | Proportional to 1/f^β, with β near 1 |
| Slope | About 3 dB less power per octave |
| Neighbors | White noise (β = 0); Brownian noise (β = 2) |
| Found in music | Voss and Clarke, Nature, 1975 |
| Ways to make it | Filtered white noise; Voss-McCartney method |
| Related smooth methods | Random walks; sample and hold with slew; Perlin noise |

**Contents**

- 1 Definition
- 2 Voss and Clarke's research
  - 2.1 Measurements in music and speech
  - 2.2 Music made from noise
- 3 Later research
  - 3.1 Rhythm in notated music
  - 3.2 Timing in performance
  - 3.3 Doubts
- 4 Ways to make smooth randomness
  - 4.1 Random walks
  - 4.2 Filtered white noise
  - 4.3 Random sources at different rates
  - 4.4 Sample and hold with slew
  - 4.5 Perlin noise
  - 4.6 Constraints
- 5 See also
- 6 References

## Definition

A power spectrum shows how much of the power of a signal sits at each frequency. Allen Downey's textbook *Think DSP* describes a family of noises whose power `P` follows `P = K / f^β`, where `f` is frequency, `K` is a constant and `β` is the exponent that sets the steepness of the fall.[1] When `β` is 0, the power is the same at every frequency, and the noise is white noise. When `β` is 2, the noise is Brownian noise, also called red noise because its power gathers at the low end of the spectrum. A value of `β` between 0 and 2 gives pink noise, which looks more random than Brownian noise but still has some correlation between nearby values.[1]

Julius O. Smith III of Stanford's Center for Computer Research in Music and Acoustics (CCRMA) gives the target for pink noise as a fall of about 3 decibels in power for each octave. He notes that composers of computer music often prefer it and that it is common in nature.[2] In their 1975 paper, Voss and Clarke used the term "1/f-like" for spectra that vary as `f^-γ`, with `γ` between about 0.5 and 1.5, over many decades of frequency. They wrote that many fluctuating physical quantities have such spectra.[3]

The difference between the three noises is one of memory. The Fractal Geometry site of Yale University, by Michael Frame, Benoit Mandelbrot and Nial Neger, describes white noise as having no memory, so that each value is unrelated to the one before it. Brownian noise has a short memory, because each value depends on the previous one while the changes themselves are unrelated. The site places 1/f noise between these two extremes and says that there is no general agreement on what causes it in nature.[4]

## Voss and Clarke's research

### Measurements in music and speech

Voss was a graduate student at the University of California, Berkeley, who studied 1/f noise in electronic devices. According to the Yale site, he once connected his spectrum analysis equipment to a radio while a semiconductor sample was being replaced, and the output showed a 1/f spectrum. Other stations gave the same result for classical music, jazz, blues and rock, and news and talk stations gave a rough 1/f spectrum.[5]

Voss and Clarke reported in *Nature* in 1975 that the loudness fluctuations of music and speech, and the pitch fluctuations of music, have 1/f power spectra.[3] They treated pitch fluctuations as a rough measure of [[melody|Background/Melody]].[5] In their longer 1978 paper in the *Journal of the Acoustical Society of America*, they found that the audio power of many musical pieces and of English speech follows a 1/f spectrum down to fluctuations as slow as 0.0005 hertz. The pitch fluctuations of music followed 1/f down to the frequency set by the length of each piece. Speech was different: its pitch fluctuations had one characteristic time of about 0.1 seconds, close to the length of a syllable.[6]

The Yale site shows their loudness spectra for Scott Joplin piano rags, a classical station, a rock station and a news station. In the rags, the strong rhythm adds structure between 1 and 10 hertz, while below 1 hertz the spectrum fits 1/f well. On the rock station the spectrum flattens at time scales longer than one song.[5] The site also reports a good 1/f fit for music from many traditions, among them the music of the Ba-Benzele people, traditional Japanese music, Indian ragas, Russian folk songs, medieval music, Beethoven's Third Symphony, Debussy's piano music and a Beatles song. Voss read the result as a sign that music imitates the way the world changes over time, and the site calls music a "time fractal" because its correlations look the same at the scale of ten notes, a hundred notes and a thousand notes.[5]

### Music made from noise

Voss and Clarke also used noise to compose. In their 1978 experiment, a noise source set the pitch and the duration of each note in turn. Pieces made with 1/f noise sounded pleasing to listeners, pieces made with white noise sounded too random, and pieces made with Brownian noise, with its `1/f^2` spectrum, sounded too correlated. The authors concluded that 1/f noise suits stochastic composition, the writing of music by random processes.[6]

The Yale site explains why the three kinds sound different. In white music, a random number generator picks each note's pitch and length from a set range with no memory of earlier notes, so the line wanders over the whole range with no pattern that a listener can hear. In Brownian music, the generator picks the change in pitch and length instead, so the line moves by small steps in a narrow range, and the site calls it boring. A very high note is rare in Brownian music, because it needs many upward steps in a row. Pink music falls between the two, less random than white music and less predictable than Brownian music.[7] Martin Gardner wrote about the work in his Scientific American column of April 1978. He wrote that good music mixes order with surprise, and that Voss had suggested a way to measure that mixture.[8]

## Later research

### Rhythm in notated music

Levitin, Chordia and Menon studied rhythm alone in 2012. They treated the note onsets of a score as a series of events and measured the power spectrum of 1,788 movements from 558 compositions of Western classical music.[9] The rhythms followed a 1/f^β law, with `β` from about 0.5 to 1 and a median of 0.78. When the note onsets were shuffled, the spectrum became almost flat, like white noise.[9] Symphonies and string quartets had the highest exponents and so the most predictable rhythms, while mazurkas and ragtime were among the least predictable. Among composers, Beethoven's rhythms were among the most predictable and Mozart's among the least.[9] The authors note that earlier work on 1/f in music, including that of Voss and Clarke, looked at only a few pieces. They also suggest, as a hypothesis, that the human senses and motor system may tend both to perceive and to produce 1/f patterns.[9]

### Timing in performance

Hennig and his colleagues measured the small timing errors of a drummer, singers and other subjects who kept a steady rhythm. They found long-range correlations in every subject who could hold the rhythm long enough to analyze, but the exponents varied widely, and they concluded that one universal exponent is very unlikely.[10] They then loosened the timing of a pop song in two ways, once with 1/f noise and once with white noise. Choir singers could tell the two versions apart and significantly preferred the 1/f version. The authors note that the "humanize" functions of professional music software are in essence random number generators that add white noise.[10] Microtiming and humanized timing in groove are covered in [[Meter, swing and groove|Background/Meter, swing and groove]].

Colley and Dean argued in 2019 that 1/f patterns in performance need not come from long-range memory. In their models, short-range dependence over several time lags gave 1/f-like spectra, and they found the same mix in gait and heartbeat data. They named the layers of musical time, such as beats, bars and phrases, as a likely source of 1/f in music.[11]

### Doubts

Not every writer accepts what the 1/f findings say about music. Colley and Dean note that Nettheim challenged Voss and Clarke's study, although the spectral properties of music that they reported are widely accepted.[11] In a 1995 letter to the *Times Higher Education Supplement*, David Cooper, a lecturer in music at the University of Leeds, wrote that some researchers doubted Voss and Clarke's choice of musical measures. He also pointed out that Voss and Clarke had found some modern works, among them works by Stockhausen and Carter, to lack 1/f character, and he questioned the idea that music gains value by being close to nature. Cooper accepted 1/f noise and other fractal methods as useful sources for computer-generated music.[12]

## Ways to make smooth randomness

### Random walks

A random walk is the simplest way to make random values that wander. Each new value is the previous value plus a random step, so in code it is a running sum of random numbers. Downey makes Brownian noise in this way and notes that its values tend to stay high or low for a while.[1] The Max programming environment of Cycling '74 has an object called `drunk` for this purpose. It takes a random step up or down from its stored value, keeps the result inside a set range and limits the size of each step. Its `seed` attribute makes the sequence repeatable, as in [[seeded randomness|Background/Seeded randomness]].[13] A pure random walk is Brownian noise, which Voss and Clarke found too correlated for melody when it drives every note.[6]

### Filtered white noise

Pink noise can be made by passing white noise through a filter that cuts high frequencies gently. Downey's method divides each frequency component of white noise by `f^(β/2)` in amplitude, which gives the power spectrum the wanted slope `β`.[1] Smith points out that the ideal response is irrational, so no filter of finite order is exact, but a low-order filter can come as close as needed, up to a result that sounds the same as true pink noise. His example passes Gaussian white noise through a third-order recursive filter with fixed coefficients and discards the first part of the output, where the filter is still settling.[2]

### Random sources at different rates

Downey describes the Voss-McCartney algorithm as a more efficient alternative to filtering.[1] Its idea is to add up several streams of random numbers that are renewed at different rates: the first at every step, the second at every second step, the third at every fourth step, and so on. In Downey's test the slope of the spectrum came out close to -1, the slope of 1/f noise. A variant by Trammell renews the streams at random moments instead of at even spacing.[14]

### Sample and hold with slew

Analog synthesizers can make random control signals with a sample and hold circuit. Gordon Reid explains in Sound On Sound that the circuit measures its input at each clock pulse and holds that value until the next one, so a noise input becomes a series of random steps. Sent to an oscillator, the steps change the pitch at random; sent to a low-pass filter, they change the tone at each pulse.[15] A simple slew circuit, which limits how fast a voltage can change, rounds each step into a curve. A more complex filter can smooth the steps in a more usual way.[15]

### Perlin noise

Ken Perlin's noise gives smooth random values in one, two or three dimensions. His NYU page includes code for one-dimensional, two-dimensional and three-dimensional versions, and in 1997 the Academy of Motion Picture Arts and Sciences gave him a Technical Achievement Award for it.[16] Perlin writes that noise was first used in 1983 and first published in 1985. It is repeatable and band-limited, which means that most of its energy sits near one frequency, and he compares it to white noise put through a low-pass filter, with smooth hills and valleys.[17] To get detail at many scales, a turbulence function adds noise at doubling frequencies. Noise is also used for effects that change over time, such as ocean waves in film.[17] Its use for landscapes is covered in [[Noise for terrain and placement|Background/Noise for terrain and placement]].

### Constraints

Pachet and his colleagues recast Voss's method as a rule for constraint solvers, programs that search for sequences that meet a set of rules. They showed in 2015 that the rule can be built as a tree of sums of three values, so that it can be checked efficiently. In their melody example, sequences made under the rule tended to have 1/f spectra whatever the other rules of the problem.[18]

## See also

- [[Algorithmic composition|Background/Algorithmic composition]]
- [[Procedural sound effects|Background/Procedural sound effects]]
- [[Subtractive synthesis|Background/Subtractive synthesis]]
- [[Seeded variety that stays good|Background/Seeded variety that stays good]]
- [[Ambient music and kankyo ongaku|Background/Ambient music and kankyo ongaku]]
- [[Expectation and surprise in music|Background/Expectation and surprise in music]]
- [[Timing of natural movement|Background/Timing of natural movement]]

## References

1. Downey, Allen B. (2016). ["Noise"](https://greenteapress.com/thinkdsp/html/thinkdsp005.html). *Think DSP*. Green Tea Press. Retrieved December 15, 2026.
2. Smith, Julius O., III (2011). ["Example: Synthesis of 1/F Noise (Pink Noise)"](https://ccrma.stanford.edu/~jos/sasp/Example_Synthesis_1_F_Noise.html). *Spectral Audio Signal Processing*. CCRMA, Stanford University. Retrieved December 15, 2026.
3. Voss, R.; Clarke, J. (1975). ["'1/f noise' in music and speech"](https://www.nature.com/articles/258317a0). *Nature*. 258: 317-318. doi:10.1038/258317a0.
4. Frame, Michael; Mandelbrot, Benoit; Neger, Nial. ["Cellular Automata and Fractal Evolution: 1/f Noise"](https://gauss.math.yale.edu/fractals/CA/OneOverF/OneOverF.html). *Fractal Geometry*. Yale University. Retrieved December 15, 2026.
5. Frame, Michael; Mandelbrot, Benoit; Neger, Nial. ["Analysis by Voss and Clarke"](https://gauss.math.yale.edu/fractals/Panorama/OneOverFMusic/VossMusic/VossMusic.html). *Fractal Geometry*. Yale University. Retrieved December 15, 2026.
6. Voss, Richard F.; Clarke, John (1978). ["'1/f noise' in music: Music from 1/f noise"](https://doi.org/10.1121/1.381721). *Journal of the Acoustical Society of America*. 63 (1): 258-263. doi:10.1121/1.381721.
7. Frame, Michael; Mandelbrot, Benoit; Neger, Nial. ["1/f Aspects of Music"](https://gauss.math.yale.edu/fractals/Panorama/Music/newOneOverFMusic/OneOverFMusic.html). *Fractal Geometry*. Yale University. Retrieved December 15, 2026.
8. Frame, Michael; Mandelbrot, Benoit; Neger, Nial. ["Martin Gardner"](https://gauss.math.yale.edu/public_html/People/frame/Fractals/Panorama/Music/Gardner/Gardner.html). *Fractal Geometry*. Yale University. Retrieved December 15, 2026.
9. Levitin, D. J.; Chordia, P.; Menon, V. (2012). ["Musical rhythm spectra from Bach to Joplin obey a 1/f power law"](https://pmc.ncbi.nlm.nih.gov/articles/PMC3309746). *Proceedings of the National Academy of Sciences*. 109 (10): 3716-3720. doi:10.1073/pnas.1113828109.
10. Hennig, H.; Fleischmann, R.; Fredebohm, A.; et al. (2011). ["The Nature and Perception of Fluctuations in Human Musical Rhythms"](https://pmc.ncbi.nlm.nih.gov/articles/PMC3202537). *PLoS ONE*. 6 (10): e26457. doi:10.1371/journal.pone.0026457.
11. Colley, I. D.; Dean, R. T. (2019). ["Origins of 1/f noise in human music performance from short-range autocorrelations related to rhythmic structures"](https://pmc.ncbi.nlm.nih.gov/articles/PMC6502337/). *PLoS ONE*. 14 (5): e0216088. doi:10.1371/journal.pone.0216088.
12. Cooper, David (June 30, 1995). ["Fractal flourishes end in musical discord"](https://www.timeshighereducation.com/news/fractal-flourishes-end-in-musical-discord/98827.article). *Times Higher Education*. Retrieved December 15, 2026.
13. ["drunk"](https://docs.cycling74.com/reference/drunk/). *Max Reference*. Cycling '74. Retrieved December 15, 2026.
14. Downey, Allen B. ["Pink Noise"](https://allendowney.github.io/ThinkDSP2/pink_noise.html). *Think DSP*, 2nd edition. Green Tea Press. Retrieved December 15, 2026.
15. Reid, Gordon (August 2000). ["From Sample & Hold To Sample-rate Converters (1)"](https://www.soundonsound.com/techniques/sample-hold-sample-rate-converters-1). *Sound On Sound*. Retrieved December 15, 2026.
16. Perlin, Ken. ["Noise and Turbulence"](https://cs.nyu.edu/~perlin/doc/oscar.html). *New York University*. Retrieved December 15, 2026.
17. Perlin, Ken (2004). ["Implementing Improved Perlin Noise"](https://developer.nvidia.com/gpugems/GPUGems/gpugems_ch05.html). *GPU Gems*. NVIDIA. Retrieved December 15, 2026.
18. Pachet, F.; Roy, P.; Papadopoulos, A.; et al. (2015). ["Generating 1/f Noise Sequences as Constraint Satisfaction: The Voss Constraint"](https://ijcai.org/proceedings/2015/352). *Proceedings of the Twenty-Fourth International Joint Conference on Artificial Intelligence*. 2482-2487.
