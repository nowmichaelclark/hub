# The third synthesis

**The third synthesis** (item 135, December 2026) ranks the sound ideas of 19 album cards made on moose (piles 10 and 11) and sketches the best three for Mikey's ears. It is part of [[What the ears found|Ballad Falls/What the ears found]]. The rounds before it are on [[The sketch rounds|Ballad Falls/What the ears found/The sketch rounds]]. Batch two's 12 albums got a second, smaller synthesis the same day (item 135b): [Batch two](#batch-two). Nine more albums followed on 24 December (item 145a): [Piles 14 and 15](#piles-14-and-15).

## The ranking

The rank counts records, not tracks. An idea counts on a track only when a second measurement on the separated stems agrees with the card. The tool is `tools/ears/leads.py` in the balladfalls repo.

| Rank | Idea | Records | The records do | The app does |
| --- | --- | --- | --- | --- |
| 1 | **openFifths**: chords with no third | 11 of 19 (16 tracks) | 25% to 98% of the chord time has no third | 7% of chord time; 40 of 398 loops reach 25%, and 10 are mostly open |
| 2 | **swellBass**: bass notes that breathe in | 7 of 19 (12 tracks) | half the notes take 212 to 600 ms to rise | 6 to 15 ms, except the `fifths` voice (up to 400 ms) |
| 3 | **chordPulse**: the chord layer pulses in time | 6 of 19 (8 tracks) | one steady pulse, 1, 2 or 4 to a beat, 11% to 69% deep | no block does it |

Mikey heard them on 21 December 2026 and said yes to the first two ([Mikey's answers](#mikeys-answers)). None is in the app yet. The clips and what they measured are under [The sketches](#the-sketches).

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

**An approved idea** is one more option of a [[seeded|Background/Seeded randomness]] choice for each loop, and today's sound stays as one option. The vibes below are a first guess. Mikey named none.

| Sketch | Toward | Away | The wholesome part |
| --- | --- | --- | --- |
| openFifths | peaceful, meditative, misty | jazzy, joyful, heartwarming | open air and calm, with the tune free to be warm |
| swellBass | dreamy, floating, restful | bouncy, groovy, plucky | a slow breath under the loop |
| chordPulse | hypnotic, pulsing, cruising | hushed, restful | a gentle motor, never a hard chop |

## Mikey's answers

Mikey heard all four sketches on 21 December 2026.

| Sketch | Answer | In his words |
| --- | --- | --- |
| openFifths | yes | "I like it both ways." Open and full chords can both exist, perhaps in one loop if it is long enough, and the moods can lean on them |
| swellBass | yes | the same answer as openFifths |
| chordPulse | no, slow or fast | "too busy or muddy" on most loops. It could maybe work on a minimal track where the pulse is the focus |
| highPedal | no, for now | "almost nice" when held, but it "takes too much of the center stage". It could work "super sparingly", or for a bit in the middle or at the end |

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

## Batch two

Item 135b (21 December 2026) read the 12 cards of batch two: [[Incunabula|Ballad Falls/What the ears found/Card - Incunabula]], [[Biokinetics|Ballad Falls/What the ears found/Card - Biokinetics]], [[Galaxy Garden|Ballad Falls/What the ears found/Card - Galaxy Garden]], [[R Plus Seven|Ballad Falls/What the ears found/Card - R Plus Seven]], [[Expert Knob Twiddlers|Ballad Falls/What the ears found/Card - Expert Knob Twiddlers]], [[Amber|Ballad Falls/What the ears found/Card - Amber]], [[Blank Banshee 0|Ballad Falls/What the ears found/Card - Blank Banshee 0]], [[Engravings|Ballad Falls/What the ears found/Card - Engravings]], [[Fashion Week|Ballad Falls/What the ears found/Card - Fashion Week]], [[Frequencies|Ballad Falls/What the ears found/Card - Frequencies]], [[From Here We Go Sublime|Ballad Falls/What the ears found/Card - From Here We Go Sublime]] and [[Thousand Knives|Ballad Falls/What the ears found/Card - Thousand Knives]]. The deep pass has 48 tracks on them. The numbers that the stem check calls void were left out.

### What it says about the first three ideas

The thresholds are the ones of the first 19 records.

| Idea | Batch two | All 31 records | Verdict |
| --- | --- | --- | --- |
| openFifths | 5 of 12 records: track 8 of *Blank Banshee 0* (94% of the chord time has no third), *Eggshell* (42%), *Problem Areas* (42%), *Stands Tidal Waves* (32%), *Nil* (30%) | 16 | supported |
| swellBass | 1 of 12: *Lying in the Reeds* (half the notes rise in 255 ms or more), and the kick ducks that bass by 2.4 dB, which also reads as a slow rise | 8 | weaker: the slow basses are an ambient habit, and batch two is mostly beat music |
| chordPulse | 1 of 12 for sure: *Shut down-Depression* (*Blank Banshee 0*), 2.44 Hz, 2 to a beat, 35% deep, no drums. *Upright Kangar* and *Port Gentil* pulse too, but the kick ducks their chords by 4 to 6 dB, so the pulse may be the duck | 7, and 2 in doubt | a little support for the slow kind |

### The new idea: highPedal

A **pedal** is one note held while the chords move. The app has one in the bass (`pedalBass`). The records do it at the top: one high note stays while the chords change under it. Each chord gives the note a new meaning, and the note ties the chords together.

| | The records | The app |
| --- | --- | --- |
| Tracks where a high note stays over half or more of the chord changes | 49 of 103 | 3 of 15 loops |
| Records with such a track | 24 of 28 (batch two: 9 of 11) | |
| The middle track | 40% of the changes in the first 19 records, 54% in batch two | 0% |

| Track | Record | Chord changes under a held note | Longest run | The note |
| --- | --- | --- | --- | --- |
| *Stands Tidal Waves* | [[Galaxy Garden|Ballad Falls/What the ears found/Card - Galaxy Garden]] | 100% | 22 changes | F4 |
| *Sun Ice* | [[From Here We Go Sublime|Ballad Falls/What the ears found/Card - From Here We Go Sublime]] | 100% | 16 | G#4 |
| *The End of Asia* | [[Thousand Knives|Ballad Falls/What the ears found/Card - Thousand Knives]] | 98% | 28 | E5 |
| *We Are Back* | [[Frequencies|Ballad Falls/What the ears found/Card - Frequencies]] | 98% | 17 | B5 |
| *Runway N* | [[Fashion Week|Ballad Falls/What the ears found/Card - Fashion Week]] | 95% | 10 | A#5 |
| *Lying in the Reeds* | [[Galaxy Garden|Ballad Falls/What the ears found/Card - Galaxy Garden]] | 87% | 27 | C5 |
| *Gathering* | [[Engravings|Ballad Falls/What the ears found/Card - Engravings]] | 87% | 14 | G#4 |
| *Mr. Frosty* | [[Expert Knob Twiddlers|Ballad Falls/What the ears found/Card - Expert Knob Twiddlers]] | 84% | 12 | B4 |
| *Virgin Ice* | [[Trans-Millenia Music|Ballad Falls/What the ears found/Card - Trans-Millenia Music]] | 100% | 39 | B4 |
| *The Beach at Redpoint* | [[Geogaddi|Ballad Falls/What the ears found/Card - Geogaddi]] | 98% | 39 | F#5 |
| *Largo* | [[Stack Music|Ballad Falls/What the ears found/Card - Stack Music]] | 100% | 15 | F#4 |

On the 49 tracks the note is most often the key's fifth (10) or its tonic (8). It lies in octave 4 (25 tracks), 5 (15) or 6 (9), and it is about 9 dB under the whole chord layer.

**How it was read.** `tools/ears/leads.py held` in the balladfalls repo reads the middle 150 seconds of the "other" stem. A chord change counts when two pitch classes or more leave or enter. A note counts when it stays over four such changes in a row, and a harmonic of a lower held note does not count. The tool finds a held E5 over five moving test chords, and it finds none when a low A is held instead. The app was read the same way, on renders with no drums and no bass.

**The sketch.** The note is the key's fifth or its tonic, whichever is in the chords for longer, in the first octave over the chords' top note. A chord with a note a semitone from it goes without. There are two versions: the note is held, or it is struck softly every two beats. Mikey said no to it for now, and it is not in the app.

| Loop (corpus seed 20261009) | The note | Under the chord layer | Held note added to the mix | Struck note added | Chord changes under it, without and with |
| --- | --- | --- | --- | --- | --- |
| haven, 56 | F#5 | 11 dB | 12 LU under the mix | 16 LU | 0%, 93% |
| vapor, 4 | C#5 | 8 dB | 10 LU | 14 LU | 0%, 100% |
| grove, 47 | B4 | 10 dB | 15 LU | 17 LU | 0%, 100% |
| dust, 49 | D#5 | 11 dB | 17 LU | 20 LU | 0%, 100% |

The loudness of the mix moves by 0.4 LU at most. The drums, the bass, the tune and the texture stay bit for bit the same (checked on loops 47, 49, 56 and 154). With the sketch off, the four loops are bit for bit the app's. The tune, the bass and the texture never play a note a semitone from the held one in these loops.

These four loops were chosen because the chords play through them. In three others the note was too faint or mostly silent: in loop 184 the chords play in only 2 of 8 bars, and in loops 154 and 144 the note is 21 and 25 LU under the mix. So the app would need to pick the loops for it, or set its level against the mix.

### Dropped in batch two

| Idea | Why it is dropped |
| --- | --- |
| Chords that swell in backward | A loose measure found it on 15 tracks. It was the chords coming back up after each kick. A strict one, which finds the backward notes in a test signal, found one note each on two tracks |
| Notes that open and get brighter | 14 of the records' tracks do it for a quarter of their notes or more. So does 1 app loop of 16: the difference is too small to build on |
| Sliding bass | *Runway Y*, *Island of Woods* and track 8 of *Blank Banshee 0*. The app's bass glides already, in one profile, so it is a question of how often |
| Phrases of 5 bars | *Yulquen* ([[Amber|Ballad Falls/What the ears found/Card - Amber]]) repeats every 20 beats in the chords and in the bass, as *Sunshine Recorder* and *The Beach at Redpoint* do. Two records. It stays on the waiting list |
| 3-beat cycles over a kick in four | Batch two has no clear one. It stays on the waiting list |
| Echoes on the drums | 18 of 25 sit on the beat or a simple share of it, as before |

## Piles 14 and 15

Item 145a (24 December 2026) read the nine cards of piles 14 and 15: [[Trans Europa Express|Ballad Falls/What the ears found/Card - Trans Europa Express]], [[Clic|Ballad Falls/What the ears found/Card - Clic]], [[Überfällig|Ballad Falls/What the ears found/Card - Überfällig]], [[Selbstportrait II|Ballad Falls/What the ears found/Card - Selbstportrait II]], [[Blau|Ballad Falls/What the ears found/Card - Blau (Schnitzler)]], [[Days Have Gone By|Ballad Falls/What the ears found/Card - Days Have Gone By]], [[Daily Dance|Ballad Falls/What the ears found/Card - Daily Dance]], [[Studies for Player Piano|Ballad Falls/What the ears found/Card - Studies for Player Piano]] and [[Expect More From a Past Life|Ballad Falls/What the ears found/Card - Expect More From a Past Life]]. The deep pass has 47 tracks on them.

### What it says about the earlier ideas

| Idea | Piles 14 and 15 | All 40 records | Verdict |
| --- | --- | --- | --- |
| openFifths (in the app) | 5 of 9 records: *Spiegelsaal* (55% of the chord time has no third), *Propiedad prohibida* (51%), *We Would Be Building* (37%), *Wanderer* (31%), *My Shepherd Will Supply My Needs* (30%) and *Thronfolge* (27%) | 21 | supported |
| swellBass (in the app) | 2 of 9: *Blau* (four tracks, half the notes rise in 240 ms or more) and *Clic* (*I cancelli della memoria*, 285 ms) | 10 | still an ambient habit |
| highPedal (Mikey: no, for now) | 7 of 9 records have a track that holds a high note over half or more of its chord changes | | common, but his answer stands |

### The new idea: breathTempo

The whole band leans in and relaxes together, so the tempo is never quite still. The app's beat is a steady grid.

The tool is `tools/ears/breathe.py` in the balladfalls repo. It reads the local tempo of the whole mix. The low and the high half of the sound must drift together, or the track does not count.

| | Tracks read | Tracks that breathe |
| --- | --- | --- |
| Piles 14 and 15 | 47 | 4, on 3 records |
| Older albums on moose (piles 2, 4 and 10 to 12, up to five tracks a folder) | 249 | 5, on 3 records |
| The app | 16 loops | 0 |

| Track | Record | Tempo range |
| --- | --- | --- |
| *I cancelli della memoria* | [[Clic|Ballad Falls/What the ears found/Card - Clic]] | 11.6% |
| *Bonsai Terrace* | [[Trans-Millenia Music|Ballad Falls/What the ears found/Card - Trans-Millenia Music]] | 8.2% |
| *Jupiter* | [[Blau|Ballad Falls/What the ears found/Card - Blau (Schnitzler)]] | 5.5% |
| *Lila Engel* | [[Neu! 2|Ballad Falls/What the ears found/Card - Neu! 2]] | 3.8% |
| one track | *View From Above* (Kyle Jameson) | 3.6% |
| *Wild Space 4* | Blau | 3.1% |
| *Cassetto* | Neu! 2 | 2.7% |
| *Apricot Brandy II* | [[Überfällig|Ballad Falls/What the ears found/Card - Überfällig]] | 1.8% |
| *Super* | Neu! 2 | 1.6% |

**It is rare.** Of the 180 older tracks with a clear beat, 167 are steady to 1%. The tool makes no claim on music in free time, such as Fahey's guitar, so the count can be low.

**The sketch** leans the tempo over 8 bars and back, on every layer at once. The mean tempo stays the same. The 8 bars are a guess. On four loops the measured range is 3.2% to 3.8% (gentle) and 6.8% to 7.5% (deep). The loudness moves by 0.13 LU at most. With the sketch off, the four loops are bit for bit the app's. The clips are on moose, in `~/Music/Ballad Falls clips/ears 145a sketch 2026-12-24/`.

**Mikey's answer** (25 December 2026): he likes all three, the steady tempo, gentle and deep. So it joins the app as a weight beside the steady tempo (queue item 146), and no two breaths may be the same.

### Dropped in piles 14 and 15

| Idea | Why it is dropped |
| --- | --- |
| A bass that rocks between the root and the fifth | Only *Thronfolge* and *Flu* do it for more than 11% of their notes |
| Chords rolled slowly from low to high | The measure works on test chords. On records it cannot tell a roll from a tune over a chord |
| Echoes on the drums | Most sit near a simple share of the beat, as before |

## What the numbers cannot say

- Demucs made the stems. A sound that it puts in the wrong stem moves a reading. A stem that the check calls void was left out.
- A steady third-less drone and a true open chord look the same here.
- The counts are small: 31 records, all from three of Mikey's piles.
- For highPedal, the tool does not say if the note is held or struck again, and the key that the card names is often unsure, so the fifth and the tonic are a guess. The app's side is 15 loops.

## See also

- [[Measuring a record|Ballad Falls/What the ears found/Measuring a record]]
- [[The sketch rounds|Ballad Falls/What the ears found/The sketch rounds]]
- [[The sound and the words|Ballad Falls/Why it was decided/The sound and the words]]
- [[Audio feature extraction|Background/Audio feature extraction]]
