# Phone speakers

---

In audio engineering, **phone speakers** are the tiny loudspeakers built into mobile phones and tablets, and mixing for them is the work of shaping sound so that it stays clear and full when it plays through them. A phone speaker must fit in a thin case, with a very small closed air space behind its diaphragm. This raises its resonance and leaves it with little output in the bass. Heat and the limited travel of the diaphragm cap how loud it can play, and some phones play in mono.

The ear makes up for part of the loss. A listener hears the pitch of a harmonic tone from its upper harmonics even when the fundamental frequency is missing, an effect that was firmly established by the middle of the 20th century. Virtual bass systems, such as the commercial MaxxBass, use this effect: they add harmonics of bass notes that are too low for the speaker, so that the low pitch is still heard. Mixers who target phones keep the low end in check, give the midrange most of the space, check that the mix still works in mono and avoid heavy limiting, because phones and streaming services control loudness themselves. Android offers apps an effect for this work, DynamicsProcessing, with equalizers, multiband compressors and a limiter.

| **Phone speakers** | |
|---|---|
| Field | Audio engineering; psychoacoustics |
| Lowest useful frequency | About 100 to 200 Hz for small loudspeakers (Moliner et al.) |
| Resonance of one studied module | Near 1 kHz |
| Key effect | Missing fundamental (residue pitch) |
| Effect established | Schouten, 1940; Licklider, 1954 |
| Bass method | Virtual bass (added harmonics) |
| Early commercial system | MaxxBass (1999 paper) |
| Android effect | DynamicsProcessing, API level 28 |

**Contents**

- 1 Small speakers
  - 1.1 Size and resonance
  - 1.2 Heat, excursion and loudness
- 2 The missing fundamental
  - 2.1 Pitch without a fundamental
  - 2.2 History
- 3 Virtual bass
  - 3.1 Principle
  - 3.2 Methods
  - 3.3 MaxxBass
- 4 Mono compatibility
- 5 Mixing techniques
  - 5.1 Frequency balance
  - 5.2 Loudness and dynamics
  - 5.3 Checking on devices
- 6 See also
- 7 References

## Small speakers

### Size and resonance

A phone speaker, or microspeaker, works like a larger loudspeaker, but all of its parts must fit inside a thin case. Zhi-Xiong Jiang and colleagues explain that the lack of room inside portable devices leads designers to put the front chamber of the speaker module at the side, a design called side-firing. The closed air space under the diaphragm, called the back volume, adds stiffness to the moving system and so raises its fundamental resonance. In the modules that they studied, this fundamental resonance shows as a peak near 1 kHz. A heavier coil or a more flexible diaphragm lowers the resonance, and a lighter coil or a stiffer diaphragm raises it.[1]

J. R. Chang and C. N. Wang of National Taiwan University studied how to get more bass from such a speaker in a tablet. They joined a front chamber to a long, rectangular port in the shape of a pipe. The two resonate together, so that a speaker with only modest cone travel can reach a high level below its free-air resonance. In a tablet of 25 centimeters (10 in), the design extended the frequency response from 630 Hz down to 300 Hz.[2]

Other sources give lower limits for other devices. Eloi Moliner, Jussi Rämö and Vesa Välimäki of Aalto University state that the lowest frequency that a small loudspeaker reproduces adequately usually lies between about 100 and 200 Hz.[3] A report on the blog of Audiokinetic, made with support from Next Studio, describes tests of four phones that were popular in China. In recordings of games, the response of the Android phones began to rise from about 220 Hz, while that of the iPhone 7 Plus rose more gently from about 400 Hz. Above about 10 kHz the response fell away, although the iPhone rose again from about 16 kHz.[4]

### Heat, excursion and loudness

Paul Pickering, in an Electronic Design article sponsored by Texas Instruments, gives a speaker of 15 by 11 millimeters (0.59 by 0.43 in) as an example of the little space that mobile devices leave for audio. He names heat and excessive movement as the two main causes of speaker failure. Up to 95 percent of the energy that goes into a loudspeaker becomes heat, which can melt wires or soften the adhesive that holds the coil. Too much travel can drive the coil into the back plate or tear its suspension.[5]

The traditional protection is a fixed cap on the output of the amplifier. This keeps the speaker safe, but it also restricts the level over the whole range and suppresses peaks. A smart amplifier instead runs a real-time model of the speaker, built from measurements in the lab. It takes the voltage and current at the speaker, the temperature and the supply voltage as inputs. It sets a largest safe excursion of the diaphragm and a highest safe temperature of the voice coil, and it adjusts the amplifier to stay inside them.[5]

Phones also limit the level of what apps play. In the Audiokinetic tests, content louder than about −12 LKFS (loudness on a K-weighted scale, relative to digital full scale) did not sound louder, because the automatic gain control of each phone acted like a compressor. The report treats −16 LKFS as almost the highest level that all of the tested phones could reproduce.[4]

## The missing fundamental

### Pitch without a fundamental

A pitched sound, such as a sung note or a plucked bass string, is usually a harmonic complex. It is a set of sine components at whole-number multiples of one frequency, the fundamental frequency (F0). Listeners still hear the pitch of the F0 when the energy at the F0 is taken away, and also when noise masks it. Andrew Oxenham calls this the pitch of the missing fundamental, and he treats it as an important benchmark in the search for how the brain codes pitch.[6]

The harmonics do not all count equally. Low-numbered harmonics are resolved: each falls in its own auditory filter. They give a clearer, more robust and more accurate pitch than high-numbered harmonics, which crowd into one filter and reach the ear only as a fluctuation at the rate of the F0. Human hearing spans about 20 to 20,000 Hz, but only repetition rates from about 30 to 4,000 Hz give a pitch clear enough to carry a melody.[6]

### History

The question of how the ear hears the fundamental goes back to the mid-19th century, with work by Seebeck in 1841, Ohm in 1843 and Helmholtz. The effect of the missing fundamental was firmly established in the mid-20th century, by Schouten in 1940 and by Licklider in 1954.[6] A handbook entry at Simon Fraser University defines the residue as the upper partials of a tone that cannot be heard one by one, because they stimulate one shared region of the basilar membrane, narrower than a critical band. When these partials are harmonic, listeners hear the pitch of the residue, which is the missing fundamental. The entry lists two papers by J. F. Schouten as sources, "The Residue: A New Component in Subjective Sound Analysis" and, with colleagues, "Pitch of the Residue" in the Journal of the Acoustical Society of America.[7] Moliner and his co-authors date that paper to 1962 and cite it as a basis of virtual bass.[3]

## Virtual bass

### Principle

Erik Larsen and Ronald M. Aarts described the conflict in loudspeaker design that virtual bass tries to resolve. Listeners want more low-frequency output, while makers want smaller speakers and cabinets. Larsen and Aarts proposed processing that makes a small speaker seem to have a stronger low end without raising, and perhaps while lowering, the power that it radiates at low frequencies. The methods depend on psychoacoustic effects and on nonlinear signal processing, and the authors judged them in a listening test.[8]

Moliner and his co-authors explain why a simple equalizer is not enough. Boosting the lowest frequencies needs a very high level of energy, which causes distortion and can damage the speaker. A virtual bass system instead creates harmonics of the bass, and the missing fundamental lets the listener hear the low pitch from them. In their system, the bass below the cutoff frequency of the speaker is turned into harmonics that are band-limited to the range from the cutoff to four times the cutoff. These harmonics are then boosted, usually by 8 to 12 decibels.[3]

### Methods

Early systems used a nonlinear device, which distorts the low band in the time domain to create harmonics. Patents of the late 1990s used full-wave and half-wave rectifiers. Larsen and Aarts later published a general framework for such devices and, in 2005, a textbook on audio bandwidth extension. Nonlinear devices have weak points. One of the tested devices performs poorly in tests of intermodulation distortion, so the authors use it only on transients and not on tonal material, and a half-wave rectifier creates even harmonics, which can make the low pitch sound one octave too high.[3]

Another family uses a phase vocoder, which pitch-shifts the low band to create each harmonic. It gives precise control over the weight of each harmonic and works well on steady tones, but its frame-based processing smears transients such as drum hits. Hybrid systems therefore split the signal into transient and steady parts and treat each one with the better method.[3] Moliner and his co-authors proposed a hybrid of this kind and tested it against older methods with 11 listeners in a MUSHRA [[listening test|Background/Listening tests]], with a cutoff of 150 Hz. On the scale from 0 to 100, their method scored 47.0 on average, the phase vocoder 36.2 and the nonlinear device 29.4, against 98.6 for the reference.[3]

### MaxxBass

MaxxBass was one of the first commercial virtual bass products. It used nonlinear processing with a feedback multiplier.[3] D. Ben-Tzur and M. Colloms presented it at the 106th convention of the Audio Engineering Society, in Munich in May 1999.[9] They point out how hard it is to lower the resonance of a small loudspeaker efficiently. According to the authors, a correct use of MaxxBass gives an apparent extension of the bass of up to about one and a half octaves.[10]

Paul White reviewed the Waves MaxxBass plug-in in Sound On Sound in 1998. The plug-in analyzes the bass below a cutoff set by the user and creates harmonics about an octave above it. For compact speakers, White suggests a cutoff of 80 to 100 Hz. Frequencies below about 80 Hz make the cones of small speakers move a lot without giving much useful bass, so cutting that region and adding harmonics can give more apparent bass with less cone movement. For general mixes, he lowers the original bass by about 3 decibels and adds just enough harmonics to bring back its perceived level. He notes that the harmonics create the illusion of bass but not the physical feeling of deep bass, and that material processed for small speakers sounded boxy on his main studio monitors.[11]

## Mono compatibility

Phone speakers may play in mono or give only a narrow stereo image. Justin Sheriff, writing in Sound On Sound in 2026, warns that panning is therefore not a reliable way to separate instruments in the midrange on such systems.[12] Some phones have two speakers. Apple said that the stereo speakers of the iPhone 7, which it announced on September 7, 2016, were twice as loud as those of the iPhone 6s.[13]

When a stereo mix is folded down to mono, some parts can lose level or change tone. Matt Houghton of Sound On Sound gives the example of a Haas delay, a short delay of 5 to 35 milliseconds that is used to make a part sound wide. The part can vanish or change in tone and level in the mono sum because of phase cancellation. A [[delay|Background/Reverb and delay]] outside that range avoids the cancellation, but it is then heard as a separate echo. Houghton lists methods of width that survive mono better, among them panning only to left, center and right, reverb, chorus, double-tracking and mid/side width processing, which he calls inherently compatible with mono for material that is already stereo.[14] Hugh Robjohns of the same magazine advises listening to the mono sum and aiming for an acceptable result, even if it is not perfect.[15]

## Mixing techniques

### Frequency balance

Sheriff writes that the midrange from about 500 Hz to 4 kHz dominates what listeners hear on small systems, and that the band from 1 to 4 kHz carries the consonants that make words clear. Small speakers cannot play true sub-bass, and a heavy low end uses up headroom and causes distortion at normal volumes. He advises keeping the low frequencies under control with filters and dynamics processing, and making the bass easier to hear by adding harmonics with distortion or a dedicated processor. For drums, he suggests bringing out the click of the kick-drum beater instead of its deepest energy.[12]

Game audio teams make similar choices. Chris Sweetman of Sweet Justice told Post Magazine in 2015 that some frequencies, low ones above all, do not carry well through a phone, so the mobile soundtrack of Eisenhorn: Xenos has less low-end content.[16] The Audiokinetic report found the 4 to 5 kHz band to need the most care on every tested phone, and it advises less energy near 11 kHz.[4]

### Loudness and dynamics

Small speakers struggle to play loud, but Sheriff writes that limiting a mix hard for loudness usually costs clarity and punch. Most streaming services normalize loudness by default, which cancels much of the gain, so he advises keeping dynamic contrast instead.[12] Richard Aitken of the game studio Kwalee told Post Magazine that he follows a non-mandatory Sony guideline of −16, measured with Nugen Audio's VisLM meter. In Kwalee's game Wave Champions, collision sounds take priority, and other sounds are turned down while they play.[16] The general methods are described in [[dynamics processing|Background/Dynamics processing]] and [[loudness perception|Background/Loudness perception]].

On Android, apps can apply equalization and compression to their own audio with the DynamicsProcessing effect, added in API level 28. Each channel passes through an input gain, a multiband equalizer, a multiband compressor, a second multiband equalizer and a limiter. Every channel has its own parameters, and most of them, such as gains, attack and release times and thresholds, can change in real time. An app attaches the effect to one AudioTrack or MediaPlayer through that player's audio session ID.[17] Ricardo A. Garcia described the effect in a paper for the 145th convention of the Audio Engineering Society in 2018. He covers its use in the Sound Amplifier accessibility service and names acoustic compensation as another possible use.[18]

### Checking on devices

Sheriff advises keeping nearfield monitors as the main reference and using a small speaker only as a check at key stages. Mixes can be streamed or sent to a phone for this check. Plug-ins such as Sonarworks SoundID Reference and Audified MixChecker Pro simulate the sound of many consumer devices. A fix for one system can cause a problem on another: a mix with a strong midrange can tire listeners on earbuds, and a restrained low end can lose depth on full-range speakers.[12] White gives the same warning about mixes tuned for small speakers, which can sound tubby on full-range systems.[11] For the FIFA 15 game on Android, Electronic Arts aimed for one mix that sounds good on many speakers and in many places, and Post Magazine reports that Emanuel Balaceanu of EA Romania is said to have a wall of mobile devices on which to test the game.[16]

## See also

- [[Real-time audio programming|Background/Real-time audio programming]]
- [[Procedural sound effects|Background/Procedural sound effects]]
- [[Tape and vinyl character|Background/Tape and vinyl character]]
- [[Web Audio API|Background/Web Audio API]]
- [[Android changes for game developers|Background/Android changes for game developers]]

## References

1. Jiang, Z.-X.; Park, J.-H.; Xu, D.-P.; et al. (2023). ["Analysis and Prediction of Mid-High Peak Frequency for Microspeaker with Side-Firing Front Chamber"](https://www.mdpi.com/2076-3417/13/2/1018). *Applied Sciences*. 13 (2): 1018. doi:10.3390/app13021018.
2. Chang, J. R.; Wang, C. N. (2019). ["Bass Extension of Microspeaker System on Mobile Device"](https://www.cambridge.org/core/journals/journal-of-mechanics/article/bass-extension-of-microspeaker-system-on-mobile-device/2F765A1986D3D93F3D8A365ACC4C8A7A). *Journal of Mechanics*. 35 (4): 487-498. doi:10.1017/jmech.2018.28.
3. Moliner, E.; Rämö, J.; Välimäki, V. (2020). ["Virtual Bass System with Fuzzy Separation of Tones and Transients"](https://acris.aalto.fi/ws/portalfiles/portal/51973173/Eloi2020_Virtual_bass_DAFx2020.pdf). *Proceedings of the 23rd International Conference on Digital Audio Effects (DAFx-20)*. 86-93.
4. ["Loudness and frequency response on popular smart phones"](https://blog.audiokinetic.com/en/loudness-and-frequency-response-on-popular-smart-phones/). *Audiokinetic*. Retrieved December 19, 2026.
5. Pickering, Paul (December 19, 2017). ["Make Your Audio System Sound Better with Smart Amp Technology"](https://www.electronicdesign.com/technologies/analog/article/21805959/make-your-audio-system-sound-better-with-smart-amp-technology). *Electronic Design*. Retrieved December 19, 2026.
6. Oxenham, A. J. (2012). ["Pitch Perception"](https://doi.org/10.1523/JNEUROSCI.3815-12.2012). *The Journal of Neuroscience*. 32 (39): 13335-13338. doi:10.1523/JNEUROSCI.3815-12.2012.
7. ["Residue"](https://www.sfu.ca/sonic-studio-webdav/handbook/Residue.html). *Simon Fraser University*. Retrieved December 19, 2026.
8. Larsen, E.; Aarts, R. M. (2002). ["Reproducing Low-Pitched Signals through Small Loudspeakers"](https://www.aes.org/e-lib/browse.cfm?elib=11088). *Journal of the Audio Engineering Society*. 50 (3): 147-164.
9. ["AES 106th Convention"](https://www.aes.org/publications/preprints/lists/106.cfm). *Audio Engineering Society*. May 1999. Retrieved December 19, 2026.
10. Ben-Tzur, D.; Colloms, M. (1999). ["The Effect of MaxxBass Psychoacoustic Bass Enhancement System on Loudspeaker Design"](https://www.aes.org/e-lib/browse.cfm?elib=8288). *Audio Engineering Society 106th Convention*. Preprint 4892.
11. White, Paul (February 1998). ["Waves Maxxbass"](https://www.soundonsound.com/reviews/waves-maxxbass). *Sound On Sound*. Retrieved December 19, 2026.
12. Sheriff, Justin (July 2026). ["Mixing For Mobile"](https://www.soundonsound.com/techniques/mixing-mobile). *Sound On Sound*. Retrieved December 19, 2026.
13. ["Apple introduces iPhone 7 & iPhone 7 Plus, the best, most advanced iPhone ever"](https://www.apple.com/newsroom/2016/09/apple-introduces-iphone-7-iphone-7-plus/). *Apple Newsroom*. September 7, 2016. Retrieved December 19, 2026.
14. Houghton, Matt (August 2015). ["Q. Can Haas delays be mono-compatible?"](https://www.soundonsound.com/sound-advice/q-can-haas-delays-be-mono-compatible). *Sound On Sound*. Retrieved December 19, 2026.
15. Robjohns, Hugh (June 2009). ["Q. Does mono compatibility still matter?"](https://www.soundonsound.com/sound-advice/q-does-mono-compatibility-still-matter). *Sound On Sound*. Retrieved December 19, 2026.
16. ["Audio For Mobile Games"](https://www.postmagazine.com/Publications/Post-Magazine/2015/March-1-2015/Audio-For-Mobile-Games.aspx). *Post Magazine*. March 1, 2015. Retrieved December 19, 2026.
17. ["DynamicsProcessing"](https://developer.android.com/reference/android/media/audiofx/DynamicsProcessing). *Android Developers*. Retrieved December 13, 2026.
18. Garcia, Ricardo A. (2018). ["The New Dynamics Processing Effect in Android Open Source Project"](https://research.google/pubs/the-new-dynamics-processing-effect-in-android-open-source-project/). *Audio Engineering Society Convention 145*. Google Research. Retrieved December 19, 2026.
