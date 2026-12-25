# Joyful

**Joyful** is one of the 88 vibes of [[Ballad Falls]] and one of the ten [[mood words|Ballad Falls/Mood words and vibes]] of the pilot of December 2026. It is gladness that rises and spills over, with a bright lead that sings.

## The listener's expectation

Joy is close to happiness, but researchers treat it as an emotion of its own. A review by Watkins, Hutton and Emmons says that people feel it when they are connected, or connected again, to someone or something important.[1] So joyful music has an arrival in it. Something opens.

*Joyful* is also one of the 13 kinds of feeling that listeners in the United States and China found in music. It lies on a gradient with its neighbors, with no hard edge.[2] In MusicCaps, 30% of the captions with *joyful* say *emotional* or *passionate* (21% of all), 24% say *playful* or *fun* (6%), 19% say *folk* (6%) and 13% name a bell (5%). Slow music is rare there: 3%, against 11%.[3] One listener of the Song Describer Dataset heard "a joyful Christmas song or children's song featuring a bell melody".[4]

Mikey answered seven loops of a joyful album. A clear yes went to `wayfare` at 137 bpm. A "kind of" went to a harp in `glade` at 111 and a whistle in `bloom` at 118. A no, or nearly, went to a kalimba at 79, a fiddle in `tide` at 97, a prepared piano in a minor mode and a stab at 131.[5] So speed alone does not make joy, and neither does a bright mode alone.

## Four ways to sound joyful

These are proposals for the lab, made from the sources and the app's own parts. Nobody has judged them by ear as of 25 December 2026.

- **Running downhill.** A quick folk tune on whistle or fiddle, with a kit, that never looks back. Form: eight bars, with the tune at its highest near the end.

- **A fountain of harps.** Harp chords ripple under an ocarina or whistle, with small bells in the air. Choices: `glass`, for notes that ring out above the chord.

- **Bells across the valley.** Tubular bells carry the chords, and a lighter bell or a whistle sings on top. Form: a long phrase that ends in a full chord. Choices: none needed.

- **Sunrise over a beat.** A warm analog pad opens over a steady beat, and a bright lead rises from it. Choices: `padSweep`, and `lateFloor`, so that the beat arrives.

The table gives the same ways in the app's terms. The last two columns are measured, over 250 loops of each way: how many have a bar of twelve steps (6/8 or a waltz), and the room dial, where 0.50 is the middle of the catalog.

| Way | Profile | Tempo | Mode | Chords | Tune | Texture and kit | In twelve steps | Room |
|---|---|---|---|---|---|---|---|---|
| Running downhill | wayfare | 124 to 138 | ionian or mixolydian or lydian | the profile's own | whistle or fiddle | a kit | 17% | 0.30 |
| A fountain of harps | glade | 104 to 120 | lydian or ionian | harp | ocarina or harp or whistle | bells or chime, the profile's own kit | 60% | 0.70 |
| Bells across the valley | glade or shrine | 96 to 116 | ionian or majorPent | tubular | bell or celeste or whistle | a kit | 59% | 0.71 |
| Sunrise over a beat | halcyon | 112 to 128 | ionian or lydian | analogpad | analoglead or whistle | a kit | 0% | 0.70 |

A request draws each way today:

```
# Running downhill
style=wayfare,voice.melody=whistle|fiddle,scale=ionian|mixolydian|lydian,bpm=124-138,layer.drums=on
# A fountain of harps
style=glade,voice.chords=harp,voice.melody=ocarina|harp|whistle,voice.texture=bells|chime,scale=lydian|ionian,bpm=104-120
# Bells across the valley
style=glade|shrine,voice.chords=tubular,voice.melody=bell|celeste|whistle,scale=ionian|majorPent,bpm=96-116,layer.drums=on
# Sunrise over a beat
style=halcyon,voice.chords=analogpad,voice.melody=analoglead|whistle,scale=ionian|lydian,bpm=112-128,layer.drums=on
```

## The common thread

Each way has a bright, singing lead over full chords, a tempo above about 100, and an upward shape. The measured lift is 0.69 to 0.82 and the energy 0.62 to 0.91, both high. The room may be small or large. Something should arrive: a high note, a fuller chord or the beat.

## Faults that break the word

- A stab for the tune. Both the album and today's recipe say so.[5][6]
- A slow or halting tempo, even in a major mode.
- A flat line. If nothing rises, the loop is only happy.
- Chords with no third (`openFifths`), which are neither major nor minor.

## Near neighbors

- **[[happy|Ballad Falls/Mood words and vibes/Happy]]** is level and may be small. Joyful climbs.
- **[[merry|Ballad Falls/Mood words and vibes/Merry]]** is joy shared in a room, with a dance under it. By the dials, joyful and merry are the hardest pair of the ten to tell apart.
- **[[adventurous|Ballad Falls/Mood words and vibes/Adventurous]]** is as quick, but looks ahead. It allows shadow, and joy does not need a goal.
- **[[heartwarming|Ballad Falls/Mood words and vibes/Heartwarming]]** is the quiet side of joy. In a study of people moved by music, a sense of connection and joy went together, in sad and in glad pieces.[7] Features of strong, active sound helped only in the glad ones.

## Missing sounds

The app has no choir that a request can ask for, no brass and no group of clapping hands. A choir and brass would give the arrival that joy wants, as a way of its own.

## The word today

The recipe works in part. A program tells a joyful loop from one with no vibe 80 times in 100. The median is 111 bpm (99 with no vibe), 76% have a kit, 78% have a bright mode, and 32% give the tune to a whistle. Among the ten words the dials recognize 25% of joyful loops, and most of the rest go to its neighbors. By the dials, joyful and merry are told apart 62 times in 100.

The method and the full tables are on [[The mood pilot, measured|Ballad Falls/Mood words and vibes/The mood pilot, measured]].

## Sources

1. Watkins, Hutton and Emmons, "Joy and Well-Being", [George Mason University](https://wellbeing.gmu.edu/joy-and-well-being/).
2. Cowen, Fang, Sauter and Keltner (2020), told in [[Music, emotion and words|Background/Music, emotion and words]].
3. MusicCaps: about 5,500 clips described by musicians ([dataset](https://huggingface.co/datasets/google/MusicCaps)). Counted on 25 December 2026 in the captions and their lists of tags. A figure may count a small group of words, such as *playful*, *fun* and *quirky*.
4. The Song Describer Dataset: 1,106 captions written by listeners ([Zenodo](https://zenodo.org/records/10072001)).
5. Mikey's answers on the two word albums, 11 October 2026 (`docs/ALBUMS.md` at commit `75d5e94`). The results are told in [[How the vibes were tuned|Ballad Falls/Mood words and vibes/How the vibes were tuned]].
6. Today's recipe: `data/vibes.txt` in the balladfalls repo, December 2026.
7. Vuoskoski, Zickfeld, Alluri, Moorthigari and Seibt (2022), on feeling moved by music, *PLoS ONE* 17 ([doi](https://doi.org/10.1371/journal.pone.0261151)).

## See also

- [[Several ways for each word|Ballad Falls/Experiments/Several ways for each word]]
- [[How the vibes were tuned|Ballad Falls/Mood words and vibes/How the vibes were tuned]]
- [[How the words were tested|Ballad Falls/Mood words and vibes/How the words were tested]]
- [[Music, emotion and words|Background/Music, emotion and words]]
