# Adventurous

**Adventurous** is one of the 88 vibes of [[Ballad Falls]] and one of the ten [[mood words|Ballad Falls/Mood words and vibes]] of the pilot of December 2026. It is the feeling of setting out: forward, open and curious, with some risk ahead.

## The listener's expectation

People use the word for pictures more than for songs. Among the 66 MusicCaps captions with it, 52% speak of film, as in *cinematic* or *movie* (17% of all), 32% name a *game* (4%), 24% an orchestra (5%) and 14% a flute (4%). The tempo is often called medium: 36%, against 17%.[1] In MTG-Jamendo, the tag *adventure* goes with *action*, *drama*, *travel*, *nature* and *epic*, and 24% of its tracks are *orchestral*.[2] One listener of the Song Describer Dataset heard adventure in "bells, flutes, strings, and choir".[3] So adventure is not only speed.

Heroic-sounding music leads people's thoughts to activity and motivation, and to words like *hero* and *strength*.[4] Film music has chords for the threshold. Morgan Patrick describes a move from a minor chord to the major chord a fourth above, which accompanies characters as they enter wondrous realms. He also reports that Frank Lehman linked a related move to "adventure".[5] In the app, the dorian mode holds that first move, and `cinder` plays it already.

Readers rate *adventurous* 6.67 for arousal on a scale of 1 to 9, the highest of the eight words of the pilot that have a rating.[6]

## Four ways to sound adventurous

These are proposals for the lab, made from the sources and the app's own parts. Nobody has judged them by ear as of 25 December 2026.

- **Open road.** A quick folk loop with a panflute or fiddle and a kit that walks fast. Form: a loop of eight bars or more. Choices: `lateFloor`, so that the band joins on the way.

- **Out to sea.** A swinging 6/8 with accordion or harp, waves, and a dorian or mixolydian tune. Choices: `swellBass`, like a long wave.

- **Volcano island.** Hot and quick, with a guitar, a flute or fiddle, and a mode with danger in it. Choices: `floorDrop`.

- **Into the unknown.** A slow walk into a wide place: harp and ocarina in a lydian or raised-fourth mode. Form: the arc of a long piece. Choices: the long `arc`.

The table gives the same ways in the app's terms. The last two columns are measured, over 250 loops of each way: how many have a bar of twelve steps (6/8 or a waltz), and the room dial, where 0.50 is the middle of the catalog.

| Way | Profile | Tempo | Mode | Chords | Tune | Texture and kit | In twelve steps | Room |
|---|---|---|---|---|---|---|---|---|
| Open road | wayfare | 116 to 138 | mixolydian or ionian | the profile's own | panflute or fiddle | a kit | 22% | 0.28 |
| Out to sea | tide | 112 to 138 | dorian or mixolydian | accordion or harp | fiddle or whistle | waves, the profile's own kit | 89% | 0.53 |
| Volcano island | cinder | 124 to 146 | phrygianDominant or harmonicMinor or dorian | nylon | panflute or fiddle | a kit | 82% | 0.22 |
| Into the unknown | glade | 76 to 98 | lydian or dorianSharp4 or lydianDominant | harp | ocarina or flute | the profile's own kit | 61% | 0.64 |

A request draws each way today:

```
# Open road
style=wayfare,voice.melody=panflute|fiddle,scale=mixolydian|ionian,bpm=116-138,layer.drums=on
# Out to sea
style=tide,voice.chords=accordion|harp,voice.melody=fiddle|whistle,voice.texture=waves,scale=dorian|mixolydian,bpm=112-138
# Volcano island
style=cinder,voice.chords=nylon,voice.melody=panflute|fiddle,scale=phrygianDominant|harmonicMinor|dorian,bpm=124-146,layer.drums=on
# Into the unknown
style=glade,voice.chords=harp,voice.melody=ocarina|flute,scale=lydian|dorianSharp4|lydianDominant,bpm=76-98
```

## The common thread

Every way moves toward something. The phrases are long, the bass walks or rolls, and the tune leaps instead of turning in place. The harmony leaves home and does not hurry back. Mode and speed are free: the median tempo runs from 87 to 135 bpm, and lift from 0.16 to 0.76. No other word of the ten has ways with so wide a spread of lift.

## Faults that break the word

- Four bars that only turn in a circle.
- A small, close room.
- Comfort. A music box or a lullaby stays at home.
- Fear without curiosity. Then the loop is only tense.

## Near neighbors

- **[[joyful|Ballad Falls/Mood words and vibes/Joyful]]** has arrived. Adventurous is on the way.
- **[[merry|Ballad Falls/Mood words and vibes/Merry]]** shares its fiddle and its speed, and today it is the hardest neighbor: the dials tell them apart 66 times in 100, the same as for joyful.
- **[[mysterious|Ballad Falls/Mood words and vibes/Mysterious]]** holds back and waits. Adventurous walks in.

## Missing sounds

The captions ask for an orchestra: brass or a horn for the call, bowed strings that push, and a large drum such as a taiko. The app has none of the three as an instrument that a request can name.

## The word today

Today the word has one picture, the open road. `wayfare` leads 24% of the loops, the fiddle plays 28% of the tunes, the median tempo is 123 bpm and 78% have a kit. A program tells it from a loop with no vibe 78 times in 100, and the dials recognize it among ten words 24% of the time. The recipe has no leans for a mode, so nothing asks for the wonder or the danger.[7]

The method and the full tables are on [[The mood pilot, measured|Ballad Falls/Mood words and vibes/The mood pilot, measured]].

## Sources

1. MusicCaps: about 5,500 clips described by musicians ([dataset](https://huggingface.co/datasets/google/MusicCaps)). Counted on 25 December 2026 in the captions and their lists of tags. A figure may count a small group of words, such as *playful*, *fun* and *quirky*.
2. MTG-Jamendo: 55,609 tracks with tags from the people who uploaded them ([GitHub](https://github.com/MTG/mtg-jamendo-dataset)). Counted on 25 December 2026.
3. The Song Describer Dataset: 1,106 captions written by listeners ([Zenodo](https://zenodo.org/records/10072001)).
4. Koelsch, Bashevkin, Kristensen, Tvedt and Jentschke (2019), on heroic and sad music and thoughts, *Scientific Reports* 9 ([doi](https://doi.org/10.1038/s41598-019-46266-w)).
5. Patrick (2023), "Into Wondrous Realms with Two Triads", *Intégral* 36, pages 235 to 245 ([PDF](https://theory.esm.rochester.edu/integral/wp-content/uploads/2023/05/Integral_Vol36_Patrick.pdf)).
6. Ratings of words for pleasantness and arousal, 1 to 9, by Warriner, Kuperman and Brysbaert (2013), read from [the XANEW copy](https://github.com/JULIELab/XANEW).
7. Today's recipe: `data/vibes.txt` in the balladfalls repo, December 2026.

## See also

- [[Several ways for each word|Ballad Falls/Experiments/Several ways for each word]]
- [[How the vibes were tuned|Ballad Falls/Mood words and vibes/How the vibes were tuned]]
- [[How the words were tested|Ballad Falls/Mood words and vibes/How the words were tested]]
- [[Music, emotion and words|Background/Music, emotion and words]]
