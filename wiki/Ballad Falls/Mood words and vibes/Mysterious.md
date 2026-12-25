# Mysterious

**Mysterious** is one of the 88 vibes of [[Ballad Falls]] and one of the ten [[mood words|Ballad Falls/Mood words and vibes]] of the pilot of December 2026. Something is hidden, and the listener wants to know what it is.

## The listener's expectation

In MusicCaps, 53% of the captions with *mysterious* speak of film (17% of all), 41% say *suspense* or *tense* (3%), 32% say *eerie* or *haunting* (3%), and 31% say *medium tempo* (17%). A brass instrument is in 18% (10%), a harp in 9% (2%) and a cello in 9% (2%). Drums are rarer than usual.[1]

So people often use the word for fear. Ballad Falls should stay on the gentle side: its words are wholesome, but free to be strange. Readers see the same line. On a scale of 1 to 9 they rate *mysterious* 6.05 for pleasantness, above the middle, and *eerie* 3.40.[2] A mystery is pleasant, and an eerie place is not.

Dissonance can serve it. In a study of awe, more dissonance, up to a point, went with more awe, vastness and a changed sense of time. Consonance was the more pleasant.[3] Film music has its own way in: a minor chord and then a major chord a fourth above it, at the door of a wondrous place.[4]

## Five ways to sound mysterious

These are proposals for the lab, made from the sources and the app's own parts. Nobody has judged them by ear as of 25 December 2026.

- **Voices in the fog.** Held voices from the pool of `hollow` behind wind or a slow swell. The words cannot be made out. Choices: the long `arc`.

- **Old clockwork.** A prepared piano or celeste ticks in a small room, in a crooked minor mode. Form: a short loop that seems to miss a step. Choices: `dottedPulse` where there is a kit.

- **Temple at dusk.** A low bell in a Japanese pentatonic mode, with long silences. Form: more rest than sound. Choices: `openFifths`.

- **Dream logic.** Whole-tone or lydian dominant chords float with no home, under a sine or celeste. Choices: `padSweep`.

- **Creeping pulse.** A soft steady beat, a dark pad and a few high notes, as of somebody on tiptoe. Choices: `tunedKick` and `pedalBass`.

The table gives the same ways in the app's terms. The last two columns are measured, over 250 loops of each way: how many have a bar of twelve steps (6/8 or a waltz), and the room dial, where 0.50 is the middle of the catalog.

| Way | Profile | Tempo | Mode | Chords | Tune | Texture and kit | In twelve steps | Room |
|---|---|---|---|---|---|---|---|---|
| Voices in the fog | hollow | 50 to 68 | dorian or aeolian or kumoi | the profile's own | the profile's own | swell or wind, the profile's own kit | 21% | 0.86 |
| Old clockwork | clockwork | 58 to 78 | harmonicMinor or dorianSharp4 or phrygian | the profile's own | prepared or celeste | the profile's own kit | 35% | 0.40 |
| Temple at dusk | shrine | 44 to 60 | hirajoshi or insen | the profile's own | templebell or sine | no kit | 26% | 0.91 |
| Dream logic | vapor or thaw | 48 to 64 | wholeTone or lydianDominant | the profile's own | sine or celeste | no kit | 12% | 0.94 |
| Creeping pulse | undertow | 84 to 104 | phrygian or dorian or aeolian | analogpad or pad | sine or bell | a kit | 0% | 0.48 |

A request draws each way today:

```
# Voices in the fog
style=hollow,voice.texture=swell|wind,scale=dorian|aeolian|kumoi,bpm=50-68
# Old clockwork
style=clockwork,voice.melody=prepared|celeste,scale=harmonicMinor|dorianSharp4|phrygian,bpm=58-78
# Temple at dusk
style=shrine,voice.melody=templebell|sine,scale=hirajoshi|insen,bpm=44-60,layer.drums=off
# Dream logic
style=vapor|thaw,voice.melody=sine|celeste,scale=wholeTone|lydianDominant,bpm=48-64,layer.drums=off
# Creeping pulse
style=undertow,voice.chords=analogpad|pad,voice.melody=sine|bell,scale=phrygian|dorian|aeolian,bpm=84-104,layer.drums=on
```

## The common thread

Something is always held back. The tune asks and does not answer: it stops on a note that is not home. The modes are uncommon, and the notes are few. The oddness dial is the highest of the ten words today (0.69), and lift is the lowest (0.24). The room may be huge or tiny. The energy may even be middling, if the beat is soft.

## Faults that break the word

- A plain major chord that settles everything.
- A tune that repeats until nobody wonders any more.
- Horror: loud shocks, or harsh dissonance.
- A bounce in the bass.

## Near neighbors

- **[[glacial|Ballad Falls/Mood words and vibes/Glacial]]** is large and has no secret.
- **[[moonlit|Ballad Falls/Mood words and vibes/Moonlit]]** is calm and clear. One uncommon mode can turn moonlit into mysterious.
- **[[adventurous|Ballad Falls/Mood words and vibes/Adventurous]]** goes to find out. Mysterious stays at the door.
- **[[peaceful|Ballad Falls/Mood words and vibes/Peaceful]]** is at rest. The dials tell the two apart 76 times in 100.

## Missing sounds

The captions name a cello and low brass, and the app has neither. Vowel and choir voices exist, but a request cannot name them.

## The word today

The word moves the sum of a loop, but no single part of it. A program tells it from a loop with no vibe 88 times in 100, and the dials recognize it among ten words 45% of the time. Only 10% of the loops are in a bright mode (51% with no vibe). But the top profile, `clockwork`, leads just 10%, the median tempo is 83 bpm, and the fiddle is still the most common tune, at 11%. So a listener may hear a dark loop, and not a mystery.

The method and the full tables are on [[The mood pilot, measured|Ballad Falls/Mood words and vibes/The mood pilot, measured]].

## Sources

1. MusicCaps: about 5,500 clips described by musicians ([dataset](https://huggingface.co/datasets/google/MusicCaps)). Counted on 25 December 2026 in the captions and their lists of tags. A figure may count a small group of words, such as *playful*, *fun* and *quirky*.
2. Ratings of words for pleasantness and arousal, 1 to 9, by Warriner, Kuperman and Brysbaert (2013), read from [the XANEW copy](https://github.com/JULIELab/XANEW).
3. Wilson, Braaten and Coluzzi (2026), on dissonance and awe, *Frontiers in Psychology* 17 ([doi](https://doi.org/10.3389/fpsyg.2026.1767623)).
4. Patrick (2023), "Into Wondrous Realms with Two Triads", *Intégral* 36, pages 235 to 245 ([PDF](https://theory.esm.rochester.edu/integral/wp-content/uploads/2023/05/Integral_Vol36_Patrick.pdf)).

## See also

- [[Several ways for each word|Ballad Falls/Experiments/Several ways for each word]]
- [[How the vibes were tuned|Ballad Falls/Mood words and vibes/How the vibes were tuned]]
- [[How the words were tested|Ballad Falls/Mood words and vibes/How the words were tested]]
- [[Music, emotion and words|Background/Music, emotion and words]]
