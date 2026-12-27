# Bells and struck metal

---

In musical acoustics and sound synthesis, **bells and struck metal** are a family of sounds made when a hammer, clapper or mallet strikes a bell, bowl, bar or other metal body and sets it ringing in many modes at once. Each mode is a pattern of vibration with its own frequency, and in metal bodies these frequencies are seldom whole-number multiples of a lowest one. The result is an inharmonic spectrum, unlike the harmonic spectrum of a string. Western bell founders tune the lowest five partials of a church bell, called the hum, the prime, the tierce, the quint and the nominal, to set ratios. The tierce sits a minor third above the prime, and together the five partials form a minor triad that gives church bells a somber tone. The pitch that a listener hears, the strike note, is a subjective tone and need not match any one partial.

Two further traits shape the sound. A bell is nearly round, so each mode comes as a pair with almost the same frequency, and the two members of a pair beat against each other as the sound swells and fades. The partials also die away at different rates, and in general the low ones last longest. Singing bowls show the same physics, and a rubbed bowl gives a steady tone that rises and falls in loudness as the mallet goes round.

Synthesizers copy these sounds in three main ways. Additive synthesis adds one decaying sine wave for each partial, and Jean-Claude Risset built well-known computer bells this way at Bell Laboratories in the 1960s. Modal synthesis drives a bank of tuned resonant filters, one for each mode, with a short strike. FM synthesis, as John Chowning showed, gives a bell-like tone from only two oscillators.

| **Bells and struck metal** | |
|---|---|
| Field | Musical acoustics; sound synthesis |
| Main trait | Inharmonic partials |
| Church bell partials | Hum, prime, tierce, quint, nominal |
| Ideal ratios | 0.5, 1, 1.2, 1.5 and 2 times the prime |
| Other traits | Beating doublets; partials that decay at different rates |
| Synthesis methods | Additive; modal; FM |
| Early computer bells | Jean-Claude Risset, Bell Laboratories, 1960s |
| Modal software | Modalys (IRCAM); ModalBar (Synthesis ToolKit) |

**Contents**

- 1 Definition
- 2 Acoustics of bells
  - 2.1 Partials and tuning
  - 2.2 Strike note
  - 2.3 Doublets and beating
  - 2.4 Decay
- 3 Singing bowls
- 4 Additive synthesis
  - 4.1 Bells built from partials
  - 4.2 Risset's bells
- 5 Modal synthesis
- 6 FM bells
- 7 See also
- 8 References

## Definition

A ringing bell vibrates in a set of fixed patterns called mode shapes, and each pattern has its own natural, or modal, frequency.[1] On a [[plucked string|Background/Plucked strings]] that is fixed at both ends, such as a guitar string, the natural frequencies are whole-number multiples of the lowest one, which is the harmonic case.[2] The lengthwise vibration of a bar is also harmonic. When a thin bar bends, its modal frequencies instead grow with the square of `2n + 1`, where `n` is the number of the mode, so they do not line up as harmonics. Dan Russell of Pennsylvania State University gives an aluminum bar of 30 centimeters (12 in) whose first bending modes are at 233, 644, 1266 and 2098 hertz.[3]

John Chowning listed two traits of percussive sounds in his 1973 paper on FM synthesis: their components usually do not fall in the harmonic series, and their spectrum goes from complex to simple as the sound decays.[4]

## Acoustics of bells

### Partials and tuning

Bell founders in the West tune the first five partials of a church bell. These are the hum, the fundamental (also called the prime), the tierce, the quint and the nominal. In the ideal tuning they stand at 0.5, 1.0, 1.2, 1.5 and 2.0 times the fundamental, so the hum is an octave below, the tierce a minor third above, the quint a fifth above and the nominal an octave above. Together the partials form a minor triad, which Jon Young, Sean Collier and Aaron Stearns of Penn State's Applied Research Laboratory link to the somber tone of church bells. They measured a full-size replica of the Liberty Bell and found the five partials at 174, 323, 381, 510 and 623 hertz, close to the ideal ratios.[1]

Thomas Rossing, a physicist at Northern Illinois University, wrote in 1997 that Western founders began to tune bell partials harmonically in about the 17th century. A Dutch carillon bell of a newer design replaces the strong minor third of the traditional bell with a major third. Bells in China are far older, and some are more than 3,000 years old. Many of these early bells are oval, and they give two different notes according to where they are struck, usually a minor third or a major third apart. A set of 65 such bells from about 433 BC came from the tomb of Marquis Yi of Zeng.[5]

Above the nominal the partials grow more crowded and less regular. A demonstration titled "Effect of Spectrum on Timbre", hosted by the Center for Computer Research in Music and Acoustics (CCRMA) at Stanford University, analyzes a carillon bell by the Hemony founders. Its partials include the hum at 251 hertz, the prime at 501 hertz, the minor third and the fifth at 603 and 750 hertz, and the nominal at 1005 hertz. Higher up come a twelfth at 1506 hertz, an upper octave at 2083 hertz and further partials at 2421 and 2721 hertz.[6]

### Strike note

The pitch that a listener names for a bell is called the strike note. Young, Collier and Stearns describe it as a subjective tone. It comes from the way the modes combine and from the listener's learned sense of how a fundamental relates to its harmonics.[1] In the Hemony bell of the demonstration, the strike note is close to 500 hertz, about B4.[6]

### Doublets and beating

A bell is close to round, so each of its modes appears as a pair of modes, called a degenerate pair or doublet. Small faults make the two members of a pair differ slightly in frequency, and the near-matched pitches beat against each other. Young and his co-authors say that this adds a subtle harshness to the sound.[1]

Beating is what happens whenever two tones of almost the same frequency sound together. The sum is a tone at the average of the two frequencies, with a loudness that swells and falls. Russell writes the rate of the swells as `f_beat = |f1 - f2|`, where `f1` and `f2` are the two frequencies in hertz, so two partials 2 hertz apart beat twice a second.[7] The Feynman Lectures on Physics note that the swells come faster as the two tones move further apart, and that the ear has trouble following more than about ten of them each second.[8]

### Decay

Each mode of a bell has a loss factor, which sets how long it rings. The Penn State team found these among the hardest values to predict, and they name the bronze alloy and the flaws of casting as the main causes of the loss.[1] Risset wrote that a synthetic copy of a percussion sound seems artificial if all its partials die away together. In real sounds the decay times differ, and they are in general longer for the low frequencies.[9]

## Singing bowls

A singing bowl is a metal bowl that a player strikes, or rubs around the rim with a mallet called a puja. Brandon August, Aditya Mahara and Thomas Moore of Rollins College describe bowls made mostly of brass with other metals, hammered into a nearly symmetric half-sphere and turned by hand on a lathe. A strike usually excites about three vibration patterns at once and gives a complex sound. Rubbing forms only one pattern, by a fast series of sticks and slips between puja and rim, and the tone is close to pure. The pattern turns with the puja, so its loud and quiet parts face the listener in turn, and the sound grows loud and soft four times in each turn of the puja.[10]

Denis Terwagne of the University of Liège and John Bush of the Massachusetts Institute of Technology measured four antique bowls from Tibet. Their lowest mode lay between 187 and 428 hertz. A tap with a wooden mallet excited several modes, while rubbing with a mallet wrapped in leather excited mainly the lowest mode. In one rubbed bowl two peaks a few hertz apart appeared near the lowest mode, and a beat was heard. The authors trace the split to small departures from perfect symmetry, which leave two copies of the mode at slightly different frequencies. Water in a bowl lowers its frequencies, and in one bowl the lowest mode fell from 187 hertz when empty to 144 hertz when full.[11]

## Additive synthesis

### Bells built from partials

Additive synthesis builds a sound by adding sine waves, one for each partial, each with its own frequency, level and envelope. The CCRMA demonstration shows this with the Hemony bell. It adds the bell's partials in eight steps, from the hum upward, each with its original frequency, phase and envelope over time, so that the bell sound builds up step by step.[6]

### Risset's bells

Risset, a French composer, was born on March 13, 1938, and died on November 21, 2016. His IRCAM biography says that he worked at Bell Laboratories in New Jersey with Max Mathews and John Pierce in 1964 and 1965 and again in 1967 and 1968.[12] In his own account, he spent several years with Mathews there between 1964 and 1969. In 1969 he gathered his work into an introductory catalog of computer-synthesized sounds, with recordings and scores for Mathews's MUSIC V program so that others could make the sounds again.[9]

An archive of Csound versions of the catalog, kept at codemist.co.uk, describes two of its percussive instruments. Entry 410 of the catalog gives a bell tone of seven components at 1, 2, 2.4, 3, 4.5, 5.33 and 6 times the fundamental. Each component has its own exponential decay, and their lengths differ so that the sine waves do not die away together. Entry 420 gives gong-like tones. When all their components decay together, the result is a fixed spectrum like an electronic chime. When the decay times are roughly in inverse proportion to frequency, so that high components fade first, the sound gains life. In the last tones of that entry, close components overlap and beat.[13]

Miller Puckette of the University of California, San Diego gives a version of Risset's bell for the Pure Data program. It has 11 partials, each with its own relative amplitude, frequency and duration, after the book by Charles Dodge and Thomas Jerse. The frequency of each partial is the note's frequency times a ratio, plus a small detuning in hertz. Each partial has only an attack and a decay, and its decay time is a multiple of the note's length, so some partials fade sooner than others.[14]

Risset used such methods to compose synthetic bells and gongs with a harmony chosen in advance. He noted that the inharmonic spectra of real bells and gongs are outside the composer's fine control, and that octaves and fifths, which suit harmonic tones, can be highly dissonant intervals for some inharmonic tones.[9]

## Modal synthesis

Modal synthesis models a struck object as a set of modes driven by a short excitation. Perry Cook of Princeton University describes it as close to a subtractive model, since an excitation passes through filters that shape it. In his account the method is general and cheap when few modes are needed, and it suits struck objects of metal, glass and wood. It is weaker where the contact with the object must be direct and continuous.[15] It thus shares a source-and-filter structure with [[subtractive synthesis|Background/Subtractive synthesis]].

Julius O. Smith III of Stanford University explains the method in his book *Physical Audio Signal Processing*. The filter is a bank of second-order sections in parallel, one for each mode, and each mode is described by its frequency, its bandwidth or damping, and its gain. The models can come from the mathematics of a system or from fits to measured responses.[16] The bandwidth fixes the decay. Smith gives the radius of each filter pole as `R = e^(-pi B / fs)`, where `B` is the bandwidth in hertz and `fs` is the sample rate, so a wide band means a fast decay. The modal form is usually more efficient than a direct model of masses and springs, but it is not directly physical, so it is hard to extend to nonlinear behavior.[16]

Measurement gives the values that such a model needs. The Penn State study of the Liberty Bell glued accelerometers to the bell, struck it at many points with a hammer that measured its force, and fitted the results to find the frequency, shape and loss factor of each mode.[1]

At IRCAM, Jean-Marie Adrien created a modal program, first named Mosaic, for his doctoral thesis in physics. Joseph Morrison later rebuilt it in C++, and it became Modalys. In Modalys an exciter acts on a resonator through a connection such as a strike, a pluck or a push.[17] The Synthesis ToolKit (STK) of Perry Cook and Gary Scavone has a ModalBar class for struck bars, which Csound also offers. Its presets include marimba, vibraphone and agogo, and its controls include the hardness and position of the stick.[18]

## FM bells

[[FM synthesis|Background/FM synthesis]] gives bell tones with far fewer oscillators. In Chowning's 1973 bell, a carrier at 200 hertz is modulated at 280 hertz, a ratio of 1 to 1.4 that makes the components inharmonic. The modulation index follows the exponential amplitude envelope, which lasts 15 seconds, and falls from 10 toward zero as the sound decays. The spectrum begins dense and thins out until the 200 hertz carrier is the main component as the sound dies away.[4]

## See also

- [[Reverb and delay|Background/Reverb and delay]]
- [[Ambient music and kankyo ongaku|Background/Ambient music and kankyo ongaku]]
- [[Voice budget|Background/Voice budget]]
- [[Real-time audio programming|Background/Real-time audio programming]]
- [[Physical models with nonlinear parts|Background/Physical models with nonlinear parts]]
- [[Optimal transport between sounds|Background/Optimal transport between sounds]]

## References

1. Young, Jon; Collier, Sean; Stearns, Aaron (October 5, 2026). ["What did the Liberty Bell sound like?"](https://physicstoday.aip.org/quick-study/what-did-the-liberty-bell-sound-like). *Physics Today*. 79 (11): 60-62. doi:10.1063/pt.103283cd08. Retrieved December 13, 2026.
2. Russell, Daniel A. (2012). ["The Plucked Fixed-Fixed String"](https://www.acs.psu.edu/drussell/Demos/Pluck-Fourier/Pluck-Fourier.html). *Acoustics and Vibration Animations*. Pennsylvania State University. Retrieved December 15, 2026.
3. Russell, Daniel A. (December 27, 2023). ["Flexural Vibration of a Rectangular Bar"](https://www.acs.psu.edu/drussell/Demos/Flexural-Bar/flexural.html). *Acoustics and Vibration Animations*. Pennsylvania State University. Retrieved December 13, 2026.
4. Chowning, John M. (1973). ["The Synthesis of Complex Audio Spectra by Means of Frequency Modulation"](https://web.eecs.umich.edu/~fessler/course/100/misc/chowning-73-tso.pdf). *Journal of the Audio Engineering Society*. 21 (7): 526-534.
5. Rossing, Thomas D. (June 17, 1997). ["Acoustics of Eastern and Western Bells, Old and New"](https://acoustics.org/pressroom/httpdocs/133rd/2pmu1.html). *Acoustical Society of America*. Retrieved December 13, 2026.
6. ["ASA 28 - Effect Of Spectrum On Timbre"](https://ccrma.stanford.edu/~malcolm/correlograms/text/53%20Effect%20Of%20Spectrum%20On%20Timbre.html). *CCRMA, Stanford University*. Retrieved December 13, 2026.
7. Russell, Daniel A. (July 25, 1996). ["Superposition of Waves"](https://www.acs.psu.edu/drussell/Demos/superposition/superposition.html). *Acoustics and Vibration Animations*. Pennsylvania State University. Retrieved December 13, 2026.
8. Feynman, Richard P.; Leighton, Robert B.; Sands, Matthew. ["Beats"](https://www.feynmanlectures.caltech.edu/I_48.html). *The Feynman Lectures on Physics*. Vol. I, chapter 48. California Institute of Technology. Retrieved December 13, 2026.
9. Risset, Jean-Claude. ["Computer Music: Why?"](https://posgrado.unam.mx/musica/lecturas/tecnologia/optativasRecomendadas/Risset_ComputerMusic%20why.pdf). *National Autonomous University of Mexico*. Retrieved December 13, 2026.
10. August, Brandon; Mahara, Aditya; Moore, Thomas (May 15, 2012). ["Dynamics of a Himalayan Singing Bowl"](https://acoustics.org/pressroom/httpdocs/163rd/August_2pMU4.html). *Acoustical Society of America*. Retrieved December 13, 2026.
11. Terwagne, D.; Bush, J. W. M. (2011). ["Tibetan singing bowls"](https://thales.mit.edu/bush/wp-content/uploads/2012/08/TibetanBowls.pdf). *Nonlinearity*. 24 (8): R51-R66. doi:10.1088/0951-7715/24/8/R01.
12. ["Jean-Claude Risset"](https://brahms.ircam.fr/en/jean-claude-risset). *IRCAM*. May 27, 2021. Retrieved December 13, 2026.
13. ["Main Group 02: Additive Synthesis, Same Units"](https://codemist.co.uk/AmsterdamCatalog/02/index.html). *codemist.co.uk*. June 27, 2007. Retrieved December 13, 2026.
14. Puckette, Miller (December 30, 2006). ["Additive synthesis: Risset's bell"](https://msp.ucsd.edu/techniques/latest/book-html/node71.html). *University of California, San Diego*. Retrieved December 13, 2026.
15. Cook, Perry R. ["Modal Synthesis"](https://ccrma.stanford.edu/workshops/dsp2008/prc/modal.pdf). *CCRMA, Stanford University*. Retrieved December 13, 2026.
16. Smith, Julius O., III (2010). ["Modal Expansion"](https://ccrma.stanford.edu/~jos/pasp/Modal_Expansion.html). *Physical Audio Signal Processing*. W3K Publishing. Retrieved December 13, 2026.
17. Dudas, Richard. ["An Introduction to Modalys"](https://support.ircam.fr/docs/Modalys/3.6/Introduction.html). *Modalys Documentation 3.6*. IRCAM. Retrieved December 13, 2026.
18. ["STKModalBar"](https://csound.com/docs/manual/STKModalBar.html). *The Canonical Csound Reference Manual*. Retrieved December 13, 2026.
