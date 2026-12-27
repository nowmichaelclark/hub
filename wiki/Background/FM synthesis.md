# FM synthesis

---

In electronic music, **FM synthesis** (frequency modulation synthesis) is a method of making sound in which one oscillator, the modulator, varies the frequency of a second oscillator, the carrier, at an audio rate. The modulation adds new frequencies, called sidebands, above and below the carrier. The ratio of the carrier frequency to the modulator frequency decides where the sidebands fall, and so whether the tone is harmonic, like most pitched instruments, or inharmonic, like a bell. A value called the modulation index decides how many sidebands are strong, and so how bright the tone is. If an envelope changes the index during a note, the brightness changes too, much as it does in acoustic instruments.

John Chowning found the method at Stanford University in 1967 and published it in 1973. Stanford patented it and licensed it to Yamaha, which put it in the DX7 synthesizer of 1983. The DX7 groups its oscillators into six operators that can be joined in 32 patterns called algorithms. FM became known for its electric piano, bell and brass sounds. FM needs only a few oscillators for a rich and changing spectrum, so it was cheap to run in digital hardware, although the DX7 was hard to program.

| **FM synthesis** | |
|---|---|
| Field | Sound synthesis |
| Inventor | John Chowning |
| Discovered | 1967, at Stanford University |
| First paper | 1973, Journal of the Audio Engineering Society |
| Patent | US 4,018,121, granted April 19, 1977 |
| Best-known instrument | Yamaha DX7 (1983) |
| Main controls | Carrier-to-modulator ratio; modulation index |

**Contents**

- 1 Definition
- 2 History
  - 2.1 Discovery
  - 2.2 Patent and Yamaha
- 3 Principles
  - 3.1 Sidebands and the modulation index
  - 3.2 Reflected side frequencies
  - 3.3 Carrier-to-modulator ratio
  - 3.4 Spectra that change in time
- 4 Operators and algorithms
- 5 Instrument sounds
- 6 Cost and difficulty
- 7 See also
- 8 References

## Definition

In frequency modulation, a carrier wave has its frequency pushed up and down by a second signal, the modulating wave. The process is well known from radio. Chowning wrote in 1973 that its equations had not been used in any significant way to make audio spectra in which both waves are in the audio band, so that the new frequencies form the heard spectrum directly.[1] The amount by which the carrier frequency moves from its average is the peak deviation, and it rises with the amplitude of the modulating wave.[1]

Chowning wrote the basic signal as `e = A sin(at + I sin(bt))`. Here `e` is the output at each moment, `A` is the peak amplitude, `a` is the carrier frequency and `b` is the modulating frequency, both in radians per second. `I` is the modulation index, which is the peak deviation `d` divided by the modulating frequency `m`.[1] The frequency of a sine wave at any moment is the rate of change of its phase, so FM can also be seen as phase modulation (PM).[2] Bill Schottstaedt of Stanford's Center for Computer Research in Music and Acoustics (CCRMA) says the two give no essential difference for synthesis and cost the same to compute.[3]

## History

### Discovery

Chowning was a percussionist who received a doctorate from Stanford in 1966. His interest in placing sounds in space led him to Max Mathews at Bell Labs, and he came back with Mathews's MUSIC IV program on punched cards.[4] In the autumn of 1967 he made a vibrato with two sine-wave oscillators on the mainframe of the Stanford Artificial Intelligence Laboratory and pushed its rate far beyond what a human player can do. Once the vibrato was too fast to hear as a cycle, the sound no longer wavered in pitch but changed in tone color. With an undergraduate mathematics student, he then confirmed that the theory of FM radio also held at audio rates.[4] CCRMA's profile of Chowning says that the work grew out of his study of how listeners judge the distance of a sound, and that the research of Jean-Claude Risset inspired it.[5]

Chowning published the method in the Journal of the Audio Engineering Society in September 1973. He did the research on a Digital Equipment Corporation PDP-10 computer with the MUSIC V program, in which a simple FM instrument is two oscillators and an adder.[1] He thanked George Gucker for the first insight into reflected side frequencies.[1]

### Patent and Yamaha

The patent, "Method of synthesizing a musical sound", names Chowning as inventor and Stanford as assignee. It has a priority date of March 26, 1974, was filed on May 2, 1975, and was granted on April 19, 1977, as US 4,018,121. Google Patents gives its expected expiry as April 19, 1994.[6]

Sources give different dates for the license. CCRMA says that Stanford licensed the patent to Yamaha in 1973.[5] A Yamaha article by Jerry Kovarsky says that American organ makers declined it, and that Yamaha's first FM product, the F70 Electone organ of 1981, came seven years after Yamaha obtained the license. In Chowning's account, the Yamaha engineer Kazukiyo Ishimura understood the work in about ten minutes, and the company president Genichi Kawakami supported the cost.[4] The large GS1 keyboard, with two sets of four operators, and the smaller GS2 followed. Their sounds were preset, but users could load new ones from magnetic strips. In 1982 the CE20 offered a smaller and cheaper preset synthesizer.[4]

The DX7 appeared in 1983. It had 61 keys that responded to velocity and touch, and it could play 16 notes at once, its [[voice limit|Background/Voice budget]]. Users could program their own sounds, and the DX7 was among the first instruments to document MIDI System Exclusive messages so that computer editors could control it.[4] Chowning says Yamaha spent more than seven years and the work of almost a hundred engineers on it.[4] In the United Kingdom it sold for £1,495.[7]

## Principles

### Sidebands and the modulation index

When the index is zero, there is no modulation and only the carrier sounds. As the index rises, new frequencies appear above and below the carrier at steps of the modulating frequency, at `c + m`, `c - m`, `c + 2m`, `c - 2m` and so on. Energy leaves the carrier and spreads over more and more of these side frequencies.[1] The strength of each pair follows a Bessel function of the first kind: the function of order zero scales the carrier, the function of order one scales the first pair, and so on. A side frequency of high order needs a large index before it becomes loud. The total bandwidth is about `BW = 2(d + m)`.[1]

Gordon Reid, writing in Sound On Sound, gives a rough scale. An index of about 0.1 or less brings in only the nearest sidebands, while an index of about five gives a broad spectrum.[8] Because the index is the deviation divided by the modulating frequency, it grows with the amplitude of the modulator and falls as the modulator frequency rises.[8] The Bessel functions swing between positive and negative values, and a negative value means that the component has inverted phase.[9] At some index values the carrier itself disappears altogether.[8]

### Reflected side frequencies

With some ratios and index values, lower sidebands fall below 0 hertz. These negative frequencies reflect back into the audible range with inverted phase, and they add to or cancel the components that are already there.[1] Chowning's example has the carrier and the modulator both at 100 hertz and an index of four. The second lower sideband lands on the carrier and strengthens it, while the third lower sideband lands on the first upper sideband at 200 hertz with the opposite sign and weakens it.[1] Chowning saw this mixing as the special richness of the method, because it gives a large variety of harmonic and inharmonic spectra.[1]

### Carrier-to-modulator ratio

When the ratio of the carrier frequency `c` to the modulating frequency `m` is a ratio of whole numbers, `c/m = N1/N2`, the spectrum is harmonic. With all common factors removed, the fundamental is `c/N1`, which equals `m/N2`.[1] Chowning gave simple rules for such ratios. If `N2` is 1, every harmonic is present. If `N2` is even, only odd harmonics are present, as with 1/2 or 3/2. If `N2` is 3, every third harmonic is missing.[1] Reid compares the results with the waves of analog synthesizers: a ratio of 1:1 at an index of one resembles a filtered sawtooth wave, and a ratio of 1:2 resembles a square wave.[9]

A ratio of irrational numbers, such as one to the square root of two, gives an inharmonic spectrum, because the reflected components fall between the others.[1] Chowning summed it up in this way: the ratio fixes where the components are, and the index fixes how many of them have significant strength.[1] Some software writes the ratio the other way up. The Max documentation of Cycling '74 defines its harmonicity ratio as the modulator frequency divided by the carrier frequency.[10]

### Spectra that change in time

Chowning drew on research showing that the way a spectrum changes during a note is critical to how listeners identify its timbre. Natural sounds change most during their attack and decay, while most synthesized spectra of his time had fixed proportions and sounded lifeless.[1] In FM, if the index is made a function of time, the bandwidth of the spectrum follows the shape of that function.[1] The Max tutorial calls the index the main control of brightness and so a prime candidate for its own envelope, which need not match the amplitude envelope.[10] Reid notes that, for this reason, FM does not need a filter to shape the tone.[8]

## Operators and algorithms

Yamaha's instruments call each building block an operator. Reid defines an operator as an oscillator together with its envelope generators, mixers and amplifiers.[9] The DX7 has six operators, each with its own envelope of six stages, plus a pitch envelope for the whole voice.[7] They can be connected in one of 32 fixed patterns called algorithms, which Yamaha designed.[4] In the diagram of an algorithm, the operators that act as carriers sit on the bottom row and the modulators sit above them. A modulator can drive several carriers, and several modulators can act on one carrier. In algorithm 32 every operator goes straight to the output with no FM at all, which works like an organ.[9] Yamaha's four-operator models offered eight algorithms.[11]

Yamaha also added feedback, in which an operator modulates itself. Chowning calls it an effective and simple means of giving a sound an edge.[4] Schottstaedt explains that a sine wave with feedback becomes close to a sawtooth wave, with harmonics that weaken as their number rises. He cites Norio Tomisawa's US patent 4,249,447 of 1981, and he notes Tomisawa's advice to keep the feedback index between 0 and 1.5. Schottstaedt himself warns that an index above 1.0 can give bursts of noise.[3]

## Instrument sounds

Chowning's 1973 paper gives settings for three classes of tone, all built from one instrument with an amplitude envelope and an index envelope.[1] For brass he followed Risset's analysis of trumpet tones, in which the energy spreads over a wider band as the tone gets louder. He used a ratio of 1/1, with carrier and modulator both at 440 hertz, and made the index rise from zero to five in step with the amplitude.[1] For woodwinds he used a ratio of 3/1, with a 900 hertz carrier, a 300 hertz modulator and an index that rises from zero to two, so that the third harmonic stands out at the start. A ratio of 5/1 gave a bassoon. A 900 hertz carrier with a 600 hertz modulator gave only odd harmonics over a 300 hertz fundamental, like a clarinet.[1] Adding a small constant, such as half a hertz, to the modulator made the reflected sidebands miss the upper ones slightly, which gave a gentle beat.[1]

Percussive sounds have spectra that are usually inharmonic and that go from complex to simple as they decay.[1] For a bell, Chowning used a 200 hertz carrier and a 280 hertz modulator, a ratio of 1/1.4, with an index of 10 that falls with an exponential amplitude envelope over 15 seconds. The spectrum starts dense and thins to little more than the 200 hertz carrier as the sound dies away. The same ratio with a duration of 0.2 seconds and an index of two gave a drum. An 80 hertz carrier with a 55 hertz modulator and an index that starts at 25 and falls very fast gave a wood drum, with a burst of wide-band energy followed by a strong resonance.[1]

The same ideas carry over to other instruments. The Max tutorial makes an electric piano from a bell-like patch by giving it a slightly mistuned harmonic ratio. It makes a xylophone from its trumpet ratio of one by giving it a sharp attack and a small index.[10] Paul Wiffen wrote in Sound On Sound that FM gave fairly realistic bell, brass and electric piano tones, and other metallic timbres.[11] MusicRadar calls the DX7's electric piano famed and says that it became a staple of smooth jazz.[7]

## Cost and difficulty

Chowning concluded that FM is much easier than the additive and subtractive methods that give similar spectra, because the mathematics of the modulation does most of the work.[1] Schottstaedt describes simple FM as giving a full spectrum for little computation.[3] The Max documentation also says that FM's use of very few oscillators makes it efficient next to additive synthesis of the same sounds.[10]

The saving is a digital one. Reid notes that FM is almost always digital, since analog parts are hard to calibrate.[8] He adds that a modular analog copy of the DX7 would need 96 oscillators, 96 amplifiers and 96 envelope generators. Some analog polyphonic synthesizers with stable digitally controlled oscillators, such as the Oberheim Matrix 6, can do simple FM with two oscillators.[9] The low cost of sound did not make the DX7 easy to use. MusicRadar says that users struggled with its unintuitive programming through membrane switches and one data slider.[7]

## See also

- [[Real-time audio programming|Background/Real-time audio programming]]
- [[Web Audio API|Background/Web Audio API]]
- [[Reverb and delay|Background/Reverb and delay]]
- [[Plucked strings|Background/Plucked strings]]
- [[Aliasing|Background/Aliasing]]
- [[Fitting a synthesizer to a sound|Background/Fitting a synthesizer to a sound]]

## References

1. Chowning, John M. (1973). ["The Synthesis of Complex Audio Spectra by Means of Frequency Modulation"](https://web.eecs.umich.edu/~fessler/course/100/misc/chowning-73-tso.pdf). *Journal of the Audio Engineering Society*. 21 (7): 526-534.
2. Smith, Julius O., III. ["Frequency Modulation (FM) Synthesis"](https://ccrma.stanford.edu/~jos/sasp/Frequency_Modulation_FM_Synthesis.html). *Spectral Audio Signal Processing*. CCRMA, Stanford University. Retrieved December 6, 2026.
3. Schottstaedt, Bill. ["An Introduction to FM"](https://ccrma.stanford.edu/software/snd/snd/fm.html). *CCRMA, Stanford University*. Retrieved December 6, 2026.
4. Kovarsky, Jerry (August 17, 2020). ["Discovering Digital FM: John Chowning Remembers"](https://hub.yamaha.com/discovering-digital-fm-john-chowning-remembers/). *Yamaha Hub*. Retrieved December 6, 2026.
5. ["John Chowning"](https://ccrma.stanford.edu/people/john-chowning). *CCRMA, Stanford University*. Retrieved December 6, 2026.
6. Chowning, John M. (April 19, 1977). ["Method of synthesizing a musical sound"](https://patents.google.com/patent/US4018121A). *US Patent 4,018,121*. Google Patents. Retrieved December 6, 2026.
7. Future Music (October 28, 2021). ["Vintage music tech icons: Yamaha DX7"](https://www.musicradar.com/news/vintage-music-tech-icons-Yamaha-DX7). *MusicRadar*. Retrieved December 6, 2026.
8. Reid, Gordon (April 2000). ["An Introduction To Frequency Modulation"](https://www.soundonsound.com/techniques/introduction-frequency-modulation). *Sound On Sound*. Retrieved December 6, 2026.
9. Reid, Gordon (May 2000). ["More On Frequency Modulation"](https://www.soundonsound.com/techniques/more-frequency-modulation). *Sound On Sound*. Retrieved December 6, 2026.
10. ["Synthesis Tutorial 5: Frequency Modulation"](https://docs.cycling74.com/legacy/max8/tutorials/06_synthesischapter05). *Max 8 Documentation*. Cycling '74. Retrieved December 6, 2026.
11. Wiffen, Paul (September 1997). ["Synth School: Part 3"](https://www.soundonsound.com/techniques/synth-school-part-3). *Sound On Sound*. Retrieved December 6, 2026.
