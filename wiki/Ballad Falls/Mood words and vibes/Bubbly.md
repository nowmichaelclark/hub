# Bubbly

**Bubbly** is one of the 88 vibes of [[Ballad Falls]] and one of the ten [[mood words|Ballad Falls/Mood words and vibes]] of the pilot of December 2026. It is made of small, round sounds that pop up and vanish.

## The listener's expectation

The word has two sides: real bubbles, and a bubbly person. In MusicCaps only five captions use it, too few to count. Three of them mention water.[1] In the Song Describer Dataset one listener wrote of "bubbly synthetic sound effects", and another of a "bubbly bass synth".[2] On a scale of 1 to 9, readers rate *bubbly* 6.90 for pleasantness and 4.77 for arousal: pleasant, and calmer than *happy* (6.05).[3]

The physics says what makes a sound bubbly. The sound of a liquid comes mainly from bubbles that ring as they vibrate.[4] Each one is a short tone, and a smaller bubble has a higher pitch. The changes of pitch matter to the ear. A common model makes the pitch rise as the bubble nears the surface.[5]

When the vibe joined in October 2026, its picture was the *Analogue Bubblebath* side of Aphex Twin.

## Four ways to sound bubbly

These are proposals for the lab, made from the sources and the app's own parts. Nobody has judged them by ear as of 25 December 2026.

- **Fizzing synth.** A round Moog or plucked tune in quick notes, over a light beat, with drops around it. Choices: `dottedPulse` or `tripletKit`.

- **Wood and water.** Marimba and kalimba over a stream, drier and slower, with no need of a kit. Form: four bars of short figures that answer each other.

- **Under the water.** A soft, filtered pad that opens and closes, with a sine tune that rises through it. Choices: `padSweep` at its widest (in the request).

- **Popping clockwork.** A prepared piano or music box, with uneven little pops in a small room. Choices: `glass`.

The table gives the same ways in the app's terms. The last two columns are measured, over 250 loops of each way: how many have a bar of twelve steps (6/8 or a waltz), and the room dial, where 0.50 is the middle of the catalog.

| Way | Profile | Tempo | Mode | Chords | Tune | Texture and kit | In twelve steps | Room |
|---|---|---|---|---|---|---|---|---|
| Fizzing synth | bloom | 96 to 116 | ionian or lydian or majorPent | the profile's own | moog or pluck | drops, a kit | 40% | 0.30 |
| Wood and water | grove | 84 to 104 | majorPent or lydian | marimba or harp | kalimba or marimba | drops, the profile's own kit | 38% | 0.44 |
| Under the water | halcyon | 76 to 92 | lydian or ionian or dorian | the profile's own | sine or pluck | drops, the profile's own kit | 0% | 0.71 |
| Popping clockwork | clockwork | 80 to 96 | ionian or lydian or majorPent | the profile's own | prepared or musicbox | drops, the profile's own kit | 43% | 0.42 |

A request draws each way today:

```
# Fizzing synth
style=bloom,voice.melody=moog|pluck,voice.texture=drops,scale=ionian|lydian|majorPent,bpm=96-116,layer.drums=on
# Wood and water
style=grove,voice.chords=marimba|harp,voice.melody=kalimba|marimba,voice.texture=drops,scale=majorPent|lydian,bpm=84-104
# Under the water
style=halcyon,voice.melody=sine|pluck,voice.texture=drops,padSweep=wide,scale=lydian|ionian|dorian,bpm=76-92
# Popping clockwork
style=clockwork,voice.melody=prepared|musicbox,voice.texture=drops,scale=ionian|lydian|majorPent,bpm=80-96
```

## The common thread

Every way has many short, round, pitched notes with gaps between them. The attack is soft, but clear. The notes come in small uneven bunches, not in a strict row. The register is middle to high, and the mode is mostly bright. The tempo may be anything from 76 to 116. Bubbly is the only word of the ten that is more about the sound than about the feeling.

## Faults that break the word

- Long, held notes in the tune.
- A buzzing, sawtooth edge. A bubble is round.
- A heavy kick on every beat, which flattens the pops.
- A dark mode with a big room.

## Near neighbors

- **[[happy|Ballad Falls/Mood words and vibes/Happy]]** can use the same tempo and mode, but may be all chords and whistle. Take the pops out of a bubbly loop and it is only happy.
- **[[joyful|Ballad Falls/Mood words and vibes/Joyful]]** sings in long lines. Bubbly speaks in short ones.
- **[[merry|Ballad Falls/Mood words and vibes/Merry]]** has square phrases and feet on the floor. Bubbly floats and slips.

## Missing sounds

The app has no bubble with a pitch. Its `drops` texture is noise through a narrow filter. A short sine tone whose pitch rises a little, at random times and in the key of the loop, would be the word's own sound. The research on liquid sound gives the recipe.[4][5]

## The word today

The recipe is clear in the details and mild in the whole. A program that sees every setting tells a bubbly loop from one with no vibe 86 times in 100. With the dials alone it is 73. `bloom` leads 27% of the loops, and a Moog plays 18% of the tunes. The tempo does not move (99 bpm), and the dials recognize the word among ten in 34% of loops. So the parts of the word are there, and the ear may still hear only a happy loop.

The method and the full tables are on [[The mood pilot, measured|Ballad Falls/Mood words and vibes/The mood pilot, measured]].

## Sources

1. MusicCaps: about 5,500 clips described by musicians ([dataset](https://huggingface.co/datasets/google/MusicCaps)). Counted on 25 December 2026 in the captions and their lists of tags. A figure may count a small group of words, such as *playful*, *fun* and *quirky*.
2. The Song Describer Dataset: 1,106 captions written by listeners ([Zenodo](https://zenodo.org/records/10072001)).
3. Ratings of words for pleasantness and arousal, 1 to 9, by Warriner, Kuperman and Brysbaert (2013), read from [the XANEW copy](https://github.com/JULIELab/XANEW).
4. Moss, Yeh, Hong, Lin and Manocha, "Sounding Liquids" ([PDF](https://gamma.cs.unc.edu/SoundingLiquids/soundingliquids.pdf)).
5. Langlois, Zheng and James (2016), "Toward Animating Water with Complex Acoustic Bubbles" ([doi](https://doi.org/10.1145/2897824.2925904)).

## See also

- [[Several ways for each word|Ballad Falls/Experiments/Several ways for each word]]
- [[How the vibes were tuned|Ballad Falls/Mood words and vibes/How the vibes were tuned]]
- [[How the words were tested|Ballad Falls/Mood words and vibes/How the words were tested]]
- [[Music, emotion and words|Background/Music, emotion and words]]
