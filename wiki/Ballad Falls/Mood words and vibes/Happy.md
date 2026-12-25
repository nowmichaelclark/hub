# Happy

**Happy** is one of the 88 vibes of [[Ballad Falls]] and one of the ten [[mood words|Ballad Falls/Mood words and vibes]] of the pilot of December 2026. It is the plainest glad word: contented, light on its feet and easy to be near.

## The listener's expectation

People describe happy music as playful. In MusicCaps, 42% of the captions with *happy* also say *playful*, *fun* or *quirky*, against 6% of all captions. Children are in 18% (4% of all), clapping in 12% (5%), an accordion in 9% (2%) and a tambourine in 8% (4%).[1] In the tags of MTG-Jamendo, *happy* goes with *fun*, *positive*, *summer* and *ukulele*.[2]

In a controlled test, the mode did most to make music sound happy: major rather than minor. A faster tempo came next, then a higher register and shorter, detached notes.[3]

Mikey keeps the word apart from its neighbors: "a happy song isn't the same as a merry song."[4] So a happy loop does not need a feast or a triumph. It needs to be in a good mood and stay there.

## Four ways to sound happy

These are proposals for the lab, made from the sources and the app's own parts. Nobody has judged them by ear as of 25 December 2026.

- **Sunny porch.** A nylon guitar and a whistled tune, at a walking pace, outdoors. Form: eight bars that come round like a verse. It needs no choice.

- **Wooden toys.** Marimba and kalimba play short, dry notes in the major pentatonic, like a toy set. Form: four bars, with a small change each time.

- **Kitchen radio.** An electric piano and a soft kit, slower and warm, as from a radio in the next room. Choices: `padWow` would suit the old radio.

- **Bright toy synth.** A round Moog tune hops over a light beat. Choices: `dottedPulse` would suit it. The long `arc` would not.

The table gives the same ways in the app's terms. The last two columns are measured, over 250 loops of each way: how many have a bar of twelve steps (6/8 or a waltz), and the room dial, where 0.50 is the middle of the catalog.

| Way | Profile | Tempo | Mode | Chords | Tune | Texture and kit | In twelve steps | Room |
|---|---|---|---|---|---|---|---|---|
| Sunny porch | wayfare or grove | 96 to 116 | ionian or mixolydian or majorPent | nylon | whistle or ocarina | the profile's own kit | 31% | 0.37 |
| Wooden toys | grove | 84 to 104 | majorPent or ionian | marimba or kalimba | kalimba or marimba | the profile's own kit | 42% | 0.42 |
| Kitchen radio | dust | 74 to 88 | ionian or lydian or majorPent | keys or rhodes | keys or pluck | a kit | 0% | 0.38 |
| Bright toy synth | bloom | 96 to 114 | ionian or lydian | the profile's own | moog or whistle | a kit | 44% | 0.29 |

A request draws each way today:

```
# Sunny porch
style=wayfare|grove,voice.chords=nylon,voice.melody=whistle|ocarina,scale=ionian|mixolydian|majorPent,bpm=96-116
# Wooden toys
style=grove,voice.chords=marimba|kalimba,voice.melody=kalimba|marimba,scale=majorPent|ionian,bpm=84-104
# Kitchen radio
style=dust,voice.chords=keys|rhodes,voice.melody=keys|pluck,scale=ionian|lydian|majorPent,bpm=74-88,layer.drums=on
# Bright toy synth
style=bloom,voice.melody=moog|whistle,scale=ionian|lydian,bpm=96-114,layer.drums=on
```

## The common thread

All four have a major-sounding mode, a tempo between a stroll and a skip, short notes and a small or middling room. The tune is simple enough to hum. The measured lift dial is high in every way (0.66 to 0.81), while energy runs from 0.34 to 0.70. So a happy loop may be quite calm, but not low.

## Faults that break the word

- A minor mode, or a tune that hangs on a sad note.
- A large, empty room. Slowness and echo are both rarer in happy captions than in the rest.[1]
- Drive without lightness. A hard kick and a stab make a loop energetic, not happy.
- Too much event. A fanfare moves it to joyful, and a dance in 6/8 to merry.

## Near neighbors

- **[[joyful|Ballad Falls/Mood words and vibes/Joyful]]** rises and spills over. Happy stays level. On a scale of 1 to 9, readers rate *happy* 8.47 for pleasantness and 6.05 for arousal, and *joyful* 8.21 and 5.53, so the bare words do not say that joyful is livelier.[5] Mikey's answers do: joyful fitted a loop at 137 bpm, and not one at 79.[6] His answers win.
- **[[merry|Ballad Falls/Mood words and vibes/Merry]]** is company: a dance, a feast, a season. Happy can be alone on a porch.
- **[[bubbly|Ballad Falls/Mood words and vibes/Bubbly]]** is about the texture, small round sounds that pop. Happy is about the mood.
- **[[peaceful|Ballad Falls/Mood words and vibes/Peaceful]]** and **[[heartwarming|Ballad Falls/Mood words and vibes/Heartwarming]]** share its goodwill, but they are slower and softer.

## Missing sounds

The app has no ukulele and no group of clapping hands. The tags name the first and the captions the second. The kits have one clap, for the backbeat, and a request cannot ask for it. A tambourine comes with the hand kit (`voice.drums=hand`), which would suit the sunny porch.

## The word today

Today's recipe hardly moves a loop.[7] Given one happy loop and one with no vibe, a program that reads every setting tells which is which 64 times in 100, where 50 is a guess. It is the weakest of the ten words. Among the ten, by the dials alone, a happy loop is recognized 11% of the time, and a guess gets 10%. The loops are bright (70% in a bright mode, against 51%), but the profile, the tempo (100 bpm against 99) and the kit stay almost as they were. The hardest neighbors are joyful and merry.

The method and the full tables are on [[The mood pilot, measured|Ballad Falls/Mood words and vibes/The mood pilot, measured]].

## Sources

1. MusicCaps: about 5,500 clips described by musicians ([dataset](https://huggingface.co/datasets/google/MusicCaps)). Counted on 25 December 2026 in the captions and their lists of tags. A figure may count a small group of words, such as *playful*, *fun* and *quirky*.
2. MTG-Jamendo: 55,609 tracks with tags from the people who uploaded them ([GitHub](https://github.com/MTG/mtg-jamendo-dataset)). Counted on 25 December 2026.
3. Eerola, Friberg and Bresin (2013), a test of six musical cues on 200 examples, *Frontiers in Psychology* 4 ([doi](https://doi.org/10.3389/fpsyg.2013.00487)).
4. Mikey's words: `docs/MOODS.md` in the balladfalls repo, "Decided", 28 September and 25 December 2026.
5. Ratings of words for pleasantness and arousal, 1 to 9, by Warriner, Kuperman and Brysbaert (2013), read from [the XANEW copy](https://github.com/JULIELab/XANEW).
6. Mikey's answers on the two word albums, 11 October 2026 (`docs/ALBUMS.md` at commit `75d5e94`). The results are told in [[How the vibes were tuned|Ballad Falls/Mood words and vibes/How the vibes were tuned]].
7. Today's recipe: `data/vibes.txt` in the balladfalls repo, December 2026.

## See also

- [[Several ways for each word|Ballad Falls/Experiments/Several ways for each word]]
- [[How the vibes were tuned|Ballad Falls/Mood words and vibes/How the vibes were tuned]]
- [[How the words were tested|Ballad Falls/Mood words and vibes/How the words were tested]]
- [[Music, emotion and words|Background/Music, emotion and words]]
