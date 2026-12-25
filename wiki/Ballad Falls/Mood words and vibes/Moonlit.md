# Moonlit

**Moonlit** is one of the 88 vibes of [[Ballad Falls]] and one of the ten [[mood words|Ballad Falls/Mood words and vibes]] of the pilot of December 2026. It is a cool, silvery night with somebody awake in it.

## The listener's expectation

The word joined in October 2026 as one of the times of day: "cool, silvery night". The data is thin here. MusicCaps has only six captions with a moon or a night scene, too few to count. Readers rate *moonlit* 7.24 for pleasantness and 3.96 for arousal on a scale of 1 to 9: pleasant and calm, close to *peaceful* in arousal (4.38).[1]

Music has a form for the night, the nocturne. John Field's piano nocturnes have a static harmony, a left hand that repeats, a right hand that sings like a voice, and a pedal that holds the low bass notes. Clark links them to the light of northern nights: long, dark winter nights and pearl-colored summer evenings.[2]

Color helps too. In a study of music and icons, people called the blue icon calm (16% of their words) and cold (14%).[3] Moonlight is blue, pale and quiet.

## Four ways to sound moonlit

These are proposals for the lab, made from the sources and the app's own parts. Nobody has judged them by ear as of 25 December 2026.

- **Nocturne.** A piano tune that sings over slow, broken chords, with the pedal down. Form: phrases of four bars with rests between them. Choices: `pedalBass`.

- **Moon on water.** Harp, a flute and small waves, often in 6/8, like light that moves on a lake. Choices: `swellBass`.

- **Late-night keys.** A Rhodes and a slow, soft kit, in a room with one lamp. The city has a moon as well. Choices: `padWow` or `colorTone`.

- **Silver stillness.** A soft pad with celeste or music box, very slow, high and pale. Choices: `glass` and the long `arc`.

The table gives the same ways in the app's terms. The last two columns are measured, over 250 loops of each way: how many have a bar of twelve steps (6/8 or a waltz), and the room dial, where 0.50 is the middle of the catalog.

| Way | Profile | Tempo | Mode | Chords | Tune | Texture and kit | In twelve steps | Room |
|---|---|---|---|---|---|---|---|---|
| Nocturne | thaw | 54 to 70 | ionian or aeolian or dorian | piano or harp | piano | no kit | 22% | 0.98 |
| Moon on water | tide or glade | 60 to 78 | dorian or lydian or aeolian | harp | flute or panflute | waves, no kit | 72% | 0.57 |
| Late-night keys | dust or haven | 62 to 76 | dorian or aeolian or lydian | rhodes | sine or keys | a kit | 9% | 0.29 |
| Silver stillness | vapor | 44 to 56 | lydian or kumoi | softpad | celeste or musicbox | chime or bells, no kit | 0% | 0.86 |

A request draws each way today:

```
# Nocturne
style=thaw,voice.chords=piano|harp,voice.melody=piano,scale=ionian|aeolian|dorian,bpm=54-70,layer.drums=off
# Moon on water
style=tide|glade,voice.chords=harp,voice.melody=flute|panflute,voice.texture=waves,scale=dorian|lydian|aeolian,bpm=60-78,layer.drums=off
# Late-night keys
style=dust|haven,voice.chords=rhodes,voice.melody=sine|keys,scale=dorian|aeolian|lydian,bpm=62-76,layer.drums=on
# Silver stillness
style=vapor,voice.chords=softpad,voice.melody=celeste|musicbox,voice.texture=chime|bells,scale=lydian|kumoi,bpm=44-56,layer.drums=off
```

## The common thread

Each way is slow (50 to 69 bpm), quiet and sparse, with one clear voice above a still ground. The light comes from above: a high, thin sound over a dark space. The mode may be major or minor, but it is never sunny. The room may be huge, as in the nocturne, or close and warm, as with the late-night keys. All of them feel like a person who is alone and content with it.

## Faults that break the word

- Daylight: a whistle, a bright strum or a quick shaker.
- A crowd or a dance.
- Fear. A moonlit night is safe.
- No tune at all. Then it is only cold.

## Near neighbors

- **[[glacial|Ballad Falls/Mood words and vibes/Glacial]]** is the nearest. The dials tell the two apart 73 times in 100. Moonlit keeps a human tune, and its harmony moves like a song.
- **[[peaceful|Ballad Falls/Mood words and vibes/Peaceful]]** can be a morning. Moonlit cannot.
- **[[mysterious|Ballad Falls/Mood words and vibes/Mysterious]]** has a question in it. Moonlit only looks.

## Missing sounds

Nothing is badly missing. A texture of crickets could name the hour without a tune. No source asks for it, so it is only an idea.

## The word today

Moonlit is the second strongest word. A program tells it from a loop with no vibe 95 times in 100, and the dials recognize it among ten words 42% of the time. The median tempo is 68 bpm, 9% of the loops have a kit, and the piano plays 19% of the tunes. Two of its loops are also rather alike, at 0.87 of the catalog's distance. With the four ways this rises to 0.98, because of the lamp-lit room with a beat, which today's recipe almost forbids.[4]

The method and the full tables are on [[The mood pilot, measured|Ballad Falls/Mood words and vibes/The mood pilot, measured]].

## Sources

1. Ratings of words for pleasantness and arousal, 1 to 9, by Warriner, Kuperman and Brysbaert (2013), read from [the XANEW copy](https://github.com/JULIELab/XANEW).
2. Clark, on John Field's nocturnes and the Russian landscape, *Nineteenth-Century Music Review* ([doi](https://doi.org/10.1017/S1479409822000209)).
3. Schubert, Murari, Rodà, Canazza, Da Pos and De Poli (2019), on rating music with icons for color and temperature, *i-Perception* 10 ([doi](https://doi.org/10.1177/2041669519852643)).
4. Today's recipe: `data/vibes.txt` in the balladfalls repo, December 2026.

## See also

- [[Several ways for each word|Ballad Falls/Experiments/Several ways for each word]]
- [[How the vibes were tuned|Ballad Falls/Mood words and vibes/How the vibes were tuned]]
- [[How the words were tested|Ballad Falls/Mood words and vibes/How the words were tested]]
- [[Music, emotion and words|Background/Music, emotion and words]]
