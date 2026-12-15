# Tape and vinyl character

---

In audio production, **tape and vinyl character** is the set of audible flaws that analog tape, phonograph discs and early digital equipment add to a recording, and that lo-fi music recreates on purpose. Tape adds wow and flutter, which are slow and fast changes of speed and so of pitch. It also adds saturation, a soft distortion that comes from the magnetic behavior of the tape, and hiss, a broadband noise. Discs add clicks, pops and a dense crackle from dust, scratches and wear in the groove, and their playback chain can add hum and rumble. Early digital samplers and deliberate "bit crushing" add quantization noise from a small number of bits, and aliasing from a low sampling rate.

Digital effects recreate each flaw with a different tool. Wow and flutter come from a delay line whose length is modulated, which pushes the pitch up and down. Saturation comes from nonlinear models, up to physical models of magnetic hysteresis. Hiss, crackle and hum are noise signals added to the sound, and in some plug-ins they repeat at the speed of a virtual record. Bit crushing and sample-rate reduction lower the resolution of the signal directly. In the 2020s, researchers have also trained neural networks on real machines and discs to generate these flaws.

| **Tape and vinyl character** | |
|---|---|
| Field | Audio signal processing |
| Tape flaws | Wow; flutter; saturation; hiss |
| Disc flaws | Clicks; pops; crackle; hum; rumble |
| Digital flaws | Quantization noise; aliasing |
| Wow band | About 0.5 to 6 Hz (AES6) |
| Flutter band | About 6 to 100 Hz (AES6) |
| Flutter test tone | 3,150 Hz |
| Main digital tools | Modulated delay lines; hysteresis models; added noise; bit and sample-rate reduction |

**Contents**

- 1 Definition
- 2 Magnetic tape
  - 2.1 Wow and flutter
  - 2.2 Saturation
  - 2.3 Hiss
- 3 Phonograph discs
  - 3.1 Materials and wear
  - 3.2 Clicks, pops and crackle
- 4 Low-resolution digital audio
  - 4.1 Bit depth
  - 4.2 Sample rate
- 5 Digital recreation
  - 5.1 Wow, flutter and warps
  - 5.2 Saturation models
  - 5.3 Noise, crackle and hum
  - 5.4 Machine-learning models
- 6 See also
- 7 References

## Definition

Vesa Välimäki and colleagues call this kind of processing "antiquing": the treatment of modern audio so that it sounds as if an old technology made it, which is the reverse of restoring an old recording. Their 2008 paper imitates early phonograph and gramophone records. It grew out of a request from a museum that wanted to let visitors hear how audio technology had changed over 150 years, and the authors add that simulated faults can also help to test restoration algorithms.[1]

The textbook *DAFX: Digital Audio Effects* by Udo Zölzer sorts the simulated faults into two groups. Global degradations change every sample of the signal, and include background noise, wow and flutter, and some kinds of nonlinear distortion. Localized degradations, such as the clicks and pops of a record, change only some samples.[2] The book also notes that a stereo file is usually mixed to mono before antiquing, but that a plain average of the two channels fails when the mix depends on time delays or inverted phase between them.[2]

In music production the same flaws are used as effects. John Walden, writing in Sound On Sound in 2024, builds a lo-fi chain in Cubase from bit reduction, added crackle and noise, a slow drift in pitch, distortion, and filters that keep only about 250 Hz to 5 kHz. He notes that the order of the effects in the chain changes the result.[3]

## Magnetic tape

### Wow and flutter

Wow and flutter are unwanted frequency modulation. The tape passes the head at a speed that is not quite constant, so the pitch of everything on it wavers. The Audio Engineering Society standard AES6-2008 divides the fluctuations by rate. Changes below about 0.5 Hz are called drift, and may be heard as a slow shift of the average pitch. Wow runs from about 0.5 to 6 Hz and may be heard as a wavering pitch. Flutter runs from about 6 to 100 Hz and may be heard as a roughness in the sound.[4] The standard measures weighted peak flutter by passing a 3,150 Hz tone through the machine. The tone is demodulated to recover its changes of frequency, weighted by a filter that falls by about 6 dB per octave above and below 4 Hz, and read as a percentage.[4]

Hugh Robjohns wrote in Sound On Sound that the usual mechanical causes are not only the capstan motor, but also eccentric pinch rollers and badly worn rotating guides. A machine that runs at the wrong overall speed also gives pitch and timing errors when its tape is played elsewhere.[5] Gordon Reid, the chairman of the restoration company CEDAR Audio, describes wow as the low-frequency part of the speed error and flutter as the higher-frequency part, and he adds that a tape may also slow down or speed up as it is recorded or replayed.[6] A later Sound On Sound article says that the side-bands and noise modulation of flutter add a low-level grunge to the sound.[7]

### Saturation

A tape carries tiny magnetic oxide particles, about 0.5 micrometers across, in a plastic binder on a polyester film. The record head is a ring of magnetic material with a gap. The signal current in its coil makes a magnetic field at the gap that turns the magnetic domains of the particles, and on playback the magnetized pattern induces a voltage in the coil again.[8] This process is not linear by nature. To make it more linear, machines add bias, a high-frequency sine wave, typically near 150 kHz and generally between 100 and 200 kHz, to the signal. More bias raises the output and lowers the distortion until the output levels off and then falls, so engineers set a slight over-bias.[5]

Tape distortion grows gradually with level. Robjohns gives the maximum operating level of a tape as the level that produces three percent third-harmonic distortion on a 1 kHz tone, and engineers align the machine so that normal peaks sit a little below it.[5] A 2010 Sound On Sound article explains that the tape can hold only so much magnetization, and that high-frequency transients suffer most from this saturation. Its distortion is mainly odd-order, often with significant third-harmonic distortion on loud low notes, while even-order distortion comes mostly from the amplifiers or from magnetized heads. Recording at a high level drives the tape into more distortion and squashes transients. Tape also loses some treble through self-erasure, so a first playback often sounds brighter than later ones.[7]

Speed shapes the sound too. Common speeds are 76, 38, 19 and 9.5 centimeters per second (30, 15, 7.5 and 3.75 in/s). At a lower speed the recorded wavelengths are shorter, and the highest frequency that the machine can reproduce falls. At very low frequencies the response becomes uneven, with peaks and dips known as head bumps. On a stored reel, a strongly recorded passage can partly magnetize the layers next to it, which gives faint echoes before or after the sound, an effect called print-through.[5]

### Hiss

Tape hiss is the noise of the tape itself. The oxide particles stay slightly magnetized even when nothing is recorded, because their fields do not cancel to exactly zero. The particles are small and close together, so the noise lies at high frequencies, in the kilohertz range, and blank tape played loudly sounds like frying.[9] Paul White wrote in Sound On Sound that hiss sits at a roughly constant level, so it is most obvious in quiet passages, where the music does not mask it. It is broadband, like white noise, whose energy doubles with each octave, and random noise of this kind is most audible at high frequencies.[10] CEDAR's Reid notes that tape adds a layer of broadband noise even when its bias is set correctly.[6]

Robjohns gives up to about 60 dB of signal-to-noise ratio for fast-running quarter-inch tape, and says that formats with smaller tracks are noisier.[5] Noise-reduction systems answer this with an encoder and a decoder. They boost quiet high-frequency sound before it reaches the tape and cut it again on playback, which lowers the hiss by the same amount. White gives up to about 10 dB of reduction for Dolby B, up to 20 dB for Dolby C, about 15 dB for the professional Dolby A, up to 25 dB for Dolby SR, and a claimed 30 dB or so for dbx, which compresses the whole signal at a ratio of 2:1 and expands it again at 1:2.[10] A tape recorded with noise reduction and played back without it has the wrong tonal balance.[10]

## Phonograph discs

### Materials and wear

The Preservation Self-Assessment Program of the University of Illinois describes the two main kinds of disc. Shellac records were made from 1897 to the late 1950s from shellac resin with fillers such as clay, slate and limestone, carbon black for color and cotton fibers for strength. They are rigid and brittle. Vinyl records, made of polyvinyl chloride or polystyrene, appeared in the late 1940s and are still in use. Vinyl is fairly soft, so it scratches and abrades easily, and heat can soften and warp it. On every kind of disc, dirt, dust and mold wear the grooves and lower the quality of playback.[11]

### Clicks, pops and crackle

Dust is a common cause of clicks on long-playing records. The International Association of Sound and Audiovisual Archives (IASA) explains that the grooves of an LP are fine, so dust particles are close to the size of the stylus and give clicks and pops. Vinyl also holds an electrostatic charge that pulls dust onto the surface, and sweat and oil from the skin can cause noise, hold more dust and help mold to grow.[12] Reid of CEDAR adds that dust deforms the groove walls of a disc, and that scratches from careless handling and wear from repeated play make further clicks.[6]

Reid separates crackle from clicks. A click is a single impulse that is often easy to see, while crackle is a dense mass of very small impulses that are often not visible on a waveform display. He also lists hum and buzz, steady tones from mains power at 50 or 60 Hz that leak into the audio chain.[6] Eloi Moliner and Välimäki describe gramophone noise as quasiperiodic, and their model of it generates the noise one disc revolution at a time.[13]

## Low-resolution digital audio

### Bit depth

A digital converter stores each sample as one of a fixed number of levels, and the rounding to the nearest level adds an error called quantization noise. An Analog Devices tutorial by Ching Man models this error, for an ideal converter, as a sawtooth that spans one step. From that model it derives the formula `SNR = 6.02N + 1.76`, where `SNR` is the ratio of a full-scale sine wave to the noise in decibels and `N` is the number of bits.[14] Each bit removed thus costs about 6 dB. By the formula a 16-bit signal has about 98 dB, a 12-bit signal about 74 dB and an 8-bit signal about 50 dB. The tutorial notes that the formula assumes the error is unrelated to the input, which it says holds in most cases above six bits.[14]

A "bit crusher" effect lowers the bit depth on purpose. Apple describes the Bitcrusher of Logic Pro as a low-resolution digital distortion that can imitate early digital audio gear. Its Resolution control sets from 1 to 24 bits, and lower settings add more sampling error and distortion, until at very low values the distortion can be louder than the usable signal.[15]

### Sample rate

A sampled signal can hold only frequencies below half its sampling rate. Gordon Reid explained in Sound On Sound that energy above that limit folds back as [[aliasing|Background/Aliasing]] to a lower, wrong frequency: a 10 kHz sine sampled at 13.33 kHz comes out as 3.33 kHz, and at 11.11 kHz as 1.11 kHz. Aliasing cannot be removed after the fact, so a proper converter puts a low-pass filter in front of the sampling stage.[16] A sample-rate reducer for lo-fi work does the opposite on purpose. The Downsampling control of Apple's Bitcrusher divides the rate, so that a setting of 10 turns 44.1 kHz into 4.41 kHz without changing the speed or pitch, and Apple describes the result as artificial aliasing.[15]

Some instruments are known for this sound. The E-mu SP-1200 sampling drum machine of 1987, designed by Dave Rossum, stores sound as 12-bit samples at 26.04 kHz. Rossum Electro-Music, which later reissued it, traces the character of its sound to the audible aliasing and imaging artifacts of its pitch shifting and to its analog SSM2044 filter chip, which Rossum also designed.[17]

## Digital recreation

### Wow, flutter and warps

Speed errors are imitated with a delay line. Julius O. Smith III of Stanford University explains that a delay line whose length changes over time shifts the pitch of the signal inside it, much like the Doppler effect, so a delay whose length is modulated in a quasi-periodic way gives a vibrato.[18] Tape echo machines show the same link between delay and pitch, and Vadim Zavalishin and Julian Parker write that tape-based delays are prized for the way their pitch bends when the delay time changes. A direct simulation of the moving tape costs more processing as the tape speed rises, which grows heavy at short delays, and their 2018 paper gives a method whose cost stays constant except while the tape speeds up.[19] Such effects belong to the wider family of [[delay effects|Background/Reverb and delay]].

Plug-ins then shape the modulation. The free ChowTape plug-in by Jatin Chowdhury takes its flutter pattern from measurements of a Sony TC-260 tape machine, with controls for depth and rate, and models wow as a much slower motion with random variance and drift.[20] Walden simply uses the pitch module of Cubase's FX Modulator for a slow, gentle drift, and suggests a chorus or flanger with automation in versions of Cubase that lack it.[3] For records, the Vinyl plug-in of iZotope models a warped disc as a pitch variation whose depth and shape the user selects, and that repeats at the chosen turntable speed. It can also slow the record to a stop, so that pitch and speed fall together.[21] In the 2010 Sound On Sound article, which has a section on plug-ins by Matt Houghton, Robjohns wrote that he had not yet heard a convincing emulation of wow and flutter, and found the wow and flutter control of Digidesign's Reel Tape not quite like the real thing.[7]

### Saturation models

Many tape plug-ins offer controls for drive, saturation and hysteresis, and some add bias, tape type and speed. The 2010 article lists Crane Song Phoenix, McDSP Analog Channel and PSP Vintage Warmer among them, and says that even the better emulations still lacked something.[7] Hysteresis is the property of a magnetic material whose magnetization does not retrace its curve when the driving field changes back: the material stays magnetized when the field is removed, until a field in the opposite direction drives it back to zero.[22] Chowdhury's 2019 paper builds a physical model of an analog tape machine from basic principles and runs it in real time as a model of the Sony TC-260.[23]

The ChowTape manual describes that model in detail. It solves the Jiles-Atherton model of magnetic hysteresis with a choice of numerical methods, such as Runge-Kutta and Newton-Raphson. Its Drive control changes how hard the signal pushes the hysteresis curve, and Saturation sets where the curve flattens. Lower Bias widens the curve into the dead zone of an under-biased tape. A separate stage applies [[compression|Background/Dynamics processing]] before the hysteresis.[20] Further stages model the treble losses from the spacing between tape and head, the width of the head gap and the thickness of the tape, all of which depend on tape speed, and an azimuth control offsets the two stereo channels in time. Other stages imitate worn tape and tape chewed by a faulty machine.[20]

### Noise, crackle and hum

In plug-ins, crackle and hum can be generated as separate noise signals and mixed in. The iZotope Vinyl manual describes dust and scratch controls, each with an amount and a level, whose clicks repeat at the speed set by the RPM control. Mechanical noise adds the clicks and rumble of the turntable, and electrical noise adds the hum of a preamp, mainly at 60 Hz. A Decade control filters the sound like a record player of a chosen decade, with a narrower bandwidth for earlier decades, and a Wear control adds treble loss and a distortion that grows with the input level. The manual suggests light use of the noises, so that silences do not sound digitally quiet.[21]

Constant noise can be a problem in a mix. Walden uses Cubase's Grungelizer, which adds noise, crackle, distortion and mains hum, and places a gate after it so that the noise stops when the instrument is silent.[3]

### Machine-learning models

Researchers have also trained generative models on real recordings. Moliner and Välimäki used a diffusion model, a neural network that builds a signal by removing noise step by step, to make gramophone noise one disc revolution long, with plausible changes from one revolution to the next. They could also take noise made by hand-tuned signal processing and refine it with the model. In a [[listening test|Background/Listening tests]], listeners often could not tell the synthetic noise from real recordings, and the best version was statistically indistinguishable from real gramophone noise.[13]

Otto Mikkonen, Alec Wright, Moliner and Välimäki applied the same approach to tape in 2023. A recurrent neural network models the hysteresis and filtering of the recording process and its amplifiers. Separate diffusion models generate the delay curves that stand for the speed errors of the tape transport, and the additive noise from electromagnetic sources. The authors report that an objective evaluation showed the system captured the character of a tape recorder well, and suggest its use for virtual copies of vintage recording devices in music production and for audio antiquing.[24]

## See also

- [[Real-time audio programming|Background/Real-time audio programming]]
- [[Seeded randomness|Background/Seeded randomness]]
- [[Loudness perception|Background/Loudness perception]]
- [[Plucked strings|Background/Plucked strings]]

## References

1. Välimäki, V.; González, S.; Kimmelma, O.; et al. (2008). ["Digital Audio Antiquing: Signal Processing Methods for Imitating the Sound Quality of Historical Recordings"](https://aes.org/publications/elibrary/elibrary-page/?id=14378). *Journal of the Audio Engineering Society*. 56 (3): 115-139.
2. Zölzer, Udo (2011). [*DAFX: Digital Audio Effects*, second edition, section 12.6, "Antiquing of Audio Files"](https://www.oreilly.com/library/view/dafx-digital-audio/9780470665992/c12_level1_6.xhtml). Wiley. ISBN 9780470665992.
3. Walden, John (November 2024). ["Cubase 13: Creating Lo-Fi Effects"](https://www.soundonsound.com/techniques/cubase-13-creating-lo-fi-effects). *Sound On Sound*. Retrieved December 13, 2026.
4. ["AES6-2008 (r2012): Method for Measurement of Weighted Peak Flutter of Analogue Sound Recording and Reproducing Equipment"](https://aes.org/publications/standards/preview.cfm?ID=15). *Audio Engineering Society*. Retrieved December 13, 2026.
5. Robjohns, Hugh (May 1997). ["Analogue Tape Machines"](https://www.soundonsound.com/techniques/analogue-tape-machines). *Sound On Sound*. Retrieved December 13, 2026.
6. Reid, Gordon (August 7, 2026). ["Audio Restoration Workflow"](https://cedaraudio.com/article/000001/audio-restoration). *CEDAR Audio*. Retrieved December 13, 2026.
7. Robjohns, Hugh; Houghton, Matt (February 2010). ["Analogue Warmth: The Sound Of Tubes, Tape & Transformers"](https://www.soundonsound.com/techniques/analogue-warmth). *Sound On Sound*. Retrieved December 13, 2026.
8. Nave, R. ["Magnetic Tape Recording"](https://hyperphysics.gsu.edu/hbase/Audio/tape2.html). *HyperPhysics*. Georgia State University. Retrieved December 13, 2026.
9. Nave, R. ["Noise Reduction in Tape Recording"](https://hyperphysics.gsu.edu/hbase/Audio/tape4.html). *HyperPhysics*. Georgia State University. Retrieved December 13, 2026.
10. White, Paul (January 1996). ["Tape Noise Reduction"](https://www.soundonsound.com/techniques/tape-noise-reduction). *Sound On Sound*. Retrieved December 13, 2026.
11. ["Phonograph Record"](https://psap.library.illinois.edu/format-id-guide/phonodisc). *Preservation Self-Assessment Program*. University of Illinois Urbana-Champaign. Retrieved December 13, 2026.
12. ["Cleaning and Carrier Restoration"](https://www.iasa-web.org/node/476). *International Association of Sound and Audiovisual Archives*. Retrieved December 13, 2026.
13. Moliner, Eloi; Välimäki, Vesa (2022). ["Realistic Gramophone Noise Synthesis Using a Diffusion Model"](https://www.dafx.de/paper-archive/details/zE2ROKIkGu4OQFJwxz0FDg). *DAFx-22*. DAFx Paper Archive. Retrieved December 13, 2026.
14. Man, Ching (August 2012). ["Quantization Noise: An Expanded Derivation of the Equation, SNR = 6.02 N + 1.76 dB"](https://www.analog.com/MT-229). *Analog Devices*. Retrieved December 13, 2026.
15. ["Bitcrusher"](https://help.apple.com/logicpro-effects/mac/10.2/en.lproj/lgcef1a8f27c.html). *Logic Pro Effects*. Apple. Retrieved December 13, 2026.
16. Reid, Gordon (September 2000). ["From Sample & Hold To Sample-rate Converters (2)"](https://www.soundonsound.com/techniques/sample-hold-sample-rate-converters-2). *Sound On Sound*. Retrieved December 13, 2026.
17. ["SP-1200 40th Anniversary Edition"](https://www.rossum-electro.com/pages/education-sp-1200). *Rossum Electro-Music*. Retrieved December 13, 2026.
18. Smith, Julius O., III. ["Vibrato Simulation"](https://ccrma.stanford.edu/~jos/pasp/Vibrato_Simulation.html). *Physical Audio Signal Processing*. CCRMA, Stanford University. Retrieved December 13, 2026.
19. Zavalishin, Vadim; Parker, Julian (2018). ["Efficient emulation of tape-like delay modulation behavior"](https://www.dafx.de/paper-archive/details/HeLd0OAtZr6hPw_63LViZg). *DAFx-18*. DAFx Paper Archive. Retrieved December 13, 2026.
20. Chowdhury, Jatin. ["ChowTape manual"](https://ccrma.stanford.edu/~jatin/chowdsp/Products/ChowTapeManual.pdf). *Chowdhury DSP*. Retrieved December 13, 2026.
21. ["Using Vinyl"](https://s3.amazonaws.com/izotopedownloads/docs/vinyl/en/using-vinyl/index.html). *Vinyl Help Documentation*. iZotope. Retrieved December 13, 2026.
22. Nave, R. ["Hysteresis"](https://hyperphysics.gsu.edu/hbase/Solids/hyst.html). *HyperPhysics*. Georgia State University. Retrieved December 15, 2026.
23. Chowdhury, Jatin (2019). ["Real-Time Physical Modelling For Analog Tape Machines"](https://dafx.de/paper-archive/details/Z5Ow_E5YHVxvndTAyeEuzA). *DAFx-19*. DAFx Paper Archive. Retrieved December 13, 2026.
24. Mikkonen, Otto; Wright, Alec; Moliner, Eloi; et al. (2023). ["Neural Modeling of Magnetic Tape Recorders"](https://dafx.de/paper-archive/details/Wr-4rh7sj7ksIHvBvB6h4g). *DAFx-23*. DAFx Paper Archive. Retrieved December 13, 2026.
