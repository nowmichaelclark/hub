# Peaceful

**Peaceful** is one of the 88 vibes of [[Ballad Falls]] and one of the ten [[mood words|Ballad Falls/Mood words and vibes]] of the pilot of December 2026. In Mikey's words, it is content and moves gently.

## The listener's expectation

Mikey told it apart from *serene* on 28 September 2026: "*Serene* is still and wide; *peaceful* is content and moving gently."[1] So a peaceful loop is not frozen.

In MusicCaps, 78% of the captions with *peaceful* say *relaxing*, *calm* or *soothing* (8% of all), 40% *slow* (11%), 28% name an acoustic guitar (10%), 15% a harp (2%) and 15% a bell (5%). Drums are in only 15%, against 33%.[2]

In a controlled test, a slower tempo did most to make music sound peaceful, then softer playing and a softer tone, then a higher register. The major mode helped only a little (0.05 of the variation, against 0.48 for happy).[3] So peace is a matter of touch, not of a bright scale. In the same test, *peaceful* was almost the opposite of *scary*, and only loosely tied to *happy*.[3]

Readers rate *peaceful* 8.00 for pleasantness and 4.38 for arousal on a scale of 1 to 9.[4]

## Four ways to sound peaceful

These are proposals for the lab, made from the sources and the app's own parts. Nobody has judged them by ear as of 25 December 2026.

- **Morning garden.** Harp or kalimba with a small, light tune in a pentatonic mode, at an easy pace. Form: eight bars that breathe, with no kit.

- **Quiet room.** A Rhodes and a sine tune, slow and close, as if played for nobody. Choices: `padWow`, lightly.

- **Slow river.** A guitar or harp in 6/8 with an ocarina and waves. It flows, but never pushes. Choices: `swellBass`.

- **Evening bells.** Temple bells far apart over open fifths, in a very large space. Choices: `openFifths` (in the request).

The table gives the same ways in the app's terms. The last two columns are measured, over 250 loops of each way: how many have a bar of twelve steps (6/8 or a waltz), and the room dial, where 0.50 is the middle of the catalog.

| Way | Profile | Tempo | Mode | Chords | Tune | Texture and kit | In twelve steps | Room |
|---|---|---|---|---|---|---|---|---|
| Morning garden | grove | 66 to 80 | majorPent or yo or ionian | harp or kalimba | kalimba or musicbox | no kit | 40% | 0.42 |
| Quiet room | haven | 50 to 62 | ionian or lydian or majorPent | rhodes | rhodes or sine | the profile's own kit | 24% | 0.10 |
| Slow river | tide | 84 to 96 | ionian or mixolydian | nylon or harp | ocarina or flute | waves, no kit | 100% | 0.53 |
| Evening bells | shrine | 46 to 58 | majorPent or kumoi or yo | the profile's own | templebell or kalimba | no kit | 27% | 0.93 |

A request draws each way today:

```
# Morning garden
style=grove,voice.chords=harp|kalimba,voice.melody=kalimba|musicbox,scale=majorPent|yo|ionian,bpm=66-80,layer.drums=off
# Quiet room
style=haven,voice.chords=rhodes,voice.melody=rhodes|sine,scale=ionian|lydian|majorPent,bpm=50-62
# Slow river
style=tide,voice.chords=nylon|harp,voice.melody=ocarina|flute,voice.texture=waves,scale=ionian|mixolydian,bpm=84-96,layer.drums=off
# Evening bells
style=shrine,voice.melody=templebell|kalimba,openFifths=on,scale=majorPent|kumoi|yo,bpm=46-58,layer.drums=off
```

## The common thread

Every way has a soft attack, a steady and gentle motion, and no sudden change. Nothing asks for attention. The energy dial is low (0.07 to 0.41). The room, the tempo (52 to 89 bpm) and the mode are free, and so the ways can be quite different.

## Faults that break the word

- A kick or a snare with a hard edge.
- A sudden fill, a drop or a loud entry.
- Unresolved, sour notes.
- Total stillness. That is serene, or glacial.

## Near neighbors

- **[[heartwarming|Ballad Falls/Mood words and vibes/Heartwarming]]** is the nearest by the dials (68 times in 100). It is about people and closeness. Peaceful needs nobody.
- **[[moonlit|Ballad Falls/Mood words and vibes/Moonlit]]** and **[[glacial|Ballad Falls/Mood words and vibes/Glacial]]** are colder and larger.
- **[[happy|Ballad Falls/Mood words and vibes/Happy]]** is brighter and has more bounce.

## Missing sounds

Nothing is missing for these four ways. A bird or a light breeze over leaves would suit the garden, where the app has waves and wind.

## The word today

Peaceful moves a loop very little. A program tells it from a loop with no vibe 71 times in 100, second lowest after happy, and the dials recognize it among ten words 10% of the time, which is a pure guess. The median tempo is 86 bpm, 47% of the loops still have a kit, and the top profile is `tide`, at 13%. The recipe has mild leans and no lean at all for the tune's voice.[5] So the fiddle still leads the tunes, at 12%, as it does with no vibe.

The method and the full tables are on [[The mood pilot, measured|Ballad Falls/Mood words and vibes/The mood pilot, measured]].

## Sources

1. Mikey's words: `docs/MOODS.md` in the balladfalls repo, "Decided", 28 September and 25 December 2026.
2. MusicCaps: about 5,500 clips described by musicians ([dataset](https://huggingface.co/datasets/google/MusicCaps)). Counted on 25 December 2026 in the captions and their lists of tags. A figure may count a small group of words, such as *playful*, *fun* and *quirky*.
3. Eerola, Friberg and Bresin (2013), a test of six musical cues on 200 examples, *Frontiers in Psychology* 4 ([doi](https://doi.org/10.3389/fpsyg.2013.00487)).
4. Ratings of words for pleasantness and arousal, 1 to 9, by Warriner, Kuperman and Brysbaert (2013), read from [the XANEW copy](https://github.com/JULIELab/XANEW).
5. Today's recipe: `data/vibes.txt` in the balladfalls repo, December 2026.

## See also

- [[Several ways for each word|Ballad Falls/Experiments/Several ways for each word]]
- [[How the vibes were tuned|Ballad Falls/Mood words and vibes/How the vibes were tuned]]
- [[How the words were tested|Ballad Falls/Mood words and vibes/How the words were tested]]
- [[Music, emotion and words|Background/Music, emotion and words]]
