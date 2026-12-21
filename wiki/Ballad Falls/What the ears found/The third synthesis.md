# The third synthesis

**The third synthesis** (item 135, December 2026) ranks the sound ideas of 19 album cards made on moose (piles 10 and 11) and sketches the best three for Mikey's ears. It is part of [[What the ears found|Ballad Falls/What the ears found]]. The rounds before it are on [[The sketch rounds|Ballad Falls/What the ears found/The sketch rounds]]. Batch two's 12 albums have no cards yet. They get a second, smaller synthesis later.

## The ranking

The rank counts records, not tracks. An idea counts on a track only when a second measurement on the separated stems agrees with the card. The tool is `tools/ears/leads.py` in the balladfalls repo.

| Rank | Idea | Records | The records do | The app does |
| --- | --- | --- | --- | --- |
| 1 | **openFifths**: chords with no third | 11 of 19 (16 tracks) | 25% to 98% of the chord time has no third | 7% of chord time; 40 of 398 loops reach 25%, and 10 are mostly open |
| 2 | **swellBass**: bass notes that breathe in | 7 of 19 (12 tracks) | half the notes take 212 to 600 ms to rise | 6 to 15 ms, except the `fifths` voice (up to 400 ms) |
| 3 | **chordPulse**: the chord layer pulses in time | 6 of 19 (8 tracks) | one steady pulse, 1, 2 or 4 to a beat, 11% to 69% deep | no block does it |

All three wait for Mikey's ears. None is in the app. The clips and what they measured are under [The sketches](#the-sketches).

### 1. openFifths

A chord of root, fifth and octave is neither major nor minor. It sounds open and calm, and a melody over it can go either way.

| Track | Record | Chord time with no third |
| --- | --- | --- |
| *Neuschnee* | [[Neu! 2|Ballad Falls/What the ears found/Card - Neu! 2]] | 98% |
| *Sonnenschein* | [[Musik von Harmonia|Ballad Falls/What the ears found/Card - Musik von Harmonia]] | 94% |
| *Angel Garden* | [[Yililok|Ballad Falls/What the ears found/Card - Yililok]] | 83% |
| *Virgin Ice* | [[Trans-Millenia Music|Ballad Falls/What the ears found/Card - Trans-Millenia Music]] | 73% |
| *Aries* | [[Inter-Dimensional Music|Ballad Falls/What the ears found/Card - Inter-Dimensional Music]] | 65% |
| *A Clearing* | [[On Land|Ballad Falls/What the ears found/Card - On Land]] | 64% |
| *Teil 3* | [[Blau|Ballad Falls/What the ears found/Card - Blau (Monoton)]] | 58% |
| *Together* | [[Ghosts V|Ballad Falls/What the ears found/Card - Ghosts V]] | 44% |
| *Dem Wanderer* | [[Sowiesoso|Ballad Falls/What the ears found/Card - Sowiesoso]] | 42% |

*Ahoi* and *Hausmusik* (Harmonia), *Apart* and *Letting Go While Holding On* (Ghosts V), *Halwa* (Sowiesoso), *Flow* ([[Inner Song|Ballad Falls/What the ears found/Card - Inner Song]]) and *first period* ([[lust|Ballad Falls/What the ears found/Card - lust]]) follow with 25% to 38%.

**The cards say more than is true.** The chord tool labels a chord "5", "sus2" or "sus4" when its third is soft. On *Es war einmal* it calls 88% of the time open, and the third is really gone in 4%. A chord counts here only when both thirds are 12 dB or more under the root.

The app stacks thirds on every chord. Only thaw's quartal chords differ. The app's figure comes from the notes and the records' from the audio, so the two are close in meaning but not the same count.

### 2. swellBass

The bass note rises over a third of a second or more, like a bowed string or a slow synth. There is no strike.

| Track | Record | Half the notes rise in | Notes read |
| --- | --- | --- | --- |
| *Lantern Marsh* | [[On Land|Ballad Falls/What the ears found/Card - On Land]] | 600 ms or more | 41 |
| *Apart* | [[Ghosts V|Ballad Falls/What the ears found/Card - Ghosts V]] | 600 ms | 43 |
| *Together* | Ghosts V | 470 ms | 86 |
| *VVQ SSJ* | [[Make Me Know You Sweet|Ballad Falls/What the ears found/Card - Make Me Know You Sweet]] | 467 ms | 338 |
| *Tal Coat* | On Land | 410 ms | 52 |
| *Es war einmal* | [[Sowiesoso|Ballad Falls/What the ears found/Card - Sowiesoso]] | 375 ms | 190 |
| *Your Touch* | Ghosts V | 360 ms | 89 |
| *Out in the Open* | Ghosts V | 272 ms | 40 |
| *Ohrwurm* | [[Musik von Harmonia|Ballad Falls/What the ears found/Card - Musik von Harmonia]] | 235 ms | 103 |

*Vibration Fruits* (Yililok, 340 ms), *Flow* (Inner Song, 285 ms) and *With Faith* (Ghosts V, 212 ms) also read slow. The cards read 1.8 to 3.8 dB of ducking with the drums on those three. The recovery from a duck reads as a slow rise, so they are weaker evidence. The median over all 56 basses that could be read is 90 ms.

### 3. chordPulse

One level swing on the held chords, locked to the beat.

| Track | Record | Rate | Depth |
| --- | --- | --- | --- |
| *Largo* | [[Stack Music|Ballad Falls/What the ears found/Card - Stack Music]] | 5.96 Hz, 4 to a beat | 20% |
| *Es war einmal* | Sowiesoso | 3.91 Hz, 2 to a beat | 26% |
| *Zum Wohl* | Sowiesoso | 4.2 Hz, no sure tempo | 18% |
| *Q Loop* | [[BCD|Ballad Falls/What the ears found/Card - BCD (Basic Channel)]] | 8.2 Hz, 4 to a beat | 40% |
| *Batacuda79* | Blau | 7.23 Hz, 4 to a beat | 69% |

*Radiance I* (BCD), *Watussi* (Harmonia) and *Cassetto* (Neu! 2) pulse once every 0.37 to 0.43 s, 11% to 40% deep. Their tempo could be read at half its speed, so that pulse is 1 or 2 to a beat. *Q Loop* and *Batacuda79* also duck 8 to 12 dB with the kick, and *Largo* 4 dB, but the kick is slower than the pulse. The sketch follows the depth of *Largo*, *Es war einmal* and *Zum Wohl*.

## The sketches

Each idea was sketched on the core on 21 December 2026 and rendered on four loops of 45 seconds, with and without it. The clips are on moose, in `~/Music/Ballad Falls clips/ears 135 sketches 2026-12-21/`, at -18 LUFS. "The change in the mix" is the loudness of the difference between the two versions, against the loop. Nearer to 0 is easier to hear.

| Sketch | What it does | On its own layer | The change in the mix | Other layers |
| --- | --- | --- | --- | --- |
| openFifths | the chords play root, fifth and octave; the tune keeps its notes | level within 1.2 LU | -4.5 to -13 LU | none moves |
| swellBass | a bass note of half a second or more rises over up to 0.36 s | median rise from 30 ms to 275 to 300 ms; 0.8 to 1.2 LU quieter | -7 to -10 LU | the chords' dip under the bass moves a little (-40 dB or less) |
| chordPulse | the chord layer swings, loudest on the beat, 2 or 4 to a beat | on the beat within 3 ms; level within 0.5 LU | -17 to -21 LU | none moves |

The sketches add no notes. With them off, the build plays the app's sound bit for bit (three loops).

- **openFifths:** the first try opened the chord in the plan too, and the tune changed with it. The clips open only the chords that sound.
- **chordPulse:** at the 20% depth of *Largo* the change was 25 to 32 LU under the mix, too faint to judge. The clips use the depth of *Q Loop* (40%) and loops with exposed pads.

**If Mikey approves one,** today's sound stays as one option, and the idea is one more option of a [[seeded|Background/Seeded randomness]] choice for each loop. The vibes below are a first guess, for Mikey's ears.

| Sketch | Toward | Away | The wholesome part |
| --- | --- | --- | --- |
| openFifths | peaceful, meditative, misty | jazzy, joyful, heartwarming | open air and calm, with the tune free to be warm |
| swellBass | dreamy, floating, restful | bouncy, groovy, plucky | a slow breath under the loop |
| chordPulse | hypnotic, pulsing, cruising | hushed, restful | a gentle motor, never a hard chop |

## Dropped, and why

| Idea on the cards | Why it is dropped |
| --- | --- |
| A kick or hat just before the beat | The meter tool said so. The drum stems do not show it |
| Odd phrase lengths | Two records only: *Sunshine Recorder* ([[Geogaddi|Ballad Falls/What the ears found/Card - Geogaddi]], 20 beats) and *They Won't See Me* and *Black Sea* ([[Cupid's Head|Ballad Falls/What the ears found/Card - Cupid's Head]], 3-beat cycles over a kick in four). On the waiting list |
| Sounds that pan every 4 seconds | No clear period in the stems, and Mikey did not like moving stereo |
| Echoes on the drums | 23 of 31 sit on the beat or a simple share of it. They are the rhythm, not an echo |
| Lower pads | The app already reaches the same notes |
| Slow pads | The app's pads already rise over up to 0.9 s |
| Very wide, out-of-phase pads | They fail the mono fold ([[Stereo, measured|Ballad Falls/What the ears found/Stereo, measured]]) |
| Night insects | One record (*On Land*) |

**A tuning note, not a sketch:** 17 tracks on 8 records hold one chord for 70% or more of the time. The app has this already (`longChords`, "the whole loop"), so the question is only how often it is drawn.

## What the numbers cannot say

- Demucs made the stems. A sound that it puts in the wrong stem moves a reading. A stem that the check calls void was left out.
- A steady third-less drone and a true open chord look the same here.
- The counts are small: 19 records, all from two of Mikey's piles.
