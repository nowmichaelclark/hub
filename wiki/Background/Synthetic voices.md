# Synthetic voices

---

In acoustics and sound synthesis, **synthetic voices** are sounds that a machine makes to resemble the human voice. The classic method is formant synthesis, which rests on the source-filter model of the voice. In that model the larynx is a source that makes a buzz rich in harmonics, and the vocal tract is a filter whose resonances shape the buzz into a vowel. The peaks that these resonances leave in the spectrum are called formants. The lowest two formants are enough to tell most vowels apart, and researchers have measured tables of their frequencies since the early 1950s.

A held vowel such as "ahh" or "ooh", or a hum with closed lips, needs only a pitched source and a few resonances that stay still. A small bank of filters can make it, and so can the FOF method of the CHANT program, which builds each formant from short grains of sound. A choir sound adds many such voices that differ slightly in pitch and timing. Intelligible speech is a different and much harder problem. Its formants move all the time, each sound changes with its neighbors, consonants need noise and fast changes, and the timing and melody of a sentence depend on its grammar and meaning. Dennis Klatt's cascade/parallel synthesizer of 1980 could copy almost any utterance from a recording, but rules that turn plain text into fully human-sounding speech stayed out of reach.

| **Synthetic voices** | |
|---|---|
| Field | Speech acoustics; sound synthesis |
| Underlying model | Source-filter model; Gunnar Fant, 1960 |
| Main controls | Fundamental frequency; formant frequencies, bandwidths and levels |
| Vowel data | Peterson and Barney, 1952; Hillenbrand and others, 1995 |
| Speech synthesizer | Klatt's cascade/parallel formant synthesizer, 1980 |
| Singing method | FOF synthesis in IRCAM's CHANT program |
| Formants for a vowel | Three to tell vowels apart; six or more for a lifelike sound |

**Contents**

- 1 Definition
- 2 History
- 3 Principles
  - 3.1 The voice source
  - 3.2 Formants and vowels
  - 3.3 Cascade and parallel filters
  - 3.4 FOF synthesis
- 4 Wordless voices
  - 4.1 Held vowels
  - 4.2 Humming
  - 4.3 Choir sounds
- 5 Speech synthesis
- 6 See also
- 7 References

## Definition

The source-filter model splits the voice into two parts. The larynx is the source, which makes a sound that contains many frequencies. The vocal tract, the passage from the glottis to the lips whose shape the tongue, jaw and lips change, is the filter that alters that spectrum.[1] The simplest version of the model comes from Gunnar Fant (1960) and ignores the way that sound waves in the mouth act back on the source. The UNSW Acoustics Group calls this version too simple but still useful.[1]

Two terms need care. A resonance is a property of the shape of the vocal tract. A formant, in the sense that the UNSW group uses, is the peak that a resonance makes in the envelope of the output spectrum. Speech scientists use "formant" for either thing, so the group advises care with the word.[1] Formant synthesis copies the two parts of the model. A model of the train of pulses from the glottis drives a filter that stands for the formant resonances. The filter is usually a set of second-order sections, each a simple filter with one resonant peak, with one section for each formant, joined in a chain (cascade) or side by side (parallel).[2] Julius O. Smith III of Stanford's Center for Computer Research in Music and Acoustics (CCRMA) describes the method as part physical model, in its separate source and resonators, and part spectral model, in parameters fitted to measured spectra.[2]

## History

Fant was born in Sweden in 1919 and died in 2009. His book *Acoustic Theory of Speech Production* (Mouton, 1960) grew out of his doctoral thesis of 1958. It gave a quantitative account of how the changing vocal tract generates and filters speech sounds, and it became a standard reference.[3] Fant founded the Speech Transmission Laboratory at KTH in Stockholm after he returned to Sweden in 1951. He designed a series of speech synthesizers on the basis of his theory, and a commercial version, OVE III, came into wide use.[3]

Electrical voices are older than the theory. In a review of 1987, Klatt credits Stewart with the earliest electrical formant synthesizer, built in 1922, which gave rough copies of static vowels. Dudley's Voder, which an operator played by hand through ten band-pass filters, was shown at the New York World's Fair of 1939, but it needed much skill and was only marginally intelligible.[4] Lawrence's PAT used formant resonators in parallel, and Fant's OVE I used resonators in series and at first made only vowel-like sounds. By a conference in Stockholm in 1962, both could make close copies of whole sentences. At a demonstration in 1972, John Holmes's parallel formant synthesizer copied a sentence so well that listeners could not reliably tell it from the natural one.[4]

Klatt published the software for his cascade/parallel formant synthesizer in the *Journal of the Acoustical Society of America* in 1980. The paper gives the design, program listings in Fortran, and tables of suggested settings for many English sounds.[5] Smith says that most modern text-to-speech systems based on rules descend from Klatt's software.[2] For singing, Smith describes the FOF method, which he cites to Xavier Rodet (1984), as an extension of the earlier VOSIM algorithm.[2] The CHANT program of IRCAM, the music research institute in Paris, uses it. The fof generator of the Csound language, added in 1990, is loosely based on Michael Clarke's C version of CHANT.[6]

## Principles

### The voice source

In voiced sounds the vocal folds vibrate, usually more than 100 times a second, which is too fast for muscles to drive each cycle. The energy comes instead from the air that flows through the glottis. The fundamental frequency is typically 100 to 400 hertz in speech, and from about 60 hertz to more than 1,500 hertz in singing.[1] The output is a series of harmonics at equal spacing, and the filter of the vocal tract lays an envelope over them. The formants in that envelope are what make the vowel intelligible.[7] In a whisper the folds hardly move, and turbulent air through the slightly open glottis gives a noise source with no harmonics.[7] The heard pitch depends mostly on the spacing of the harmonics, which in voiced speech equals the fundamental frequency, so the fundamental itself need not be present.[1]

Klatt's voicing source is a train of impulses at the fundamental frequency. It passes through a low-pass resonator that makes the spectrum fall by about 12 decibels for each octave. Klatt noted that this source does not reproduce the phase spectrum of a natural glottal pulse. A separate generator of random noise supplies aspiration, the breathy noise of "h", and frication, the hiss of consonants such as "s".[5] Gordon Reid describes the same parts in terms of an analog synthesizer: an oscillator under pitch control, a noise generator and a set of band-pass filters.[8]

### Formants and vowels

The first resonance of the vocal tract, R1, usually lies between about 200 hertz, with a small mouth opening, and 800 hertz. The second, R2, usually lies between about 800 and 2,000 hertz. R1 rises as the mouth opens wider, while R2 depends more on where the tongue narrows the tract.[1] In a language without lexical tones, such as English, the identity of a vowel depends mostly on F1 and F2. F3 matters less, and F4 and F5 mainly change the timbre.[1] The tract is typically 15 to 20 centimeters (6 to 8 in) long. A simple estimate treats it as a tube that is closed at the glottis and open at the lips, with its lowest resonance at `f = c / 4L`, where `c` is the speed of sound and `L` is the length of the tube. For a tube of 170 millimeters (6.7 in) the estimate gives about 500 hertz.[1]

*Formant frequencies of six vowels for an adult male, in hertz, from Gordon Reid in Sound On Sound (2001).[8]*

| Vowel | As in | F1 | F2 | F3 |
|---|---|---|---|---|
| "ee" | leap | 270 | 2300 | 3000 |
| "oo" | loop | 300 | 870 | 2250 |
| "i" | lip | 400 | 2000 | 2550 |
| "e" | let | 530 | 1850 | 2500 |
| "u" | lug | 640 | 1200 | 2400 |
| "a" | lap | 660 | 1700 | 2400 |

Reid writes that experiments of the 1950s found three formants enough to make vowels distinct, while six or more give very lifelike results. For an adult man, a formant is around 100 hertz wide, a little wider at higher frequencies, and women's formants are usually slightly wider than men's. The second formant often moves the most during speech.[8] Reid's example for "ee" sets the second formant 15 decibels below the first and the third 9 decibels below it. He states the sharpness of each peak as Q, the center frequency divided by the width of the peak at half its maximum gain.[8] Klatt's synthesizer gives typical bandwidths of 50, 70 and 110 hertz for the first three formants. Doubling a bandwidth lowers its peak by about 6 decibels.[5]

Gordon Peterson and Harold Barney of Bell Telephone Laboratories published a classic study of vowels in 1952, with about 76 speakers and 70 listeners.[9] Later authors describe the speakers as 33 men, 28 women and 15 children, who said ten vowels in words of the form "h-vowel-d". The study found a high degree of variation, both within one speaker and between speakers.[10] In 1995, James Hillenbrand and colleagues at Western Michigan University repeated and extended the study with 45 men, 48 women and 46 children and twelve vowels. They measured four formants with linear prediction and found many differences from the older averages of F1 and F2.[11] [[Listening tests|Background/Listening tests]] showed that listeners almost always heard the vowel that the talker meant. A single static sample of the formants separated the vowels less well than in the 1952 data, but adding the duration of the vowel and the change of its spectrum over time separated them with high accuracy.[11]

### Cascade and parallel filters

In a cascade the resonators follow one another, so the relative levels of the formant peaks come out right with no separate level control for each. Klatt found the cascade a more accurate model of the vocal tract for vowels. Five resonators in cascade suit a typical male vocal tract of about 17 centimeters (6.7 in), and Klatt suggests four for women and children.[5] Fricatives need a parallel set, because a cascade cannot model a tract whose source lies above the larynx. The parallel branch has six resonators, each with its own level control. The sixth was added for consonants such as "s", whose energy lies near 6 kilohertz.[5]

Klatt's design has 39 control parameters, of which up to 20 can change during an utterance, and it updates them every five milliseconds. It runs at 10,000 samples a second, which limits the output to 5 kilohertz. Klatt chose this limit because speech stays intelligible when the energy above about 5 kilohertz is removed.[5] On a modular analog synthesizer, Reid shows, band-pass filters like those of [[subtractive synthesis|Background/Subtractive synthesis]] can say "eeee", with voltages that control the frequency, Q and level of each formant. Such a patch can morph "aaaa" into "eeee" for one voice, but it becomes unwieldy when several notes play at once.[8]

### FOF synthesis

The FOF method models the response of the vocal tract to one pulse as a sum of about three sine waves, each with an exponential decay, one for each formant. It drives them with a simple impulse instead of a modeled glottal pulse, which saves computation. A rising half-cycle of a sine wave smooths the start of each burst to reduce buzziness.[2] IRCAM's documentation calls each FOF a small grain of sine wave with a precisely shaped envelope. A train of these grains forms a formant whose center frequency, level, shape and bandwidth can all be controlled. Several FOF generators share one impulse train, whose rate sets the fundamental frequency, and five generators are typical for a voice.[12] CHANT also offers banks of resonant filters, a noise generator and a sound-file player, in 11 configurations called patches.[12]

Csound's fof generator starts a new burst at the rate of the fundamental and places the spectral peak of each burst at the formant frequency. Above about 25 hertz the bursts fuse into a speech-like formant, and below that rate the generator acts as a form of granular synthesis.[6] The bandwidth sets how fast each burst decays, and the rise time sets the width of the skirts of the formant. Typical rise, duration and decay times for a voice are 0.003, 0.02 and 0.007 seconds. Each fof gives one formant, and the manual suggests summing four or more for a vocal imitation.[6]

## Wordless voices

### Held vowels

A sung "ahh" has an open mouth and so a high first formant. The Csound manual's example of an alto "a" puts F1 at 800 hertz, F2 at 1,150 hertz, F3 at 2,800 hertz, F4 at 3,500 hertz and F5 at 4,950 hertz, on a fundamental of about 262 hertz. The same example glides to an alto "i" with F1 at 350 hertz and F2 at 1,700 hertz.[6] An "ooh" has both of its lowest formants low: Reid gives 300 and 870 hertz for the vowel of "loop".[8]

High notes change the problem. The usual range of R1, about 300 to 800 hertz, overlaps the range of a soprano. When the fundamental reaches or passes R1, sopranos raise R1 toward it, and above about C6 some tune R2 to the fundamental instead.[1] Smith notes that formants are hardest to estimate at a high fundamental, because the harmonics sample them too sparsely.[2] Classically trained male singers often have an extra peak between about 2 and 4 kilohertz, where hearing is very sensitive, called the singer's formant. Johan Sundberg attributed it to a cluster of the third, fourth and fifth resonances, which singers make by lowering the larynx.[1] In a paper of 1995, Sundberg placed the singer's formant near 3 kilohertz.[13] The peak is usually weaker, or harder to show, in women.[1]

A steady formant pattern alone can sound mechanical. Klatt wrote that the dull, lifeless quality of many synthetic voices may come partly from the lack of small variations from one pitch period to the next.[4] Sten Ternström and Sundberg wrote in 2007 that formant synthesis driven by rules needs little memory and is very flexible. Its modular engine makes it easy to hear the effect of different source waveforms and formant filters. The hard parts that they name are consonants that sound natural and the higher levels of musical expression.[14]

### Humming

A hum with closed lips is a nasal sound. The soft palate is lowered and the mouth is closed, so the air leaves only through the nose. The first nasal resonance of an adult is typically near 250 hertz and strengthens the first or second harmonic of the voice.[15] Reflections from the closed mouth and the nasal cavity interfere and make antiresonances, which are dips in the spectrum. The strongest dip weakens the components near the first formant. The large, soft surfaces of the nose absorb sound, which damps the resonances and widens their bandwidths, the first one most of all. The nasal formants favor the low harmonics, so the spectrum falls more steeply than for an oral vowel.[15]

A study of 2022 measured 33 adult men who said "m" and also did a yoga breathing exercise that consists of a long hum. The first formant was about 242 hertz for both sounds. The first antiformant was about 750 hertz for "m" and about 705 hertz for the hum.[16] The authors note that a nasal murmur, the stretch of sound with the mouth closed and the nasal passage open, generally has a low formant of about 200 to 300 hertz.[16] Klatt's synthesizer models nasal sounds with a pole-zero pair in the cascade branch: a fixed nasal resonance near 270 hertz and a nasal zero, an antiresonance, that moves. The parallel branch also has its own nasal resonator.[5]

### Choir sounds

A choir that sings in unison does not sound like one voice made louder. Pritish Chandna and colleagues summarize Sten Ternström's work of 1991: an ensemble gives sounds best described by statistical spreads of pitch, loudness and timbre, yet listeners hear a unison as having one pitch.[17] Pitch scatter is the standard deviation, across the singers, of the mean fundamental frequency of each note. In expert listening tests with synthesized sounds, listeners accepted up to 14 cents of scatter, where a cent is a hundredth of a semitone, but preferred 0 to 5 cents for a unison.[17] Singers also differ in timing, so for a short time at the change from one note to the next, the voices are not all in step.[17] Chandna and colleagues propose a deep-learning framework that separates, analyzes and synthesizes the four sections of soprano, alto, tenor and bass choirs.[17]

## Speech synthesis

A text-to-speech system works in two stages. The first analyzes the text to find the structure of each sentence and the sounds of each word. The second turns that abstract description into a waveform.[4] In Klatt's example, the sentence "Joe ate his soup" passes through phonemes, then context-dependent variants of them such as the flapped "t" of "ate", then rules for duration and for the pitch contour, and finally 19 control parameters for the formant synthesizer.[4] Klatt argued that joining stored recordings of whole words fails. Words in a sentence last about half as long as words said alone, and stress, rhythm and intonation depend on syntax and meaning. English may also have more than 1.7 million surnames, which no word list can cover.[4]

The sounds themselves are harder than held vowels. The formant transitions of a consonant depend on the sounds on each side of it, and a short vowel may never reach its target formants, an effect called undershoot.[4] Hillenbrand's study found that even vowels are told apart by their duration and the way that their spectra change, not by one fixed formant pattern.[11] Reid notes that consonants are modeled not by a spectral shape but by changes in level and bursts of noise that the tongue and lips shape.[8] Klatt also found that scaling a male voice, with formants raised by 15 percent and the fundamental raised by 70 percent, did not give a convincing female voice.[4]

Copying a recording is far easier than writing rules. In a test of 337 consonant-vowel syllables copied with Klatt's synthesizer, trained phoneticians identified more than 98 percent of the vowels and 95 percent of the consonants. Klatt warned that settings derived from theory alone often give speech that is unnatural and only marginally intelligible, and he recommended matching the spectra of a natural recording.[5] For rules, Klatt reported about 95 percent consonant intelligibility for his own rules of 1970 and about 75 percent for Rabiner's rules of 1968. Human speech of the same kind of syllables was recognized more than 99 percent correctly, which Klatt treated as the goal.[4]

Klatt's rules became products. His phoneme-to-speech program from MIT's MITalk system was licensed to Telesensory Systems in 1976 and led to the Prose-2000 of Speech Plus in 1982. His later Klattalk system was licensed to Digital Equipment Corporation in 1982, and DECtalk was announced in 1983.[4] Klatt still concluded in 1987 that several scientific problems kept systems from completely human-sounding speech. He judged that a model of the articulators would probably be the final answer, but its high cost in computation and the lack of data for its rules prevented its use at the time.[4]

## See also

- [[FM synthesis|Background/FM synthesis]]
- [[Plucked strings|Background/Plucked strings]]
- [[Voice budget|Background/Voice budget]]
- [[Loudness perception|Background/Loudness perception]]
- [[Aliasing|Background/Aliasing]]
- [[Neural audio models|Background/Neural audio models]]

## References

1. Wolfe, Joe; Garnier, Maëva; Smith, John (2009). ["Voice Acoustics: an introduction to the science of speech and singing"](https://newt.phys.unsw.edu.au/jw/voice.html). *UNSW Acoustics Group*. Retrieved December 13, 2026.
2. Smith, Julius O., III. ["Formant Synthesis Models"](https://ccrma.stanford.edu/~jos/pasp/Formant_Synthesis_Models.html). *Physical Audio Signal Processing*. CCRMA, Stanford University. Retrieved December 13, 2026.
3. Flanagan, James L.; Forsberg, Hans G.; Lang, William W. (2011). ["Gunnar Fant"](https://www.nationalacademies.org/read/12884/chapter/15). *Memorial Tributes: Volume 14*. National Academies Press. Retrieved December 13, 2026.
4. Klatt, D. H. (1987). ["Review of text-to-speech conversion for English"](https://sail.usc.edu/~lgoldste/Ling582/Week%2013/Klatt1987.pdf). *Journal of the Acoustical Society of America*. 82 (3): 737-757.
5. Klatt, D. H. (1980). ["Software for a cascade/parallel formant synthesizer"](https://www.fon.hum.uva.nl/david/ba_shs/2009/klatt-1980.pdf). *Journal of the Acoustical Society of America*. 67 (3): 971-995.
6. ["fof"](https://csound.com/manual/opcodes/fof/). *Csound Manual*. Retrieved December 13, 2026.
7. ["Glottal signal, vocal tract resonances and output sound"](https://newt.phys.unsw.edu.au/jw/glottis-vocal-tract-voice.html). *UNSW Acoustics Group*. Retrieved December 13, 2026.
8. Reid, Gordon (March 2001). ["Formant Synthesis"](https://www.soundonsound.com/techniques/formant-synthesis). *Sound On Sound*. Retrieved December 13, 2026.
9. Peterson, G. E.; Barney, H. L. (1952). ["Control Methods Used in a Study of the Vowels"](https://doi.org/10.1121/1.1906875). *Journal of the Acoustical Society of America*. 24: 175-184. doi:10.1121/1.1906875.
10. Clopper, C. G.; Pisoni, D. B.; de Jong, K. (2005). ["Acoustic characteristics of the vowel systems of six regional varieties of American English"](https://pmc.ncbi.nlm.nih.gov/articles/PMC3432912/). *Journal of the Acoustical Society of America*. 118 (3): 1661-1676.
11. Hillenbrand, J.; Getty, L. A.; Clark, M. J.; et al. (1995). ["Acoustic characteristics of American English vowels"](https://doi.org/10.1121/1.411872). *Journal of the Acoustical Society of America*. 97: 3099-3111. doi:10.1121/1.411872.
12. ["Chant 'Patches'"](https://support.ircam.fr/docs/om-libraries/om-chant/co/Intro.html). *OM-Chant 2.0 User Manual*. IRCAM. Retrieved December 13, 2026.
13. Sundberg, J. (1995). ["The singer's formant revisited"](https://www.speech.kth.se/qpsr/1995/1995_36_2-3_083-096.pdf). *STL-QPSR*. 36 (2-3): 83-96.
14. Ternström, S.; Sundberg, J. (2007). ["Formant-based synthesis of singing"](https://www.isca-archive.org/interspeech_2007/ternstrom07_interspeech.html). *Proceedings of Interspeech 2007*: 4013-4014.
15. Rakerd, B.; Hunter, E. J.; Lapine, P. (2019). ["Resonance Effects and the Vocalization of Speech"](https://pmc.ncbi.nlm.nih.gov/articles/PMC7591156/). *Perspectives of the ASHA Special Interest Groups*. 4 (6): 1637-1643. doi:10.1044/2019_pers-19-00052.
16. Prakash, P.; Boominathan, P.; Mahalingam, S. (2022). ["Acoustic Description of Bhramari Pranayama"](https://pmc.ncbi.nlm.nih.gov/articles/PMC9895480/). *Indian Journal of Otolaryngology and Head and Neck Surgery*. 74 (Suppl 3): 4738-4747.
17. Chandna, P.; Cuesta, H.; Petermann, D.; et al. (2022). ["A Deep-Learning Based Framework for Source Separation, Analysis, and Synthesis of Choral Ensembles"](https://www.frontiersin.org/journals/signal-processing/articles/10.3389/frsip.2022.808594/pdf). *Frontiers in Signal Processing*. 2: 808594.
