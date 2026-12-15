# MIDI

---

In music technology, **MIDI** (Musical Instrument Digital Interface) is a standard way for electronic instruments, computers and other devices to send each other performance data: which note starts or stops, which sound to use and how a control moves. MIDI carries instructions, not audio, so the receiving device makes the sound. The standard grew out of a 1981 proposal by Dave Smith of Sequential Circuits and was shaped with Roland's Ikutaro Kakehashi and other makers. Its first public showing, at the Winter NAMM show of 1983, linked a Sequential Prophet-600 to a Roland synthesizer.

A MIDI 1.0 message is a status byte, which names the kind of message and one of 16 channels, followed by data bytes that each carry a value from 0 to 127. Later standards built on this base. General MIDI (1991) fixed a common list of 128 instrument sounds and put percussion on channel 10. The Standard MIDI File (1988) stores timed messages in tracks, so that sequences can move between programs. MIDI 2.0, adopted in 2020, adds higher resolution and two-way negotiation while keeping MIDI 1.0 devices working.

| **MIDI** | |
|---|---|
| Field | Music technology; electronic instruments |
| Proposed | 1981, as the Universal Synthesizer Interface |
| First public demonstration | Winter NAMM 1983 |
| Channels | 16 |
| Data values | 0 to 127 (seven bits) |
| Kept by | The MIDI Association (MIDI Manufacturers Association) |
| Related standards | General MIDI (1991); Standard MIDI Files (1988); MIDI 2.0 (2020) |

**Contents**

- 1 History
- 2 Messages
  - 2.1 Notes and channels
  - 2.2 Controllers and other channel messages
  - 2.3 System messages
- 3 General MIDI
- 4 Standard MIDI Files
- 5 MIDI 2.0
- 6 See also
- 7 References

## History

Dave Smith designed the Sequential Circuits Prophet 5 in 1978, one of the earliest instruments with a microprocessor.[1] Instruments from different makers still could not be connected to each other, so Smith arranged a meeting with the keyboard makers Roland, Yamaha, Korg and Kawai to agree on a shared standard. The group intended to give the standard away rather than charge for it.[1]

At the Audio Engineering Society (AES) convention of 1981, Smith presented a paper on a "Universal Synthesizer Interface" (USI). It proposed a common protocol for starting and stopping notes on instruments from different makers. Smith had based the idea on meetings with Tom Oberheim.[2] Craig Anderton describes the result as developed jointly with other companies, with Kakehashi as its main driving force from Roland.[3]

MIDI was first shown in public at the Winter NAMM (National Association of Music Merchants) show of 1983, where a Sequential Circuits Prophet-600 was connected to a Roland JP-6.[2] Anderton writes that the two keyboards talked over a small cable with five pins.[3] Smith and Kakehashi later received a Technical Grammy for their work, as NPR reported in May 2013.[1] The MIDI Manufacturers Association looks after the specification and does business as The MIDI Association.[3]

## Messages

### Notes and channels

MIDI 1.0 sends its information as bytes of two kinds. A status byte has its highest bit set to one and says what kind of message follows. A data byte has its highest bit set to zero, which leaves seven bits for a value from 0 to 127. In a channel message, the lower four bits of the status byte select one of 16 channels, numbered 1 to 16, so that one cable can address several instruments or sounds.[4]

A Note On message is sent when a key goes down, and a Note Off message when it is released. Each carries two data bytes, the key number and a velocity value.[4]

### Controllers and other channel messages

A Control Change message carries a controller number and a value from 0 to 127. It moves things such as wheels, pedals and knobs. Controller numbers 120 to 127 are set aside for channel mode messages.[4] A Program Change message selects a different patch, which is a stored sound on the receiving instrument.[4]

Two messages report pressure on keys that are already held down. Polyphonic key pressure, also called aftertouch, is sent for each key, and channel pressure sends one value, the greatest pressure among all held keys. Pitch bend uses finer steps: it joins two data bytes into a 14-bit value, and the middle value, 2000 in hexadecimal, means no change of pitch.[4]

### System messages

System messages are not tied to a channel. A System Exclusive message lets a manufacturer define messages of its own. It starts with a manufacturer identifier of one or three bytes and ends with an End of Exclusive byte.[4]

Other system messages keep devices in time with each other. When synchronization is needed, the Timing Clock message is sent 24 times for each quarter note, and the Start and Stop messages start and stop the current sequence.[4]

## General MIDI

General MIDI (GM), adopted in 1991 by the MIDI Manufacturers Association and the Japan MIDI Standards Committee (JMSC), fixed a common list of 128 programs. Instruments usually number them 1 to 128, while the Program Change data byte that selects them runs from 0 to 127.[5]

General MIDI puts percussion on channel 10. A compliant device must respond on all 16 channels and play at least 24 voices at once.[5] General MIDI Level 2 (GM2), adopted in 1999, uses Bank Select messages to reach 256 instrument sounds and requires 32 voices. Roland's GS format, first seen in instruments such as the SC-55 of 1991, and Yamaha's XG format of 1994 each extend General MIDI with sounds and controls of their own.[5]

## Standard MIDI Files

The MIDI Manufacturers Association adopted the Standard MIDI File (SMF) format in 1988.[5] A file begins with a header chunk, marked by the four characters `MThd`, whose length is always six bytes. The header gives the file's format, the number of track chunks that follow, and the division, the unit of time for the whole file. Numbers longer than one byte are stored with the most significant byte first.[6]

There are three formats. Format 0 holds one track, in which each event keeps its MIDI channel. Format 1 holds several tracks, and Format 2 holds independent patterns, each with its own tempo and time signature. Programs rarely support Format 2.[5] Each track chunk starts with the characters `MTrk` and a four-byte length, followed by its events.[6]

Every event in a track is preceded by a delta time, the number of time units since the previous event. A positive division gives these units as ticks per beat, such as 96. A negative division selects timecode units that follow SMPTE instead.[6] A delta time is stored as a variable-length number: each byte uses its lower seven bits for the value, and its top bit is set on every byte except the last. For example, the bytes `82 80 00` in hexadecimal stand for 32,768.[6] A delta time takes one to four bytes.[5]

Ticks measure musical time, so the length of a tick in seconds depends on the tempo. Tempo changes are stored as meta events, which also hold track and instrument names.[5] A meta event starts with the byte `FF`, then its type, a variable-length size and its data. Type `51` in hexadecimal sets the tempo, type `58` the time signature, and type `2F` marks the end of a track.[6]

## MIDI 2.0

Anderton noted in 2015 that the MIDI specification had officially stayed at version 1.0.[3] By March 2020, the MIDI Manufacturers Association had adopted the core specifications of MIDI 2.0, as Nick Rothwell reported in *Sound On Sound*. He points out that MIDI 1.0 forces any 8-bit data into seven-bit values.[7]

MIDI 2.0 sends messages in Universal MIDI Packets, whose sizes are multiples of 32 bits. A channel message can fit in 32 bits, while high-resolution notes and controls use 64-bit packets. Velocity has 65,536 steps, the equivalent of 16 bits. There are 32,768 controllers, each with 32-bit resolution, and each note can be tuned in steps of 1/512 of a semitone.[7]

Two devices agree to use MIDI 2.0 through MIDI Capability Inquiry (MIDI-CI), which uses MIDI 1.0 System Exclusive messages and so needs a connection in both directions, such as USB. If both devices support MIDI 2.0, they move to it. Otherwise they keep using MIDI 1.0, and a MIDI 1.0 device can read MIDI 2.0 data only after a conversion that may lose resolution.[7] Profiles let a device state that it follows a standard role, such as a piano or an organ, and Property Exchange lets devices share parameters, preset names and settings.[7]

## See also

- [[Sample-accurate scheduling|Background/Sample-accurate scheduling]]
- [[FM synthesis|Background/FM synthesis]]
- [[Voice budget|Background/Voice budget]]
- [[Web Audio API|Background/Web Audio API]]

## References

1. ["The MIDI Revolution: Synthesizing Music For The Masses"](https://www.npr.org/sections/therecord/2013/05/12/182874125/the-midi-revolution-synthesizing-music-for-the-masses). *NPR*. May 12, 2013. Retrieved December 13, 2026.
2. ["1983 Dave Smith, Sequential Circuits MIDI Specification"](https://www.mixonline.com/technology/1983-dave-smith-sequential-circuits-midi-specification-383642). *Mix*. September 1, 2006. Retrieved December 13, 2026.
3. Anderton, Craig (November 1, 2015). ["Craig Anderton's Brief History Of MIDI"](https://midi.org/craig-andertons-brief-history-of-midi). *The MIDI Association*. Retrieved December 13, 2026.
4. ["Summary of MIDI 1.0 Messages"](https://midi.org/summary-of-midi-1-0-messages). *The MIDI Association*. Retrieved December 13, 2026.
5. Hass, Jeffrey. ["MIDI Chapter Three: Non-code MIDI Extensions"](https://cmtext.com/MIDI/chapter3_non-code_MIDI_extensions.php). *Introduction to Computer Music*. Indiana University. Retrieved December 13, 2026.
6. ["Standard MIDI File Structure"](https://ccrma.stanford.edu/~craig/14q/midifile/MidiFileFormat.html). *CCRMA, Stanford University*. Retrieved December 13, 2026.
7. Rothwell, Nick (March 2020). ["Introducing MIDI 2.0"](https://www.soundonsound.com/music-business/introducing-midi-20). *Sound On Sound*. Retrieved December 13, 2026.
