# Heartwarming

**Heartwarming** is one of the 88 vibes of [[Ballad Falls]] and one of the ten [[mood words|Ballad Falls/Mood words and vibes]] of the pilot of December 2026. It is closeness: a feeling between people, felt in the chest.

## The listener's expectation

Researchers have a name for the feeling, *kama muta*. It comes when a bond suddenly grows stronger. People call it moved, touched or heartwarming, and they report tears, chills and warmth in the chest.[1] In a study of music that moves people, the feeling went with a sense of connection and with joy heard in the music, in both sad and glad pieces. Sadness heard in the music went with it only in the sad ones.[1]

In MusicCaps, 86% of the captions with *heartwarming* or *heartfelt* say *emotional* or *passionate* (21% of all), 36% name a piano (14%), 19% say *sad* or *melancholic* (4%), 16% name strings (8%) and 14% an arpeggio (5%). Drums are in 14%, against 33%.[2] So the word allows a small ache.

Mikey answered eight loops of a heartwarming album. "Yes, definitely" went to a music box in `haven`, lydian, at 56 bpm. Yes also went to a hum in `halcyon`, an ocarina in `glade` in dorian, and mostly to an electric stab in `dust`. No went to a temple bell ("almost"), to `undertow` at 127 bpm and to `shatter`.[3] Dorian is not a major mode, so the word is not about major chords.

## Four ways to sound heartwarming

These are proposals for the lab, made from the sources and the app's own parts. Nobody has judged them by ear as of 25 December 2026.

- **Music box at home.** A music box over warm keys, slow and close. This is nearest to Mikey's clearest yes. Form: eight bars, with one chord that turns the heart near the end.

- **A hummed tune.** Hummed or sung vowels over a soft choir or pad, from the pool of `hollow`. Choices: `swellBass`.

- **Ocarina by the fire.** An ocarina in dorian over harp or keys, a little sad and very near. Choices: `glass`, seldom.

- **Old tape.** A Rhodes tune with some wear on it, and a lazy, soft kit. Choices: `padWow`.

The table gives the same ways in the app's terms. The last two columns are measured, over 250 loops of each way: how many have a bar of twelve steps (6/8 or a waltz), and the room dial, where 0.50 is the middle of the catalog.

| Way | Profile | Tempo | Mode | Chords | Tune | Texture and kit | In twelve steps | Room |
|---|---|---|---|---|---|---|---|---|
| Music box at home | haven | 54 to 66 | lydian or ionian or majorPent | the profile's own | musicbox | the profile's own kit | 26% | 0.11 |
| A hummed tune | hollow | 62 to 74 | ionian or lydian or majorPent | the profile's own | the profile's own | the profile's own kit | 27% | 0.82 |
| Ocarina by the fire | glade | 78 to 98 | dorian or mixolydian | harp or keys | ocarina | the profile's own kit | 57% | 0.70 |
| Old tape | dust | 64 to 80 | ionian or mixolydian or lydian | rhodes or keys | rhodes or keys | the profile's own kit | 0% | 0.39 |

A request draws each way today:

```
# Music box at home
style=haven,voice.melody=musicbox,scale=lydian|ionian|majorPent,bpm=54-66
# A hummed tune
style=hollow,scale=ionian|lydian|majorPent,bpm=62-74
# Ocarina by the fire
style=glade,voice.chords=harp|keys,voice.melody=ocarina,scale=dorian|mixolydian,bpm=78-98
# Old tape
style=dust,voice.chords=rhodes|keys,voice.melody=rhodes|keys,scale=ionian|mixolydian|lydian,bpm=64-80
```

## The common thread

Each way has one plain, singing voice that is close to the listener, and warm chords below it. The warmth dial is the highest of the ten words today (0.71). The tune is small enough to hum, and it has one tender turn: a held note or a chord that changes the light. The tempo stays between a slow walk and a heartbeat, 60 to 89 bpm.

## Faults that break the word

- A cold bell or a pure tone in a huge room.
- Speed and drive.
- Glitches and odd sounds.
- Too much sweetness, with no ache at all. Then it is only happy.

## Near neighbors

- **[[peaceful|Ballad Falls/Mood words and vibes/Peaceful]]** has calm without the bond. The two are told apart, by the dials, 68 times in 100.
- **[[joyful|Ballad Falls/Mood words and vibes/Joyful]]** is the same bond at full voice.
- **[[happy|Ballad Falls/Mood words and vibes/Happy]]** has no ache.
- **[[moonlit|Ballad Falls/Mood words and vibes/Moonlit]]** is alone. Heartwarming is not.

## Missing sounds

The app has hum, vowel and choir voices, but a request cannot ask for them by name. They are rare on purpose, until Mikey says otherwise. A recipe can lean toward the hum, but only where the profile already has it. A cello or another low, bowed string is missing.

## The word today

The recipe came from Mikey's album, and it works in part. A program tells it from a loop with no vibe 78 times in 100, and the dials recognize it among ten words 30% of the time. `dust` leads 20% of the loops, and the ocarina plays 16% of the tunes. But 56% of the loops have a kit, where the captions with this word name drums less than half as often as the rest.[2]

The method and the full tables are on [[The mood pilot, measured|Ballad Falls/Mood words and vibes/The mood pilot, measured]].

## Sources

1. Vuoskoski, Zickfeld, Alluri, Moorthigari and Seibt (2022), on feeling moved by music, *PLoS ONE* 17 ([doi](https://doi.org/10.1371/journal.pone.0261151)).
2. MusicCaps: about 5,500 clips described by musicians ([dataset](https://huggingface.co/datasets/google/MusicCaps)). Counted on 25 December 2026 in the captions and their lists of tags. A figure may count a small group of words, such as *playful*, *fun* and *quirky*.
3. Mikey's answers on the two word albums, 11 October 2026 (`docs/ALBUMS.md` at commit `75d5e94`). The results are told in [[How the vibes were tuned|Ballad Falls/Mood words and vibes/How the vibes were tuned]].

## See also

- [[Several ways for each word|Ballad Falls/Experiments/Several ways for each word]]
- [[How the vibes were tuned|Ballad Falls/Mood words and vibes/How the vibes were tuned]]
- [[How the words were tested|Ballad Falls/Mood words and vibes/How the words were tested]]
- [[Music, emotion and words|Background/Music, emotion and words]]
