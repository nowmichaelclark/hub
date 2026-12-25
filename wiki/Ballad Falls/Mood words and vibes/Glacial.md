# Glacial

**Glacial** is one of the 88 vibes of [[Ballad Falls]] and one of the ten [[mood words|Ballad Falls/Mood words and vibes]] of the pilot of December 2026. It is cold, vast and very slow, as if the music moved by its own weight.

## The listener's expectation

Mikey designed the vibe on 26 October 2026, and he used it to explain the whole pilot: "There isn't one particular thing that makes a track glacial and two tracks can sound completely different from each other in every way but still feel glacial."[1]

Few people write the word itself about music. MusicCaps has 19 captions with *glacial*, *icy*, *cold* or *winter*. In those, 42% say *cinematic* (17% of all), 26% name a bell (5%), 16% mention a high pitch (5%) and 16% mallets (2%). The numbers are small, so they are only a hint.[2] A listener of the Song Describer Dataset heard "a dark but peaceful feeling, of a winter forest at noon in the North", and another "an iridescent bell-like chime", "like birdsong frozen in ice".[3]

Music can sound cold. In a study with 144 people, music was rated consistently on icons for color and temperature.[4] Vaughan Williams painted an Antarctic waste with xylophone, piano, harp, wordless voices and a wind machine.[5] That is one cold scene with bright, struck sounds in it, not only pads.

A second study found that more dissonance, up to a point, went with more awe, a sense of vastness and a changed sense of time.[6] A little roughness can belong to the word.

## Five ways to sound glacial

These are proposals for the lab, made from the sources and the app's own parts. Nobody has judged them by ear as of 25 December 2026.

- **Ice field.** A soft pad with no third, a plain sine tune and wind. Almost nothing happens. Choices: `openFifths` (in the request), `wash` and the long `arc`.

- **Light through ice.** Single piano or celeste notes in a very large room, bright and far apart. Form: long rests between phrases. Choices: `glass`.

- **Under the glacier.** A dark pad with slow, low bells, as heard from below. Choices: `swellBass`, for a bass that breathes in.

- **Slow choir.** Held voices from the pool of `hollow`, wide and close to still. Form: chords of four bars or more. Choices: `widePad`.

- **Far-off pulse.** A soft, steady thump under a pad that opens and closes. The beat is quick, but the harmony hardly moves. Choices: `arc` (in the request) and `tunedKick`.

The table gives the same ways in the app's terms. The last two columns are measured, over 250 loops of each way: how many have a bar of twelve steps (6/8 or a waltz), and the room dial, where 0.50 is the middle of the catalog.

| Way | Profile | Tempo | Mode | Chords | Tune | Texture and kit | In twelve steps | Room |
|---|---|---|---|---|---|---|---|---|
| Ice field | vapor | 40 to 52 | the profile's own | softpad or pad | sine | wind, no kit | 0% | 0.90 |
| Light through ice | thaw | 50 to 62 | lydian or majorPent or kumoi | the profile's own | piano or celeste or musicbox | chime or swell, no kit | 19% | 0.97 |
| Under the glacier | shrine | 42 to 52 | aeolian or kumoi or dorian | pad or softpad | templebell or tubular | no kit | 24% | 0.91 |
| Slow choir | hollow | 46 to 56 | lydian or ionian or dorian | the profile's own | the profile's own | no kit | 29% | 0.85 |
| Far-off pulse | undertow | 84 to 96 | the profile's own | analogpad or pad | sine | swell, a kit | 0% | 0.45 |

A request draws each way today:

```
# Ice field
style=vapor,voice.chords=softpad|pad,voice.melody=sine,voice.texture=wind,openFifths=on,bpm=40-52,layer.drums=off
# Light through ice
style=thaw,voice.melody=piano|celeste|musicbox,voice.texture=chime|swell,scale=lydian|majorPent|kumoi,bpm=50-62,layer.drums=off
# Under the glacier
style=shrine,voice.chords=pad|softpad,voice.melody=templebell|tubular,scale=aeolian|kumoi|dorian,bpm=42-52,layer.drums=off
# Slow choir
style=hollow,scale=lydian|ionian|dorian,bpm=46-56,layer.drums=off
# Far-off pulse
style=undertow,voice.chords=analogpad|pad,voice.melody=sine,voice.texture=swell,arc=on,bpm=84-96,layer.drums=on
```

## The common thread

Slow change is the thread, not a slow beat. The records show it. On *On Land*, the chord changes come from 1 to 25 times a minute, with *The Lost Day* at 1.[7] *Narkopop* has a beat at 90 bpm and a soft thump at 39 Hz, and still feels immense.[8] *Virgin Ice* has no third in 73% of its chord time, and *A Clearing* in 64%. On *Lantern Marsh* and *Tal Coat* the bass takes 400 to 600 milliseconds or more to rise.[9]

The other threads are a large space (room 0.85 to 0.97 in four of the five ways), few notes and long tails.

## Faults that break the word

- A busy tune, or a chord that changes every bar.
- A dry, close room.
- Bounce and swing.
- Warm, cozy keys. Cold does not have to be bleak, but it is not a living room.

## Near neighbors

- **[[moonlit|Ballad Falls/Mood words and vibes/Moonlit]]** is also slow and wide, but it has a person in it, and a tune. Glacial has a landscape.
- **[[peaceful|Ballad Falls/Mood words and vibes/Peaceful]]** is content and moves gently.[1] Glacial does not comfort anybody.
- **[[mysterious|Ballad Falls/Mood words and vibes/Mysterious]]** hides something. Glacial hides nothing. It is only large.

## Missing sounds

The app has no creak or crack of ice and no bowed low strings, although `swellBass` comes near. Choir and vowel voices cannot be requested by name. They come only from the profile's own pool.

## The word today

Glacial is the strongest of the ten words. A program tells it from a loop with no vibe 97 times in 100, and the dials alone recognize it among ten words 56% of the time. It is also the word whose loops are most alike: the mean distance between two of them is 0.82 of the catalog's. Only 6% have a kit, and the median tempo is 59 bpm. So today glacial is mostly the ice field. The far-off pulse can hardly occur, because the recipe divides the odds of a kit by about 10 to 60, depending on the loop's strength.[10] With the five ways, the distance rises to 0.90, and the word is still recognized (69%).

The method and the full tables are on [[The mood pilot, measured|Ballad Falls/Mood words and vibes/The mood pilot, measured]].

## Sources

1. Mikey's words: `docs/MOODS.md` in the balladfalls repo, "Decided", 28 September and 25 December 2026.
2. MusicCaps: about 5,500 clips described by musicians ([dataset](https://huggingface.co/datasets/google/MusicCaps)). Counted on 25 December 2026 in the captions and their lists of tags. A figure may count a small group of words, such as *playful*, *fun* and *quirky*.
3. The Song Describer Dataset: 1,106 captions written by listeners ([Zenodo](https://zenodo.org/records/10072001)).
4. Schubert, Murari, Rodà, Canazza, Da Pos and De Poli (2019), on rating music with icons for color and temperature, *i-Perception* 10 ([doi](https://doi.org/10.1177/2041669519852643)).
5. Interlude, on the Antarctic symphonies of Vaughan Williams and Maxwell Davies ([page](https://interlude.hk/antarctic-symphonies-by-vaughan-williams-and-maxwell-davies/)).
6. Wilson, Braaten and Coluzzi (2026), on dissonance and awe, *Frontiers in Psychology* 17 ([doi](https://doi.org/10.3389/fpsyg.2026.1767623)).
7. [[The card of On Land|Ballad Falls/What the ears found/Card - On Land]].
8. [[The card of Narkopop|Ballad Falls/What the ears found/Card - Narkopop]].
9. The ears' cards and tables: [[The third synthesis|Ballad Falls/What the ears found/The third synthesis]].
10. Today's recipe: `data/vibes.txt` in the balladfalls repo, December 2026.

## See also

- [[Several ways for each word|Ballad Falls/Experiments/Several ways for each word]]
- [[How the vibes were tuned|Ballad Falls/Mood words and vibes/How the vibes were tuned]]
- [[How the words were tested|Ballad Falls/Mood words and vibes/How the words were tested]]
- [[Music, emotion and words|Background/Music, emotion and words]]
