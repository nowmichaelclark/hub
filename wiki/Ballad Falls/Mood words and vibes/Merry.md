# Merry

**Merry** is one of the 88 vibes of [[Ballad Falls]] and one of the ten [[mood words|Ballad Falls/Mood words and vibes]] of the pilot of December 2026. It is gladness in company: a dance, a feast or a season.

## The listener's expectation

Mikey gave the word its width on 25 December 2026. Merry can sound "a bit like christmas music perhaps", which itself has "quite a wide range of feelings and sounds".[1]

The captions show both sides. In MusicCaps, among those with *merry*, *jolly* or *festive*, 36% say *folk* (6% of all), 45% say *fast* (22%), 27% say *dance* (11%), 23% name a bell (5%), 16% a violin or a fiddle (5%) and 11% an accordion (2%). In the 56 captions with *Christmas*, 36% name a bell, 34% a piano, 20% children and 14% a choir. Four name a sleigh.[2] In MTG-Jamendo, tracks tagged *christmas* also carry the tags *bell*, *children* and *harp* far more often than the rest.[3]

Joe Bennett studied the most-streamed Christmas songs. The Franklin Institute reports sleigh bells in 49% of them and a median tempo of 115 bpm.[4] In a CBS News interview he says "more than 65%", and that about 98% of the songs are in a major key.[5] The two sources do not agree on the sleigh bells, but both put them near the center. Mental Floss names sleigh bells, tubular bells and the glockenspiel.[6] Bennett explains the sleigh bells' steady eight to the bar by trotting horses.[5]

## Four ways to sound merry

These are proposals for the lab, made from the sources and the app's own parts. Nobody has judged them by ear as of 25 December 2026.

- **Village dance.** Fiddle or whistle over accordion or guitar, in 6/8, with feet on a wooden floor. Form: two short halves that answer each other. Choices: `swellBass` would spoil it.

- **Bells in the snow.** Celeste, music box and small bells over a harp, in a plain major mode, at the tempo of a Christmas song. Choices: `glass`, for more ringing notes.

- **Music box.** A wound-up box alone in a room: slow, small, with no kit. Form: four bars, exactly repeated, as a box repeats.

- **Warm tavern.** Accordion chords, a plucked bass and an unhurried tune, a little swung. Choices: `tripletKit`, where the loop is in 4/4 with a kit.

The table gives the same ways in the app's terms. The last two columns are measured, over 250 loops of each way: how many have a bar of twelve steps (6/8 or a waltz), and the room dial, where 0.50 is the middle of the catalog.

| Way | Profile | Tempo | Mode | Chords | Tune | Texture and kit | In twelve steps | Room |
|---|---|---|---|---|---|---|---|---|
| Village dance | tide | 112 to 140 | mixolydian or ionian | accordion or nylon | fiddle or whistle | a kit | 93% | 0.52 |
| Bells in the snow | glade | 104 to 120 | ionian | harp or musicbox | celeste or musicbox or bell | bells or chime, a kit | 62% | 0.68 |
| Music box | clockwork | 66 to 84 | ionian or majorPent | musicbox | musicbox or celeste | no kit | 40% | 0.44 |
| Warm tavern | wayfare or tide | 92 to 110 | mixolydian or ionian | accordion | accordion or panflute or marimba | the profile's own kit | 56% | 0.42 |

A request draws each way today:

```
# Village dance
style=tide,voice.chords=accordion|nylon,voice.melody=fiddle|whistle,scale=mixolydian|ionian,bpm=112-140,layer.drums=on
# Bells in the snow
style=glade,voice.chords=harp|musicbox,voice.melody=celeste|musicbox|bell,voice.texture=bells|chime,scale=ionian,bpm=104-120,layer.drums=on
# Music box
style=clockwork,voice.chords=musicbox,voice.melody=musicbox|celeste,scale=ionian|majorPent,bpm=66-84,layer.drums=off
# Warm tavern
style=wayfare|tide,voice.chords=accordion,voice.melody=accordion|panflute|marimba,voice.bass=pluckbass,scale=mixolydian|ionian,bpm=92-110
```

## The common thread

Each way has a plain major or mixolydian mode, a tune with a clear, square phrase, and a sense of people near. Bells, a squeezebox or a fiddle carry the character. The oddness dial is the lowest of the ten words (0.31 today). Merry is familiar on purpose. Tempo is free: the music box sits at 75 bpm and the dance at 128.

## Faults that break the word

- Strange modes and rare chords. Merry should be easy to join.
- A long, soft tune with no edges.
- A deep sub bass or a hard electronic kick.
- Quoting a carol. The loop may sound like the season, but every tune stays its own.

## Near neighbors

- **[[joyful|Ballad Falls/Mood words and vibes/Joyful]]** soars alone. Merry stamps its feet with others.
- **[[happy|Ballad Falls/Mood words and vibes/Happy]]** is a mood that one person can have. On a scale of 1 to 9, readers rate *merry* calmer (4.57 for arousal) than *happy* (6.05) and *jolly* (5.95).[7] That leaves room for the music box and the tavern.
- **[[adventurous|Ballad Falls/Mood words and vibes/Adventurous]]** uses the same fiddle, but goes away from the village.
- **[[heartwarming|Ballad Falls/Mood words and vibes/Heartwarming]]** has the same warmth with less noise.

## Missing sounds

Sleigh bells are the clearest gap. The hand kit has a tambourine, which is near, but is a different sound. A choir cannot be requested. There is no group of clapping hands. A tubular bell does exist, as a chord voice and in some tunes.

## The word today

The queue said that merry is "always" the fiddle, the whistle and 6/8. Measured, it is a strong lean: the tune is a fiddle in 28% of loops, and 61% have a bar of twelve steps (40% with no vibe). The most common profile is `tide`, at 24%. A program tells a merry loop from one with no vibe 75 times in 100, and from a joyful one, by the dials, 62 times in 100. The way that is missing is the Christmas one. The recipe names no bell, no celeste and no music box.[8]

The method and the full tables are on [[The mood pilot, measured|Ballad Falls/Mood words and vibes/The mood pilot, measured]].

## Sources

1. Mikey's words: `docs/MOODS.md` in the balladfalls repo, "Decided", 28 September and 25 December 2026.
2. MusicCaps: about 5,500 clips described by musicians ([dataset](https://huggingface.co/datasets/google/MusicCaps)). Counted on 25 December 2026 in the captions and their lists of tags. A figure may count a small group of words, such as *playful*, *fun* and *quirky*.
3. MTG-Jamendo: 55,609 tracks with tags from the people who uploaded them ([GitHub](https://github.com/MTG/mtg-jamendo-dataset)). Counted on 25 December 2026.
4. The Franklin Institute, on Joe Bennett's count of the most-streamed Christmas songs ([page](https://fi.edu/en/science-just-created-ultimate-christmas-song)).
5. CBS News, an interview with Joe Bennett ([page](https://www.cbsnews.com/news/what-makes-for-a-great-christmas-song)).
6. Mental Floss, on why Christmas music sounds so distinct ([page](https://www.mentalfloss.com/holidays/christmas/why-christmas-music-sounds-so-christmassy)).
7. Ratings of words for pleasantness and arousal, 1 to 9, by Warriner, Kuperman and Brysbaert (2013), read from [the XANEW copy](https://github.com/JULIELab/XANEW).
8. Today's recipe: `data/vibes.txt` in the balladfalls repo, December 2026.

## See also

- [[Several ways for each word|Ballad Falls/Experiments/Several ways for each word]]
- [[How the vibes were tuned|Ballad Falls/Mood words and vibes/How the vibes were tuned]]
- [[How the words were tested|Ballad Falls/Mood words and vibes/How the words were tested]]
- [[Music, emotion and words|Background/Music, emotion and words]]
