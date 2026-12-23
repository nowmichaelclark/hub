# The sound and the words

**The sound and the words** explains why Ballad Falls sounds and is worded the way it is, as Mikey decided it between September and December 2026. It is a subpage of [[Why it was decided|Ballad Falls/Why it was decided]]. The repo's `docs/DECISIONS.md` keeps the rules as short dated lines. This page keeps the reasons and the history, and a line for each decision that no longer binds. As of 29 November 2026, the longer reasoning that the repo once held in `docs/archive/decisions-reasoning.md` is gone from its history; where a decision below has no reason, the repo never wrote one down in a place that survived.

## Tone and balance

- **Pleasant is the north star** (by 16 October 2026). The test is a coffee shop: nothing may bother the people in it. A harsh, buzzy or toy-like timbre fails at any level. The music should hold up through an aux cable at a live venue or in a car.
- **The balance is right** (by 16 October 2026). Meandering, ambient loops sit beside tuneful ones, and not every loop is a triumphant melody. The [[balance lock|Ballad Falls/Measures and checks]] (`stats.mjs --check`) guards it. A deliberate change re-baselines the lock and says so.
- **Quiet loops, no volume hunting** (by 16 October 2026). A spread of [[loudness|Background/Loudness perception]] across the catalog is wanted, but the listener should not need the volume knob every other track. Until 1.1 the fix lived at the source, in each voice's level, and a [[limiter|Background/Dynamics processing]], compressor or normalization on the mix was out. The lead trims (#48 and #53) solved it in practice. The next line changed this.
- **One loudness standard** (30 November 2026, item 124). Every loop plays at one level, with a true peak of -1 dBTP at most. The master now ends in a true-peak limiter that may take 3 dB at most, and each loop gets one fixed trim, never a gain that rides the music. So the dynamics inside a loop stay. Live playback is at -17.5 LUFS and exports at -14 LUFS (1 December 2026). It shipped in 1.1 on 2 December 2026 ([[Loudness and level|Ballad Falls/Loudness and level]]).
- **Best sound wins** (20 October 2026). In Mikey's words: "I'm not married at all to how things used to be." Today's behavior is a reference to measure against, and his ears decide. A level change still goes to his ears level-matched or labeled, because the louder clip wins a quick listen.
- **Music that computers make well** (8 November 2026). Ballad Falls is not an app that copies real music. An instrument that recalls a real one, such as a tremolo baritone guitar, is a synth in spirit. A near copy sounds uncanny unless it is perfect. So findings from his records feed what a loop does, never a record's tune, chords or sound.
- **Moods stay wholesome** (by 16 October 2026). Animal Crossing and a nice coffee shop are the models. The idea comes from Buddhadasa and Ajahn Dhammarato: feelings and sensations are textures, neither good nor bad.

## Long pieces

- **"Any bars" is sometimes a long piece** (23 November 2026, item 117). Mikey read 24 bars as the most a new loop could be, and called that a bug. The brain recommended "sometimes", and he took it. With nothing picked, about 1 new loop in 10 is a [[long piece|Ballad Falls/Long pieces]] of 64 to 512 bars, with a journey drawn for it. Every other loop keeps its sound.
- **Movements differ in kind** (12 November 2026). A 3,072-bar piece had been about 21 movements of one length and shape. Now a cycle repeats: a full arc, a gentle one, a short light one and, in long pieces, a wander interlude. The first and last are full arcs. Session 14 built it.
- **The long pieces were kept as composed** (14 November 2026). After the Long Pieces Album he said "Keep" on all ten pieces. Only the two holes the brain had measured were fixed (`docs/notes/102-mikey.md`). He also kept the joins, the wander's pace (one move every few minutes), the endings, and the 74-second slow opening under an arc.
- **The arc's build stays conservative** (14 November 2026): about 1.5 to 2 LU. In his words it is "good enough for now". A stronger build waits until he asks, after 1.0.

## Batch 6 and the twang

- **Batch 6 stays, twang soft only** (17 November 2026). After the Batch 6 Album he kept every sound but found the bright, slow twang "off". Each sound's share will be tuned vibe by vibe later (`docs/inbox.md`).
- **Chords nearer the tune** (17 November 2026). In five of six blind pairs he chose the nearer chords. The 88 loops that still sit more than an octave under the tune stay as they are: "Having differing kinds of music is okay."
- **Twang picks a beat apart** (17 November 2026, #402). The three notes of a pick come a beat apart, low and slow, as an album's producer would play them. The approved clips struck them together, but the sketch's clock ran fast, so every waiting pick came at once. `[setting twang] spread = 0` brings the old sound back.
- **The melody twang waits** (11 November 2026). Batch 6 builds the twang on the chord layer only. A twang voice that plays the tune is for after 1.0.
- **The 29 October 2026 sound batch** (Session 26's album) stays whole: every new sound and mixing idea, bass +3 dB where a kick plays, and today's level where none does. The second arrival of lateFloor was left unfixed: "weighted or determined by vibe or somewhat random".

## The third synthesis

- **Open chords and the swelling bass go in** (21 December 2026, items 136 and 137). Mikey heard the sketches of [[The third synthesis|Ballad Falls/What the ears found/The third synthesis]] and said "I like it both ways", so each is one more seeded option beside today's sound. Open chords are common on his records (11 of 19) and rare in the app (7% of chord time). The slow bass rise was on 7 of 19.
- **Their vibes and their share** (21 December 2026, Bird's-eye). Of three options for each, he picked a wider calm set than the ears' first guess for the open chords (it adds dreamy, spacious, glacial, still and serene), and the first guess for the swelling bass (drum loops can still get it, less often). Both start at 15%, the careful share of batch 6, which Bird's-eye recommended. The share goes up after he listens.
- **A plucked bass keeps its strike** (23 December 2026, item 141). The swelling bass went into the core for the plucked voice too, but no clip that Mikey had approved had a plucked bass. Bird's-eye measured it: over a loop, a plucked bass that swells is 0.8 to 3.3 LU quieter than the struck one, and the other basses 0.6 to 1.2 LU. He took its recommendation, before he had heard the swelling bass in the app: the plucked bass keeps its strike, and the other basses still swell.
- **The pulsing chords and the high held note stay out** (21 December 2026). The pulse made most loops "too busy or muddy", and the held note "takes too much of the center stage". Each may come back in a small form (`docs/inbox.md`).
- **More loops on one chord waits** (21 December 2026). He took the option to judge one change at a time, so it comes after the two new sounds.

## Words and vibes

- **Words steer, they do not label** (27 and 28 September 2026). A loop has one to five words, mostly two or three of different kinds, and some loops embrace one fully. Near-synonyms may differ: "a happy song isn't the same as a merry song".
- **No pair is forbidden** (by 16 October 2026). Words that pull apart find their in-between, a shape over time: bouncy and floating make a helium balloon.
- **Percentages stay only if honest** (by 16 October 2026): measured from the rendered loop. **Tests never ask him to describe tracks freely**, because that is too abstract. The ranking test is the tool.
- **Vibes in the app** (11 October 2026, top priority). The words are called vibes. A Vibes key on Now Playing opens a list. Each new loop leans toward up to five of them, and one alone gets 50% or more. The feature is also the tuning tool: he picks vibes and sends loops that fit or do not. **Word albums** came from his idea after 181 rankings: one word at a time, "Is this playlist heartwarming? Which songs are not?", with a couple of loops mixed in that the brain expects not to fit.
- **Glacial** (26 October 2026, from his idea of 22 October): "vast and cool", with soft pads, held bass, almost no drums and an arc of 5 to 8 minutes, or 8 to 12 beside another glacial-adjacent vibe.
- **88 vibes** (29 October 2026). Twenty joined and four left. [[Mood words and vibes|Ballad Falls/Mood words and vibes]] gives each word's reason.
- **Reflective may be neutral, and cinder and shatter may take a bright mode** (11 October 2026), built in item 36.
- **A theme keeps its rest** (1 November 2026, item 85f). A friend's loop with no melody bends into loops with no melody, even when the vibes asked bring a choir.

## No longer binding

- 27 September 2026: a 12-word pilot (merry, tender and ten more) started the vibes; done.
- 28 September 2026: heart words would replace the eight moods; the vibes did this.
- 11 October 2026: pool 3 brought 39 candidate words into `/rank`, 71 in all; done.
- 10 October 2026: a list of engine candidates, marked "not a decision"; dropped.
- 11 October 2026 (mono only) and 13 October 2026 (stereo possible, mono the default): replaced by stereo on 15 October. See [[Why it was decided|Ballad Falls/Why it was decided]].
- 13 November 2026 (#379): the themes merged at 77% of arc pieces, where 9 in 10 were asked, short of the brightness order. Mikey merged it on the brain's word, with his ears at B3 as the test. A past merge, not a rule.
- 14 November 2026: in a blind test he chose the composed beats over the old, and heard "Same" across a wander's one move and for the control. A test result.
- 7 November 2026: he heard no harm in Phase 2's blind album and preferred the nearer chords where he heard a difference. This became the chords decision above.
