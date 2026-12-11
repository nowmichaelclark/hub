# The mix, reviewed

**The mix, reviewed** is a review of how Ballad Falls mixes a loop, made on 5 December 2026. It measured 64 corpus loops with a new tool and set them beside Mikey's own calm records and one published study. It asked one question: why do some loops sound muddy, and where do the clicks that Mikey heard on his phone come from? It is part of [[What the ears found|Ballad Falls/What the ears found]].

Mikey heard some loops as muddy, and a click "like an old, weak speaker" on some notes. His phone and the app were already ruled out: no clipping, no [[underruns|Background/Real-time audio programming]], and Mono audio changed the level by under 0.6 dB. Two fixes had been chosen before this review: smooth the bus [[compressor|Background/Dynamics processing]]'s gain, then dip the chords a little where the melody sits in their range. The review changes the order of the work. The click comes from the [[FM|Background/FM synthesis]] voice, not the compressor. The muddiness comes from how loud the low end is against the mids, and the layers make it before the master chain does anything. Its fixes were built and judged by 6 December 2026: the FM attack and the chords' dip shipped, the reverb shipped in part, and the low shelf did not ship ("What came of it", below).

## How a loop is mixed

On 5 December 2026 every loop went through one fixed chain in the core, as this table shows. The mix is `core/src/mix.rs` and the master chain is `core/src/master.rs`. Both are ports of the old JavaScript synth's [[Web Audio|Background/Web Audio API]] graph, node for node.

| Stage | What it does | Settings | What a mixing engineer would note |
| --- | --- | --- | --- |
| Channels | Five layers (melody, chords, bass, texture, drums) and the wash, each through one fixed gain | gains 0.58, 0.44, 0.62, 0.5, 0.82 | No EQ on any layer, and no high-pass on the layers that are not bass. Nothing keeps two layers in one register apart. |
| Sends | Each layer sends to the reverb and the echo | reverb 0.05 (bass) to 0.6 (texture, wash); echo 0 to 0.25 | Fixed per layer, not per sound |
| Duck | In loops that draw it, each kick ducks every other layer for 0.24 s | a step down, then a linear ramp back | The step is in one frame |
| Reverb (mid) | Six parallel combs, 30 to 58 ms, each with a lowpass and a gain in its loop; a 20 ms pre-delay | feedback 0.66 to 0.74, lowpass 1.4 to 4 kHz, both from the loop's "space" | No allpass diffusion in the mid: a sparse, periodic tail. The lowpass's Q (1 dB) makes each loop ring longest just under its corner. |
| Reverb (side) | The same combs, through four allpasses (5 to 23 ms), above a cutoff | stereo only | Diffuse, unlike the mid |
| Echo | One delay with a 2 kHz lowpass in its loop | a number of beats at the loop's tempo, feedback 0.34 | Fine for the style |
| Tape wobble | A 14 ms delay moved by two LFOs | wow 0.32 Hz, flutter 6.3 Hz, depth from "wobble" | Adds 14 ms of latency |
| Saturator | `tanh`, 2x oversampled on full quality | drive 0.55 to 1.8 from "warmth" | Gentle at these levels |
| Tone | A lowpass with Q 0.6 dB | 2.6 to 11.6 kHz from "warmth"; a second lowpass for loops that draw the arc | One fixed shape for every loop: about +1.7 dB just under the corner, then 12 dB an octave down |
| High-pass | 38 Hz, Q 1 dB | fixed | About +1.5 dB at 40 to 63 Hz |
| Bus compressor | Chromium's `DynamicsCompressorNode` | -10 dB threshold, 10 dB knee, 3:1, 6 ms attack, 0.25 s release, 6 ms lookahead | Peak detection; makeup gain on everything |
| Level, trim | The profile's level, then each loop's one fixed trim (item 124b, [[Loudness and level|Ballad Falls/Loudness and level]]) | to one loudness | |
| Width ceiling | Turns the side down where it gets wider than its target | stereo only | |
| Limiter | True peak held at -1 dBTP | 6 ms lookahead | |

The chain treats every loop alike. A loop's "warmth" moves only the tone lowpass and the saturator, and its "space" moves only the [[reverb|Background/Reverb and delay]]. Nothing in the chain listens to what the layers play, so the balance between layers is set by the voices themselves and by five fixed gains.

## What was measured

The tool is `tools/mixreview.mjs` (added with this review). It renders each loop with the native core (`dlrender`), as the app plays it, and measures the render. It measures a record the same way, from the record's first 90 seconds.

- **The corpus:** corpus seed 20261009, loops 0 to 63, 90 seconds each, stereo, 48 kHz, full quality. The first 5 seconds are skipped.
- **Mikey's records:** 44 tracks from 11 albums in his folders for Claude (piles 4, 5 and 6), up to four tracks an album: *Structures from Silence*, *Kankyō Ongaku*, *Birth of a New Day*, *View from Above*, *Enchanted Instrumentals and Whispers*, the *Mirror's Edge* score, *Music Has the Right to Children*, *Far Away Trains Passing By*, *Lifeforms*, *Synthesist* and the *Animal Crossing* soundtrack. Most are lossy Opus files, which do not change these long-term measures.
- **The earlier ears data:** the 32 albums measured in October 2026 (`tools/ears/data.csv`). Their bands differ a little (low 120 to 500 Hz, mids 500 Hz to 5 kHz), so they are a cross-check, not the same yardstick.

The measures:

- **Balance:** the bass (40 to 150 Hz), the low mids (150 to 500 Hz) and the air (4 to 16 kHz), each in dB against the mids (500 Hz to 4 kHz). The low mids are where a mix gets muddy.
- **Octaves and tilt:** the energy in each octave band, and the slope of a line through the octaves from 63 Hz to 8 kHz, in dB an octave.
- **Width:** the side against the mid, in all and above 200 Hz.
- **Dynamics:** the crest factor (the sample peak over the RMS), the [[loudness range|Background/Loudness perception]] (EBU Tech 3342), and the spread of the 3-second loudness.
- **Space:** the reverb's and the echo's energy against the dry mix. Each is measured from renders with that stage held out, with the compressor and the limiter held out too, so that the parts add.
- **Layers:** each layer's dry stem (`dlrender --stem`), times its mix gain. From these, each layer's register (the octaves that hold the middle 80% of its energy), its share of the low mids, and the masking share: the part of the mix's energy, in third octaves from 63 Hz to 5 kHz and frames of 85 ms, where two layers sit within 6 dB of each other in a band within 15 dB of the frame's loudest.
- **Note starts:** for each note, the largest second difference in its first 20 ms against that of its next 100 ms, on its own stem (`--attacks`).

One published reference has numbers that can be checked. Pestana, Ma, Reiss, Barbosa and Black measured the long-term spectra of about half the UK and US number-one singles from 1950 to 2010 (AES Convention Paper 8960, 2013). They found "a linearly decaying distribution of around 5 dB per octave between 100 and 4000 Hz", steeper above, with a low cut around 60 Hz. Their spectrum is the mean magnitude per 10 Hz bin. Measured in octave bands, as here, the same slope is about 3 dB an octave less steep: about -2 dB an octave. Their genre table gives the slope of the log-log regression from 100 Hz to 10 kHz. Jazz (-1.29) and folk (-1.18) are the darkest, electronic (-0.75) the brightest. In octave bands these are about -4.8, -4.1 and -1.5 dB an octave.

Commercial tonal-balance tools also ship genre targets. iZotope's Tonal Balance Control 3 is reported to have Ambient and LoFi curves [unverified], but their values are not published, so they are not used here. Calm genres have no published average spectrum that this review could read. Mikey's records stand in for one.

## The balance

The table gives each measure as the median, with the middle half of the values in brackets.

| Measure | The corpus (64 loops) | Mikey's records (44 tracks) | The ears' 32 albums (Oct 2026) |
| --- | --- | --- | --- |
| Bass against the mids | 13.7 dB [10.7, 17.9] | 2.9 dB [-1.1, 6.8] | 4.4 dB (below 120 Hz) |
| Low mids against the mids | 13.1 dB [9.4, 15.1] | 2.6 dB [0.9, 4.9] | 3.6 dB (120 to 500 Hz); calm albums 4.9 |
| Air against the mids | -20.2 dB [-40.8, -14.0] | -17.2 dB [-25.0, -12.3] | -16.4 dB (above 5 kHz) |
| Tilt, 63 Hz to 8 kHz | -5.8 dB an octave [-8.3, -5.2] | -3.2 dB an octave [-3.9, -2.4] | |
| Side against mid, above 200 Hz | -19.5 dB [-23.9, -14.8] | -4.1 dB [-7.1, -1.3] | -8.4 dB (all of it) |
| Crest factor | 17.2 dB [15.7, 18.0] | 17.4 dB [14.6, 19.1] | 15.2 dB |
| Loudness range | 4.4 LU [2.7, 6.3] | 6.5 LU [2.9, 11.0] | |

The low mids of 61 of the 64 loops lie above the upper quartile of Mikey's records, and the bass of 56. The loops are not much darker at the top: their air is about 3 dB under the records', and both spread widely. The tilt is steeper than the records' and steeper than Pestana's darkest genres (jazz, about -4.8 dB an octave), because so much of the energy is low.

The octaves show where the difference is. Here each octave is in dB against the 1 kHz octave, as medians.

| Octave | The corpus | Mikey's records | Difference | The corpus's dry layers | What the reverb, echo and master add |
| --- | --- | --- | --- | --- | --- |
| 63 Hz | 14.9 | 4.7 | +10.2 | 14.8 | +0.6 |
| 125 Hz | 17.9 | 4.1 | +13.8 | 19.5 | -0.2 |
| 250 Hz | 15.6 | 3.9 | +11.7 | 15.8 | 0.0 |
| 500 Hz | 9.1 | 2.9 | +6.2 | 9.5 | -0.1 |
| 1 kHz | 0 | 0 | 0 | 0 | 0 |
| 2 kHz | -8.7 | -4.5 | -4.2 | -9.4 | +0.1 |
| 4 kHz | -15.3 | -10.3 | -5.0 | -15.6 | +0.6 |
| 8 kHz | -19.5 | -16.9 | -2.6 | -16.2 | -1.2 |
| 16 kHz | -40.2 | -30.7 | -9.5 | -23.4 | -16.2 |

From 63 to 250 Hz the loops carry 10 to 14 dB more than the records, against their own 1 kHz octave. The 2 to 4 kHz octaves are 4 to 5 dB lower. The dry layers, summed before the mix, already have this shape. The reverb, the echo and the whole master chain change it by under 1 dB anywhere below 8 kHz. The tone lowpass acts only at the top: it is the 16 kHz octave's 16 dB. So the gap is made in the voices and the layer gains, not in the master. A master EQ can still correct it, because it is the same in almost every loop.

The layers explain it. Each figure here is a median over the loops that have the layer, as a share of the dry layers' energy. The drums hold 62% (40 loops), mostly the kick at 63 to 125 Hz. The bass holds 31%, the melody 10%, the chords 4% and the texture 1%. Of the low mids, the bass carries 43%, the melody 29%, and the chords and the drums 12% each.

The earlier ears found the same thing with the old JavaScript engine in October 2026: drum loops with 59% of their energy at 60 to 120 Hz against 23 to 26% on records, and 0.2% at 1 to 5 kHz against 3 to 7.5%. The app has changed a lot since then, but this gap has not closed.

## Where the layers collide

The median loop has 6% of its energy in band-frames where two layers collide (14% in the low mids). The pairs that collide most often:

| Pair | Loops where it is the top pair |
| --- | --- |
| Bass and chords | 25 |
| Bass and drums | 18 |
| Bass and melody | 13 |
| Chords and melody | 6 |

The chords' register (the middle 80% of their energy) is 125 to 250 Hz in the median loop, the bass's 63 to 250 Hz, and the melody's 250 to 500 Hz. So the crowding is mostly the bass against everything else, at 160 to 200 Hz. The chords against the melody, the case the second chosen fix aims at, is the top pair in only 6 loops. On mang-fei (corpus seed 7, loop 9), which Mikey heard as muddy, the melody holds 51% of the low mids and the chords 33%. A dip of 4 dB at 280 Hz on the chords alone moved its low mids by only 0.2 dB. A broad low shelf on the whole mix moved them by 3.6 dB.

## Space and dynamics

The reverb is quiet. Against the dry mix, its energy is -33 dB in the median loop (the middle half from -35 to -31 dB). The echo is about 10 dB louder, at -22.5 dB. The wettest loops are vuing-braing (#30, -21 dB), maim-nal (#15), tui-doask (#2) and num-tosk (#13).


The mid reverb is six parallel combs and nothing after them. Two things follow from its code. They come from a simulation of the combs with the constants of `mix.rs` and `set_tone` (the lowpass is the core's, Q in dB as `filter.rs` reads it). The core's own impulse response was not rendered [unverified against a render].

- **It is sparse.** Six combs of 33 to 60 ms (each loop runs a block, 2.7 ms, longer than its delay) give about 136 echoes a second, and parallel combs never multiply them. On the normalized echo density, where 1 is a dense, noise-like tail, the mid reads 0.13 to 0.26 over its first 400 ms. Through the side's four allpasses the same combs read 0.97 by 150 to 400 ms. A dense tail sounds smooth. A sparse one sounds like a metallic flutter.
- **It rings longest near its lowpass's corner.** The lowpass in each comb's loop has Q 1 dB, a peak of about +2 dB just under its corner. At the loop's feedback of 0.74 the loop gain there is 0.93. So the longest comb's tail lasts about 5.5 s at 2.3 kHz (corner 3 kHz), against about 1.4 s at 125 to 500 Hz. At feedback 0.66 and a 1.4 kHz corner it is 2.2 s at 1.1 kHz. A room does the opposite: its highs die first.

The loops are narrower than the records above 200 Hz (-19.5 against -4.1 dB). That width is the stereo Mikey approved in October 2026, about round 2's ([[Stereo, measured|Ballad Falls/What the ears found/Stereo, measured]]), so it is not a fault.

The dynamics are in range. The crest factor matches the records' (17.2 against 17.4 dB). The loudness range is smaller (4.4 against 6.5 LU).

## The click is the FM voice's attack

Mikey heard a click "like an old, weak speaker" on some FM notes. The fidelity scanner (`tools/fidelity.mjs`, PR #59) traced it to the bus compressor: rendered with the compressor and the limiter held out (`dlrender --hold bypass=1`), the click's ratio fell from 15.9 to 2.6. This review found that the scanner was misled by a delay.

- The compressor and the limiter each look 6 ms ahead, so the signal through them is 12 ms late. Held out, the whole render arrives 12 ms earlier (576 frames at 48 kHz, found by cross-correlation on koath-kui, corpus 20261009 #22).
- The scanner looks for the held click within 4 ms of the first one. The click had moved 12 ms, out of its window, so it read as gone.
- Measured where it really is, the click is still there with the compressor held out: ratio 15.9 at 20.524 s against 15.9 at 20.536 s. It is there in mono, and with every stage that can be held, held at once (the compressor, the tails, the drive, the wow and the flutter): ratio 16.0.
- Without the FM voice (`--drop fm`) the loop has no click.
- The dry melody stem (`dlrender --stem melody`) has a sharp corner 3 ms after the FM note starts (ratio 25.7 at 20.5076 s; the note starts at 20.5045 s). The scanner does not count it in the stem, because the note's level rises after it. In the full mix the other layers hide that rise, so the corner is heard on its own. It reaches the speakers 28 ms later: 14 ms of tape wobble, 12 ms of lookahead and about 2 ms of filters.

The corner comes from the envelope (`core/src/blocks/fm.rs`, `strike`). Each note starts at 0.0001 and ramps exponentially to its peak in 3 to 6 ms (the attack option; koath-kui's melody notes use 3 ms, its chords 6 ms). An exponential ramp over a ratio of about 1,300 makes most of its rise in the last part of the attack, and then the envelope turns at once into a slow decay. Twelve other voices start the same way (bass, the drums, harmonics, kalimba, lead, nylon, panflute, stab, struck, texture, tone, tubular). Most use longer attacks, and `mixreview.mjs --attacks` measures each voice's corners.

The compressor itself hardly moves on these loops. Against the same render with it held out, aligned by the 12 ms, its gain over 50 ms windows on six corpus loops (#0, 3, 9, 22, 30, 45) was the makeup gain, +2.1 dB, almost all the time. The 5th percentile was 1.2 to 2.1 dB, so it pressed by 0.9 dB at most. A smoother compressor would change little that can be heard, and it would not touch the click.

## The loops that stand out

Corpus seed 20261009 unless named. Each is a loop to start a check from.

- **The muddiest low mids:** va-gloun (#29, 20.3 dB), teth-hu (#20, 19.9), muir-fo (#21, 18.5), brou-yoang (#31, 18.4), fui-yoask (#52, 18.2). For comparison, mang-fei (seed 7, #9) reads 17.1.
- **The most bass:** va-gloun (#29, 26.4 dB), muir-fo (#21, 24.4), rail-te (#61, 22.9).
- **The darkest:** kask-hoan (#43, -13.8 dB an octave) and woth-rul (#14, -13.1).
- **The most crowded low mids:** kask-hoan (#43, 41%, bass and chords at 200 Hz), brair-lui (#35, 39%), thei-rour (#38, 38%), shoun-hisk (#53), fui-yoask (#52, bass and melody).
- **The click:** koath-kui (#22) at 20.5 s, an FM note on the melody.

## What to change, in order

This is the list as the review wrote it on 5 December 2026. Its outcomes are in "What came of it". Each item says what it changes, its risk and how to test it. "Tone only" means that no note changes. The clips are A/B pairs at one loudness, made with `tools/clips.mjs` (`hold`, `post`, `bin` and `match`), with the sketch slot (`core/sketch/`) for the chords and a scratch build of the core for the FM voice. They are in Mikey's folder `~/Music/Ballad Falls clips/mix review 2026-12-05/`, with an index.

1. **Soften the FM voice's attack.** Ramp each note in a straight line, over the same 3 to 6 ms, not exponentially from 0.0001. It changes the start of every FM note (keys, bells, celeste, music box, rhodes, marimba, harp, piano, the rhodes bass, the kalimba's strike), not which notes play. Risk: the voice's attack, so a pluck may sound a little softer. Test: on 12 loops the scratch build took the FM voice's note starts from a median of 12.1 and a 90th percentile of 39.7 to 4.2 and 9.8 (`mixreview.mjs --attacks`), and the kalimba's from 40.4 to 9.2; koath-kui's click from ratio 15.9 to 4.6, and the scanner then finds no click. Hold those, run `voice-loudness.mjs --check` and the baseline. Clip pair 1 (koath-kui).
2. **Bring the low end down against the mids.** Take the loops' bass and low mids toward the records'. The first step can be one low shelf in the master, about -5 dB below 350 Hz, with the trim keeping every loop at its loudness. A later step can move the layers themselves: the kick's and the bass's levels, and a gentle high-pass on the layers that are not bass. Risk: tone only for the shelf; the layers' balance for the later step. After the trim, everything above the shelf comes up to keep the loudness (4 dB on mang-fei), the 2 to 5 kHz region too. That touches the coffee-shop rule, so it is a taste call for Mikey. Test: `mixreview.mjs` on the corpus, low mids from a median of 13.1 dB toward the records' upper quartile of 4.9; `trim.mjs --check`; the baseline. On mang-fei the shelf moved the low mids from 16.0 to 12.4 dB and the bass by 4.7 dB. Clip pair 2 (mang-fei).
3. **Clear the bass's register for the chords and the melody.** A dip on the chords (and, where it collides, the melody) around 160 to 200 Hz while the bass plays. This widens the second chosen fix from "where the melody sits" to "where the bass sits", which is where the measured crowding is. Risk: tone only for a dip; a rule that voices the chords higher would change notes. Test: `mixreview.mjs --stems` on the corpus, the low-mid masking share (median 14%, the worst 41%) and the count of loops whose top pair is the bass and the chords (25 of 64). A static dip of 4 dB at 200 Hz on kask-hoan's chords moved its low mids from 15.9 to 14.7 dB. Clip pair 3 (kask-hoan).
4. **Diffuse the mid reverb, and lower its lowpass's Q.** Put the side's four allpasses after the mid's combs too, and give the combs' lowpass a Q with no peak, so the tail dies faster at the top than at the bottom. Risk: tone only, in every loop, but small, because the reverb is quiet. It adds four allpasses on one signal; measure the cost against the tablet's margin. Test: the reverb's impulse response from the core, its echo density near 1 by 150 ms and its decay falling with frequency; the baseline. Clip pair 4 (vuing-braing), made offline by passing the reverb's part through the allpasses.
5. **Do not smooth the bus compressor for the click.** It is not the click's cause, and on the loops measured it presses by under 1 dB. If Mikey hears pumping somewhere, that is a separate question.

## Mikey's reference tracks

On 5 December 2026, after he picked from the clips, Mikey gave five reference tracks for the mix. They vary on purpose, and they are a reference, not a target. Each was measured with `mixreview.mjs --records` (its first 90 seconds, as above). The corpus was measured again beside them: the same 64 loops, and the same medians as in "The balance". The measures are in `tools/ears/reference-tracks-2026-12-05.json` in the balladfalls repo; the music stays out of the repos.

The tracks: "Grasshoppers" (Ryuichi Sakamoto, *Thousand Knives*, 1978), "Nine" (Autechre, *Amber*, 1994), "From Here We Go Sublime" (The Field, 2007), "Zebra" (Oneohtrix Point Never, *R Plus Seven*, 2013) and "Runway H" (Death Grips, *Fashion Week (Instrumentals)*, 2015).

| Measure | Grasshoppers | Nine | Sublime | Zebra | Runway H | The five, median | The corpus, median [middle half] | Mikey's 44 records, median |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Bass against the mids | -10.3 | -0.7 | 1.8 | -2.0 | 3.4 | -0.7 dB | 13.7 [10.7, 17.9] | 2.9 |
| Low mids against the mids | -2.0 | 4.5 | 6.9 | -3.4 | -4.2 | -2.0 dB | 13.1 [9.4, 15.1] | 2.6 |
| Air against the mids | -20.6 | -34.8 | -20.0 | -13.0 | -6.7 | -20.0 dB | -20.2 [-40.8, -14.0] | -17.2 |
| Tilt, 63 Hz to 8 kHz | -1.4 | -4.8 | -3.4 | -1.3 | -1.2 | -1.4 dB an octave | -5.8 [-8.3, -5.2] | -3.2 |
| Side against mid, above 200 Hz | -1.4 | -7.0 | -7.5 | -3.1 | -5.2 | -5.3 dB | -19.5 [-23.9, -14.8] | -4.1 |
| Crest factor | 21.6 | 17.2 | 11.8 | 14.8 | 10.0 | 14.8 dB | 17.2 [15.7, 18.0] | 17.4 |
| Loudness range | 9.5 | 10.6 | 5.4 | 6.1 | 3.3 | 6.2 LU | 4.4 [2.7, 6.3] | 6.5 |

Each octave against the 1 kHz octave, as medians:

| Octave | The five | The corpus | Difference |
| --- | --- | --- | --- |
| 63 Hz | -2.0 | 14.9 | +16.9 |
| 125 Hz | -2.8 | 17.9 | +20.7 |
| 250 Hz | -1.6 | 15.6 | +17.2 |
| 500 Hz | 3.5 | 9.1 | +5.6 |
| 2 kHz | -7.5 | -8.7 | -1.2 |
| 4 kHz | -10.9 | -15.3 | -4.4 |
| 8 kHz | -19.1 | -19.5 | -0.4 |

What the five show:

- **The low end is the one clear gap.** All five sit far below the corpus from 63 to 250 Hz. The track with the most low mids, "From Here We Go Sublime" (a kick and a bass line, as many loops have), reads 6.9 dB. Only 5 of the 64 loops have less (so-rou, #4, has the least: 3.4 dB). The five sit even lower than the 44 calm records.
- **The top is not a gap.** The air matches the corpus's median (-20.0 against -20.2 dB), and the 2 kHz and 8 kHz octaves are within about 1 dB. Only the 4 kHz octave is lower in the corpus, by 4.4 dB. Their tilt is flatter because they have less low end, not more top.
- **The 2 kHz octave already matches.** Clip 2B's trim lifted everything above its shelf. Mikey heard its mids as "a bit too forward". The five put the corpus's 2 kHz where they put theirs, so a lift there moves past them. This agrees with his ear.
- **They are wider and less peaky.** They are 14 dB wider above 200 Hz, and their crest factor is 2.4 dB lower. The width is the stereo Mikey approved in October 2026, so it is not a fault here. These are long-term measures of a whole mix: they say nothing about a note's attack or the reverb's tail.

For the mix items (balladfalls queue, 5 December 2026):

- **Item 126 (dip the chords under the bass).** The five keep 125 to 250 Hz 17 to 21 dB lower against 1 kHz than the corpus. Nothing in them argues against a clearer bass register. A 4 dB dip is a small step against that gap. The masking share needs stems, so the five cannot be measured on it.
- **Item 127 (a smaller low shelf).** The five's low mids (median -2.0 dB, at most 6.9) lie under 59 of the 64 loops. A -3 dB shelf moves toward them, and their 2 kHz octave supports a smaller shelf than 2B: the trim's lift should stay small. Take the five as a direction, not as a level to reach.
- **Item 128 ([[a gentler FM attack|Ballad Falls/Experiments/A gentler FM attack]]).** The five give no yardstick: a long-term measure does not see a note's start. Their crest factor (14.8 dB) is lower than the corpus's (17.2 dB), but the drums and the compressor set the crest too. Use `--attacks` on the corpus.
- **Item 129 (a denser mid reverb).** The five give no yardstick: the reverb's share and density need renders with the reverb held out. Their width comes from how they were made, not from a reverb that can be measured here.

## What came of it

Mikey listened to the four clip pairs on 5 December 2026 and picked 1A, 2B, 3B, and 4A and 4B as the same. The balladfalls queue then took the fixes as items 126 to 129, in his order, and item 130 joined them on the way. All were built or closed on 6 December 2026 (`docs/DONE.md`, `docs/DECISIONS.md`).

1. **The FM voice's attack** (item 128, shipped). Mikey kept 1A, the voice as it played: he did not prefer the straight ramp. A lab kept the fast exponential rise and rounded only its top ([[A gentler FM attack|Ballad Falls/Experiments/A gentler FM attack]], #65). He picked the round shape, and it shipped in #79 (v239). On 24 corpus loops the FM voice's note starts fell from a median of 12.6 to 3.7, and the kalimba's from 40.6 to 8.1.
2. **The low end** (item 127, not shipped). Mikey picked 2B, "though perhaps the mids have been brought just a bit too forward", so item 127 tried a smaller shelf. Every depth of 1 dB or more failed the [[long pieces|Ballad Falls/Long pieces]]' step check: no step past 2 LU between neighboring units of a loop's own notes, and 3 LU between any. The shelf takes more from units with the bass and the kick than from units without them, so it widens the spread between units (`docs/notes/127-low-shelf.md` at b0b1b08, draft #68). Mikey then heard clips at 2, 3 and 5 dB below 350 Hz and could not hear a clear difference: "It's hard for me to hear much of any difference at all for Mix 2, the low shelf." The low end stays as it played, and draft #68 closed (#76).
3. **The chords under the bass** (item 126, shipped at 3.5 dB). Mikey picked 3B. The chords are now 3.5 dB lower around 200 Hz while the bass plays (#67, v235). The clip had 4 dB, but 4 dB passed the long pieces' step limit. The low-mid masking share fell from a median of 14% to 13%, and bass and chords became the top pair in 19 of 64 loops, not 25. Item 126b then offered 4 dB under item 130's margin (below). Mikey heard no clear difference between none, 3.5 dB and 4 dB, so the dip stays at 3.5 dB (#78).
4. **The mid reverb** (item 129, the lowpass shipped). The combs' lowpass now has no peak (from Q 1 dB to Butterworth). The tail no longer rings longest in the upper mids: its decay time (T60) at 2.3 kHz fell from 3.5 s to 0.7 s. It first merged in #71 (v236). CI's full table of long pieces on `main` then found one arc at 2.02 LU against the 2 LU limit, and #73 reverted it (v237). It shipped again in #75 (v238) under item 130's margin. The four allpasses, the denser form, lost the step check in every form tried. Mikey heard the clips and said "for Mix 4, the reverb, B is fine", so the allpasses did not ship. The denser form stays on the branch `claude/129-full-form` (`docs/notes/129-mid-reverb.md` at dada4d5).
5. **The bus compressor** was not changed.

Item 130 came from items 127 and 129. The step check was written for what a loop plays, but CI's table held any change that crossed it, a tone change too. On 6 December 2026 Mikey accepted a margin: a tone change may widen a long piece's step by up to 0.3 LU over `main`'s own value for that piece, and a change to the notes keeps the fixed limits. `tools/longform-margin.mjs` judges it piece by piece, from a hash of each piece's note events (#74).

## Sources

- The code: `core/src/mix.rs`, `core/src/master.rs`, `core/src/blocks/fm.rs`, `core/src/blocks/filter.rs`, `core/src/player/synth.rs` (`set_tone`), as of 5 December 2026 (balladfalls `main` at 74e8ee8, with PR #59's test host).
- The measurements: `tools/mixreview.mjs`, `tools/fidelity.mjs` (PR #59) and `tools/clips.mjs`, in the balladfalls repo.
- P. D. Pestana, Z. Ma, J. D. Reiss, Á. Barbosa and D. A. A. Black, "Spectral Characteristics of Popular Commercial Recordings 1950-2010", AES 135th Convention, New York, 2013, Convention Paper 8960. Read from the author's copy at joshreiss.github.io on 5 December 2026.
- Mikey's five reference tracks, read from his folder on 5 December 2026, with the tags in each file. The measures: `tools/ears/reference-tracks-2026-12-05.json`.
- The outcomes: `docs/DONE.md` and `docs/DECISIONS.md` in the balladfalls repo at `main` (e5f0c12, 11 December 2026).
- The notes for items 127, 128 and 129, at the commits named above, and Mikey's picks in commit 50b0031.
- Pull requests #65, #67, #68, #71, #73, #74, #75, #76, #78 and #79.
- The ears' table of October 2026: [[What the ears found|Ballad Falls/What the ears found]], and `tools/ears/data.csv`.

## Weak spots

- Mikey's reference tracks are five, and they vary on purpose. Their medians move a lot with one track. They are MP3s, read for their first 90 seconds.

- The records are Mikey's piles, not a published calm-genre average. No such average with numbers could be read. Most of the files are Opus, and the tool reads only each file's first 90 seconds.
- The masking share counts two layers within 6 dB in a band. That is energy overlap, not a model of hearing.
- A stem is dry, so the masking and the layer shares leave out the reverb and the echo. Both are quiet, so the error is small.
- The reverb's decay and density come from a simulation of the code's constants, not from a render of the core's impulse response [unverified against a render].
- The clips are sketches. The low shelf comes after the limiter, and the reverb pair is made offline and without the bus compressor. Only the FM pair and the chords pair come from the core itself.
- The note-start measure reads crisp drums as sharp too (the drum, the hat and the knock read 20 to 60). It shows a change in one voice, not a fault on its own.
