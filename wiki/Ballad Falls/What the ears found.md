# What the ears found

**The ears** are Claude sessions that listen by measuring. An ears session takes records Mikey loves and loops Ballad Falls renders, measures both the same way, and reports where they differ, each difference with a yardstick that a code session can test against. Mikey still decides whether anything sounds good. Between October and November 2026 the ears measured 32 of his albums against the app, then wrote 41 album cards, and their findings shaped most of the sound changes before 1.0. On 26 November 2026 Mikey folded the ears into Research sessions, which run the same tools and write their findings here.

## Who does what

- The **ears** measure records and renders, find the gaps, pick reference tracks, render before-and-after clips, and check changes by measurement.
- The **brain** turns their findings into queue items and puts them in order.
- The **hands** build the items, with the level, refusal and balance checks ([[Measures and checks|Ballad Falls/Measures and checks]]).

The ears do not build features in the app. The first ears session built its sketches into a preview of the app, and in the live preview some of the old sounds went missing, most likely because of the [[voice budget|Background/Voice budget]]. Since then the ears render offline clips and write recipes, and the hands build them.

## 32 albums against the app

The first two batches measured 32 albums (20, then 12) against the app at commit `3149af1`, when it still played through the JavaScript engine: 80 loops of 60 seconds and 24 of 150 seconds, with "let the loop wander" on. These were the differences, as medians per file:

| Difference | The records | The app | The yardstick |
| --- | --- | --- | --- |
| Stereo | all 32 albums stereo, side/mid about -8 to -9 dB | mono | side/mid -12 to -5 dB; bass and kick in the middle |
| Low end | drum tracks: 23 to 26% of energy at 60 to 120 Hz | drum loops: 59% | drum loops under about 35% |
| Upper presence | 3 to 7.5% of energy at 1 to 5 kHz | 0.2% | 1% or more in most loops |
| Harmonic rhythm | 2.4 to 4.3 chord changes a minute | about 17.5 | some loops under 2 a minute |
| Travel | something moves slowly over 2 to 5 minutes on all 32 | loops circle | a slow filter, echo or level move |
| Tails | notes fade about 1 to 2 dB a second | 4.5 to 8.8 dB a second | calm profiles toward 1 to 2 dB a second |
| Pauses | full stops are rare; the kick and bass drop out for about 3 s instead | full stops about once a minute | some full stops become floor drops |

Note density, repetition, pitch wobble and beat clarity were already in range. A tuning difference reported in the first batch was corrected in the second: only 8 of the 32 albums are clearly off A440, so it stayed optional.

The source table was the repo's `docs/EARS.md`, "What 32 albums say", readable at commit `72b13f0` and in the archived driftloom repository. How the stereo gap was closed is on [[Stereo, measured|Ballad Falls/What the ears found/Stereo, measured]]. How the mix compares with calm records in December 2026, and what to change first, is on [[The mix, reviewed|Ballad Falls/What the ears found/The mix, reviewed]].

## What came of it

The findings became items, and the items changed the app:

- **Stereo across the board, with a mono switch** (Mikey, 15 October 2026), now promise 9 of [[The core|Ballad Falls/The core]].
- **Ideas Mikey liked as clips** (10 October 2026): a rounder bass with harmonics that reads on a phone, soft high bells from the chord's notes, floor drops instead of full stops, a slow filter arc, dub chord stabs thrown into the echo, a soft drawbar organ under held chords, a noise wash, and chord lengths drawn per loop from a spread. Each was built in the core one at a time, with nothing lost.
- **The chapel organ** (16 October 2026): one organ a loop, mixed from four registrations, holding through passing chords and sitting outside the voice budget, because reserving room for it inside the budget refused other parts' notes.
- **Long chords**: chord changes a minute fell from 22.5 to 19.4 in the measured corpus, and one-chord loops rose from 11 to 31 of 400.

Two later batches synthesized the **album cards**, a short measured summary of each record ([[Measuring a record|Ballad Falls/What the ears found/Measuring a record]] tells how a card is made). Each round of sketches is on [[The sketch rounds|Ballad Falls/What the ears found/The sketch rounds]]. The second synthesis became **batch 6** (November 2026), built in the core in sessions 02 to 10: the far ends of the range, pitch, width, the kit, color, planing chords, a low bell and a soft twang. A slow wow on the chords alone (`padWow`, #369) and major sevenths sliding a step (`planingSevenths`, #397) are two of its sounds. [[The third synthesis|Ballad Falls/What the ears found/The third synthesis]] (December 2026) ranks the ideas of the 19 cards made on moose, and then of batch two's 12.

## Cards made on moose (items 131 to 134, December 2026)

Draft cards from `album.py` with Demucs on the GPU. Each is a draft: the **[JUDGMENT]** lines wait for ears. Piles 10 and 11 so far:

- [[Card - Sowiesoso|Ballad Falls/What the ears found/Card - Sowiesoso]]
- [[Card - BCD (Basic Channel)|Ballad Falls/What the ears found/Card - BCD (Basic Channel)]]
- [[Card - Geogaddi|Ballad Falls/What the ears found/Card - Geogaddi]]
- [[Card - On Land|Ballad Falls/What the ears found/Card - On Land]]
- [[Card - Narkopop|Ballad Falls/What the ears found/Card - Narkopop]] (a 71-minute piece: the card reads its middle 25 minutes)
- [[Card - Musik von Harmonia|Ballad Falls/What the ears found/Card - Musik von Harmonia]]
- [[Card - Inter-Dimensional Music|Ballad Falls/What the ears found/Card - Inter-Dimensional Music]]
- [[Card - Inner Song|Ballad Falls/What the ears found/Card - Inner Song]]
- [[Card - Stack Music|Ballad Falls/What the ears found/Card - Stack Music]]
- [[Card - Blau (Monoton)|Ballad Falls/What the ears found/Card - Blau (Monoton)]]
- [[Card - Neu! 2|Ballad Falls/What the ears found/Card - Neu! 2]] (drums and bass stems are near empty on two of three deep-pass tracks)
- [[Card - Ghosts V|Ballad Falls/What the ears found/Card - Ghosts V]]
- [[Card - Trans-Millenia Music|Ballad Falls/What the ears found/Card - Trans-Millenia Music]]
- [[Card - Make Me Know You Sweet|Ballad Falls/What the ears found/Card - Make Me Know You Sweet]]
- [[Card - lust|Ballad Falls/What the ears found/Card - lust]]
- [[Card - Private Parts|Ballad Falls/What the ears found/Card - Private Parts]] (Robert Ashley's spoken opera: the vocals stem holds 78% to 91% of the power and the bass stem is empty, so bass and beat numbers are void)
- [[Card - Cupid's Head|Ballad Falls/What the ears found/Card - Cupid's Head]]
- [[Card - Orbus Terrarum|Ballad Falls/What the ears found/Card - Orbus Terrarum]]
- [[Card - Yililok|Ballad Falls/What the ears found/Card - Yililok]] (the bass stem is near empty on one track and drums and bass are empty on another: no beat there, so meter numbers are void)
- [[Card - Incunabula|Ballad Falls/What the ears found/Card - Incunabula]] (deep pass on 3 of 11 tracks; the bass stem is thin on *Eggshell*)
- [[Card - Biokinetics|Ballad Falls/What the ears found/Card - Biokinetics]] (dub techno with a near-empty bass or other stem on 5 of 8 tracks, so bass and chord numbers are void there)
- [[Card - Galaxy Garden|Ballad Falls/What the ears found/Card - Galaxy Garden]] (deep pass on 4 of 12 tracks; no stem check flags a void stem)
- [[Card - R Plus Seven|Ballad Falls/What the ears found/Card - R Plus Seven]] (deep pass on 3 of 10 tracks; no stem check flags a void stem)
- [[Card - Expert Knob Twiddlers|Ballad Falls/What the ears found/Card - Expert Knob Twiddlers]] (the bass stem is near empty on one deep-pass track: bass numbers void there; two track names are cut short in the files)
- [[Card - Amber|Ballad Falls/What the ears found/Card - Amber]] (deep pass on 3 of 11 tracks)
- [[Card - Blank Banshee 0|Ballad Falls/What the ears found/Card - Blank Banshee 0]] (the bass stem is near empty on one deep-pass track: bass numbers void there)
- [[Card - Engravings|Ballad Falls/What the ears found/Card - Engravings]] (the bass stem is thin on one deep-pass track: bass numbers are guesses there)
- [[Card - Fashion Week|Ballad Falls/What the ears found/Card - Fashion Week]] (the bass stem is near empty on one deep-pass track: bass numbers void there; the file names carry a long artist and album prefix)
- [[Card - Frequencies|Ballad Falls/What the ears found/Card - Frequencies]] (the other stem is near empty on two deep-pass tracks: top line and chord numbers void or guesses there; the artist is from memory, [unverified])
- [[Card - From Here We Go Sublime|Ballad Falls/What the ears found/Card - From Here We Go Sublime]] (the bass stem is near empty on the first deep-pass track: bass numbers void there; the file names carry a number and artist prefix)
- [[Card - Thousand Knives|Ballad Falls/What the ears found/Card - Thousand Knives]] (one deep-pass track has empty drums and bass stems: no beat, meter and on-beat numbers void there; the year is from memory, [unverified])

## Pile 14, the kosmische circle (item 144, 2026-12-24)

Five albums, 39 tracks. The per-track numbers are rows of batch 3 in the repo's `tools/ears/data.csv`. No track is a probable twin of another (`twins.py`, within the pile and against the earlier Harmonia rows).

- [[Card - Trans Europa Express|Ballad Falls/What the ears found/Card - Trans Europa Express]] (the bass stem is thin or near empty on four tracks, and drums and bass are empty on the last two: bass or beat numbers are void or guesses there)
- [[Card - Clic|Ballad Falls/What the ears found/Card - Clic]] (drums and bass are empty on three of seven tracks: no beat there)
- [[Card - Überfällig|Ballad Falls/What the ears found/Card - Überfällig]] (the bass stem is thin or near empty on all four tracks: bass numbers are void or guesses)
- [[Card - Selbstportrait II|Ballad Falls/What the ears found/Card - Selbstportrait II]] (deep pass on 3 of 12 tracks; 10 of the 12 tracks are mono or close to it, side/mid -60 dB or less)
- [[Card - Blau (Schnitzler)|Ballad Falls/What the ears found/Card - Blau (Schnitzler)]] (five of eight tracks have more side than mid, side/mid 1 to 10 dB; drums and bass are empty on *Wild Space 2*)

## Pile 15, strings, keys and hands (item 144, 2026-12-24)

Four albums, 51 tracks. The per-track numbers are rows of batch 3 in the repo's `tools/ears/data.csv`. No track is a probable twin of another (`twins.py`, within the pile and against the earlier rows).

- [[Card - Days Have Gone By|Ballad Falls/What the ears found/Card - Days Have Gone By]] (mono or close to it, side/mid -48 to -57 dB; deep pass on 3 of 11 tracks, two with no drums or bass; on *A Raga Called Pat - Pt 2* the vocals stem holds 41% of the power, so its stem numbers are guesses)
- [[Card - Daily Dance|Ballad Falls/What the ears found/Card - Daily Dance]] (the bass stem is near empty or thin on four of seven tracks: bass numbers are void or guesses there)
- [[Card - Studies for Player Piano|Ballad Falls/What the ears found/Card - Studies for Player Piano]] (deep pass on 4 of 23 tracks; the player piano sits in one stem, so there are no drum or bass numbers to use)
- [[Card - Expect More From a Past Life|Ballad Falls/What the ears found/Card - Expect More From a Past Life]] (deep pass on 3 of 10 tracks; the bass stem is near empty on two of them: bass numbers void there)

## Lessons the ears kept

- **Measure the record and the render the same way.** A difference counts only when both sides went through the same tool.
- **Give each difference a yardstick.** "Drum loops under about 35% at 60 to 120 Hz" can be tested in CI; "too boomy" cannot.
- **Check what the sketch costs the rest of the loop.** The tune round of 15 October checked every sketch on per-layer stems: no sketch refused a note of its own or another part's, and every layer's level stayed the same.
- **Keep the raw data.** Mikey asked on 18 October 2026 that the per-track measurements be kept beside the cards. They stay in the repo's history and in the archived driftloom repository.

Background: Wanted articles D43 to D46 ([[Wanted articles|Background/Wanted articles]]) cover [[loudness perception|Background/Loudness perception]], music and emotion, audio feature extraction and [[listening tests|Background/Listening tests]].
