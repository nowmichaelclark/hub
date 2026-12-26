# Several ways for each word

**Several ways for each word** is a lab test of December 2026 (queue item 148). It asked whether a mood word sounds more like itself when it holds several small recipes and each loop draws one of them. It also asked how best to mix several words. It is one of the [[Experiments|Ballad Falls/Experiments]], and it follows [[The mood pilot, measured|Ballad Falls/Mood words and vibes/The mood pilot, measured]].

**The result, as of 26 December 2026.** The ways win on what can be counted in the notes, and only a little on the sound. Then Mikey heard ten loops without knowing which were new, and said yes to all five of the new ones and to one of today's five. So the ways go into the app. The mixes gave a clear answer too: a loop carries about one word, however many are picked.

## The hypothesis

Item 148 first expected that several ways would make the loops of one word differ more. The pilot found that they already differ. So the lab used the pilot's corrected form: with several ways, more loops land on a clear picture of the word, and they fit it better than its near neighbors, with no loss of variety. The plan and the limits were written before any result (`lab148/PLAN.md` on the lab branch).

## The prototype

The lab changed nothing in the core. A way is written as a request, the short text with which a host asks the core for a loop: a profile, a tempo range, a mode, the voices, a kit or none. `main` already plays such requests. The 42 ways are the ones on the pages of the ten pilot words.

Each loop of a word was made in up to four forms:

- **Today:** the word's one recipe.
- **Ways:** one way, drawn from the seed, and no recipe.
- **Word and way:** the way's request on top of the word's recipe. The recipe then still sets the feeling, the space and the choices.
- **Leans:** each way written as a recipe of today's kind, with leans of 30 to 60 times.

`breathTempo` was held off in all of them, so that a moving tempo did not blur the figures.

## Today's recipe format cannot hold a way

This table is from 300 loops for each word and form, read from the notes and the settings. "Reaches its way" means that the leading profile, the tempo, the tune's voice and the mode are all the way's. "Has a fault" uses the "Faults that break the word" of each word's page, turned into rules before any loop was counted. A fault that notes cannot show, such as fear, has no rule.

| Form | Reaches its way | Has a fault of its word |
|---|---|---|
| no word | 1% | 55% |
| today | 2% | 34% |
| leans | 17% | 39% |
| ways | 100% | 23% |
| word and way | 100% | 20% |

Leans fail for three reasons. They multiply, so four strong leans that each mostly work seldom all work. They cannot name a tempo in beats per minute. And they cannot bring in a voice that the profile lacks.

The rules and the ways come from the same pages, so a fall in faults shows aim. It does not show that a listener hears the word. Some faults hardly moved, because a request cannot ask for the thing that would mend them:

| Word | Fault | Today | Word and way |
|---|---|---|---|
| adventurous | a loop of four bars or fewer | 40% | 47% |
| glacial | a new chord in under 3 seconds | 42% | 35% |
| joyful | a tune with a span under 7 semitones | 25% | 23% |
| merry | a tune of long, soft notes | 15% | 12% |

## The sound

A script rendered 2,216 loops at full quality and listened to seconds 8 to 38 of each. It described each loop by 21 ear measures, with the definitions of `tools/ears/analyze.py` where they were quick enough, and by the embedding of a listening model. A program then learned the words from some loops and named others. Each form had 40 loops for each word, except leans, with 20.

| Judge | Chance | Today | Ways | Word and way |
|---|---|---|---|---|
| names the word, taught by the same form | 10% | 19% | 35% | 40% |
| the same, with the ways dealt to random words | 10% | | 29% (24 to 34) | 31% (27 to 35) |
| names a way that was left out of the teaching | 10% | | 13% | 18% |
| the same, with random words | 10% | | 9% (4 to 14) | 9% (6 to 12) |
| names the word, taught only by today's loops | 10% | 18% | 22% | 24% |
| distance between two loops of a word, catalog = 1.00 | | 0.98 | 0.95 | 0.96 |

**The random control is the important row.** The ways were dealt to ten made-up words, 12 times. A program still named those words 29% to 31% of the time. So most of the jump from 19% comes from the ways being strict, and not from the word. The pilot's own table of ways, 11% to 56% for *happy* and so on, has the same weakness.

What is left favors the word and way together. It beats all 12 random deals in both tests. The ways alone beat all 12 in the first test only, and by one point. Taught only by today's loops, the program names 24% of them, against 18% of today's own. That gap is about twice its error, so it is a small gain and not a proof.

The variety holds on average. *Joyful* is the exception, at 0.78 with word and way and 0.80 with the ways alone. The limit set beforehand was 0.80.

A few ways sound far from today's picture of their word. The late-night keys of *moonlit* beat both of its neighbors in only 2% of the tests, and the music box of *merry* in 9%. A new way ought to sound different from today's recipe, so this does not condemn them. They are the ones to hear first.

## Mixes

Four kinds of mix were tried with 3, 5 and 8 of the ten words:

- **Average:** today's mix, where all the leans multiply together.
- **Lead and colors:** one word keeps the profile, the chords, the tempo and the kit from one of its ways. Up to three other words each give the tune's voice, the texture or the mode.
- **Turns:** each section of a piece belongs to one word, with one key and one tune seed throughout.
- **One word a loop:** one of the picked words gets the whole loop, as one of its ways. This was added after the first results.

A detector for each word learned that word alone against no word. It counts a word as heard when the loop passes a line that 20% of loops with no word also pass. So 20% is chance. The figures below use 500 loops for each cell, the ten dials, and detectors that learned from the ways.

| Mix of three words | The lead word is heard | Each other word is heard | Two words or more are heard |
|---|---|---|---|
| average | | 23% (every word) | 14% |
| lead and colors | 56% | 24% | 28% |
| one word a loop | 88% | 20% | 33% |

The detectors that learned from today's loops are weaker, but they order the lead words the same way: 33% with colors and 50% for one word a loop. On the sound, the lead word was heard in 53% to 60% of loops where the detectors knew the ways, and the colors in 25% to 29%.

So a color costs the lead word a third of its clarity and is itself hardly heard. The lab had said that the lead mix must bring two words or more to about 40% of three-word loops. It reached 28% on the dials and 33% on the sound. It loses.

**How many words can a loop carry?** About one. With the average, the picked words are heard in 23% of three-word loops, 23% of five-word loops and 20% of eight-word loops, all close to chance. The weaker detectors, taught by today's loops, say 29%, 27% and 25%, where words that nobody picked get 21%. A blend of three words is already close to a loop with no word.

**Turns carry more words, but not as one piece.** On the sound, a section's own word was heard 57% to 62% of the time, and a piece of three sections carried 1.9 of its words. But the tempo jumps by a median of 1.4 times at each join, and only 67% of the tune's notes stay the same. Two sections side by side were 0.85 to 0.96 as far apart as sections of different pieces. That is a playlist more than a piece, and the app can already make a playlist: let the picked words take turns from loop to loop.

## The listening model

The pilot chose LAION's `larger_clap_music` as a second listener. **The file that is published under that name is untrained.** All its bias terms are zero, and it gives white noise and a kick drum almost the same description (0.998 of 1). A note on its page says so too: "The model in this repo is untrained, do not use it".[1]

The lab used its trained sibling, `larger_clap_music_and_speech`, with the same license and size.[2] It passed a check with a kick drum, a pad and noise. Then it sat the exam that the pilot had set: in pairs of loops where Mikey said yes to one and no to the other, it must score the yes higher in 75% of them. It won 16 of 24 pairs, or 67%. It failed, so its opinion of a word had no vote here.

The exam proves little in either direction. It rests on 14 of Mikey's answers about two words. A blind judge would win 16 pairs or more 20% of the time, and even the pass mark of 18 pairs 9% of the time.

## Mikey's ears

He was sent ten loops on 25 December 2026: five words, each once as today and once as word and way. A fixed seed drew them, and they were not labeled. He answered on 26 December. The question for each was whether it sounds like its word.

| Word | Today | Word and way |
|---|---|---|
| happy | kind of | yes |
| glacial | yes | yes |
| peaceful | no | yes |
| merry | no | yes |
| adventurous | no | yes |

If the two kinds were equally good, all of the new kind would get a yes and only one of today's about one time in 21. So this is good evidence, but it is ten loops, five words and one listener. He also heard the bass as "a bit too much" in four of the ten, two of each kind, so that fault does not come from the ways.

## The decision

- **Several ways go in.** The form is word and way, the one that he heard.
- **The form is a word with several requests inside it.** Each loop draws one, and the word's recipe stays under it. A request from the listener or a developer comes first where the two disagree.
- **A mix should give each loop to one word**, and let the words take turns from loop to loop. The lead mix and the blend both lose to that.
- **Requests need more fields before the other 78 words:** the length of the loop, the length of a chord, and the span and note length of the tune.

## Limits

- One person has judged ten of these loops, for five of the ten words. Every other figure above is about what a program can tell apart.
- The dials read the voices and the texture only roughly. The sound figures for the mixes cover that, but with 60 loops for each cell, so their error is about 6 points.
- The detectors that learned from the ways favor the mixes that are made of ways.
- One set of 42 ways was tried, all written by the same author as the fault rules.

## Where it is

The branch is `lab/148-mood-ways` in the balladfalls repo, in the folder `lab148`. It never merges. Its `README.md` has the commands, `results` has the full output, and `ways.txt` has the 42 requests. The loops come from `main` at `7a7fee6` with the 42 recipes of the leans added, which left the three loops that were compared the same to the bit. The seeds were drawn from 148148.

## Sources

1. The discussion "The model in this repo is untrained, do not use it", 2 December 2026, on [laion/larger_clap_music](https://huggingface.co/laion/larger_clap_music/discussions/6). The zero bias terms and the 0.998 were measured in the lab.
2. The model used: [laion/larger_clap_music_and_speech](https://huggingface.co/laion/larger_clap_music_and_speech), Apache 2.0.
3. The lab's files: `lab148/` on the branch `lab/148-mood-ways` of the balladfalls repo.
4. Mikey's answers on the two word albums, 11 October 2026 (`docs/ALBUMS.md` at commit `75d5e94`).

## See also

- [[How the vibes were tuned|Ballad Falls/Mood words and vibes/How the vibes were tuned]]
- [[Measuring a record|Ballad Falls/What the ears found/Measuring a record]]
- [[Music, emotion and words|Background/Music, emotion and words]]
