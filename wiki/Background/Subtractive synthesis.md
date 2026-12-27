# Subtractive synthesis

---

In sound synthesis, **subtractive synthesis** is a method that starts from a sound rich in harmonics and uses filters to take away the parts that are not wanted. The usual chain on a synthesizer has an oscillator that makes the raw wave, a filter that shapes its tone, and an amplifier that sets its level. Envelopes and low-frequency oscillators (LFOs) then change the filter, the level and the pitch over the course of a note. The method was in use by the mid-1950s, and it grew further with the voltage-controlled filters of the modular synthesizers of the 1960s.

The choice of wave sets the starting tone: a sawtooth is bright, a square is hollow and a triangle is soft. The filter's cutoff, slope and resonance then decide how much of that brightness remains. An envelope that opens the filter quickly gives a plucked start, and a slow one gives a bowed or blown start, and other settings of the same few parts give basses, leads and pads.

| **Subtractive synthesis** | |
|---|---|
| Field | Sound synthesis; electronic music |
| Principle | Filter a sound rich in harmonics |
| Main parts | Oscillator; filter; amplifier |
| Controls | Envelopes (ADSR); low-frequency oscillators |
| In use | By the mid-1950s |
| Typical filter | Low-pass, 12 or 24 dB per octave |

**Contents**

- 1 Principle
- 2 History
- 3 Oscillators and waveforms
- 4 Filters
  - 4.1 Filter types and slope
  - 4.2 Resonance
- 5 Amplifier and envelopes
- 6 Low-frequency oscillators
- 7 Sounds made this way
- 8 See also
- 9 References

## Principle

Subtractive synthesis begins with a sound that holds more than is needed and removes what is not wanted.[1][2] Miller Puckette describes it as using filters to shape the spectral envelope of a sound, the overall outline of its strength across frequencies. The spectral envelope of the result is the input's envelope multiplied by the filter's frequency response. The result often keeps qualities of the original sound, such as its pitch, roughness or noisiness.[3]

Jeffrey Hass of Indiana University's Jacobs School of Music notes that the name comes from this use of filters to remove frequency components from a complex sound. He adds that filters can also boost some frequencies, as a resonant peak near the cutoff does.[4]

## History

Puckette writes that subtractive synthesis was already widely used by the mid-1950s. It grew much further with the voltage-controlled filter (VCF), which became widely available in the mid-1960s with modular synthesizers. A VCF has two inputs, the sound to be filtered and a control signal that moves its cutoff or center frequency.[3]

The analog modular synthesizers of the 1960s and 1970s, such as those made by Moog, ARP and E-mu, offered the four basic types of filter, either as separate modules or combined in one multimode filter. Smaller instruments such as the Minimoog usually had only a low-pass filter. Digital versions later made all of these filter types cheap, precise and easy to combine.[4]

## Oscillators and waveforms

The oscillator makes the raw signal, and the harmonics in its wave set the basic tone of the sound. A sine wave has only the fundamental, so it sounds pure. A sawtooth wave has both odd and even harmonics and sounds bright, and Apple's documentation suggests it for strings, pads, basses and brass. A square wave has mostly odd harmonics and sounds hollow. A triangle wave also has odd harmonics, but they fall off faster than those of the square wave, so it sounds soft, like a flute.[1]

Pulse width modulation, a change in the width of a square or pulse wave over time, makes the sound more nasal.[1] Noise is another source. White noise has all frequencies at equal strength, while pink and red noise weaken toward high frequencies. Noise is useful for percussion and for sounds such as wind and surf.[1] Basic synthesizers usually mix two oscillators, and sometimes one or three.[2]

## Filters

### Filter types and slope

A low-pass filter removes high frequencies and passes low ones, and a high-pass filter does the opposite. A band-pass filter passes a band of frequencies and weakens those on each side, and a notch filter, also called a band-reject filter, removes a band around a center frequency.[4] The low-pass filter is the type most used with resonance on synthesizers.[2]

The cutoff frequency is the point at which a component has lost about half its power, a drop of 3 decibels (dB), or about 0.707 of its first amplitude. Beyond the cutoff the filter does not remove sound at once but weakens it gradually, often by 12 or 24 dB for each octave. Each pole, a basic stage of the filter, adds 6 dB per octave, so a two-pole filter gives 12 dB per octave and a four-pole filter gives 24. The ladder filter of Moog synthesizers is a four-pole design.[4] A steeper slope gives a sharper edge at the cutoff.[1]

### Resonance

Resonance, which some synthesizers label Emphasis or Q, raises the frequencies near the cutoff.[2] Higher resonance gives brighter and harsher tones.[1] At very high settings, the filter can start to oscillate by itself and produce a tone close to a sine wave. Paul Wiffen, writing in *Sound On Sound*, suggests that the cutoff control can then serve as a rough pitch control.[2]

## Amplifier and envelopes

The amplifier, often called a voltage-controlled amplifier (VCA), sets the level of the sound, and it normally has its own envelope.[2] An envelope generator gives a shape over time in four stages, known as ADSR. Attack is the time to rise from silence to the full level. Decay is the time to fall from that peak to the sustain level. Sustain is the level that holds while the key stays down, and release is the time to fade to silence after the key is let go.[1]

An envelope can also move the filter's cutoff, the pitch or other settings.[1][2] Puckette describes a common use in which one ADSR envelope controls both the level and the frequency of a resonant filter. The louder part of each note then sounds brighter than the quieter parts, much as the tone of string and brass instruments changes during a note.[3]

## Low-frequency oscillators

A low-frequency oscillator is a modulation source, too slow to be heard as a sound of its own.[1] It makes a regular, repeating change. On pitch it gives vibrato, on level it gives tremolo, and on the filter's cutoff it gives a wah-wah effect or a slow movement of the tone.[2] Its rate sets how fast it cycles. A triangle wave suits filter sweeps and siren-like changes in pitch, while a square wave switches quickly between two values.[1] Hass notes that in classic synthesis an envelope generator or an LFO usually moves the filter's cutoff, which gives the sound a tone that changes over time.[4]

## Sounds made this way

The speed of the filter envelope's attack does much to suggest an instrument. Wiffen notes that a filter that opens at once matches the natural decay of a plucked sound, while a slower attack suggests a note that is bowed or blown.[2] Turning down the cutoff of a low-pass filter on a sawtooth makes it softer and less brassy.[1]

Other settings serve particular parts. Oscillator sync, which links one oscillator to another, gives a bass line a hard edge, and it can make a lead sound like a distorted electric guitar. Resonance can raise the higher harmonics of a bass so that it is still heard on systems that reproduce little bass. A band-pass filter, or a high-pass and a low-pass filter in series, with resonance close to self-oscillation, can make tones that sound like vowels.[2]

## See also

- [[Aliasing|Background/Aliasing]]
- [[FM synthesis|Background/FM synthesis]]
- [[Plucked strings|Background/Plucked strings]]
- [[Dynamics processing|Background/Dynamics processing]]
- [[Fitting a synthesizer to a sound|Background/Fitting a synthesizer to a sound]]

## References

1. ["How Subtractive Synthesizers Work"](https://help.apple.com/mainstage/mac/2.2/en/mainstage/logicproinstruments/chapter_A_section_3.html). *MainStage 2 Instruments, Apple*. Retrieved December 13, 2026.
2. Wiffen, Paul (August 1997). ["Synth School: Part 2"](https://www.soundonsound.com/techniques/synth-school-part-2). *Sound On Sound*. Retrieved December 13, 2026.
3. Puckette, Miller (2006). ["Subtractive synthesis"](https://msp.ucsd.edu/techniques/latest/book-html/node152.html). *University of California, San Diego*. Retrieved December 13, 2026.
4. Hass, Jeffrey. ["Synthesis Chapter Four: Filters"](https://cmtext.com/synthesis/chapter4_filters.php). *Introduction to Computer Music*. Indiana University. Retrieved December 13, 2026.
