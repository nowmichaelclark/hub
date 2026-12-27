# New methods for the composer

**New methods for the composer** collects ideas from recent research on music and sound that could serve Ballad Falls, each with a first test and a verdict. The composer is the generator in `core/src/generator/`. The tests of December 27, 2026 read the notes of 3,000 loops from random seeds, made by the repo's own tool `dlgen` at commit 00341dd, and changed nothing in the app. The methods themselves, with their sources, are on the background pages that each section links.

Any idea here that changes what a loop plays would have to join at a new code version, as [[Why it was decided|Ballad Falls/Why it was decided]] explains, and would wait for Mikey's ears.

| Idea | First test | Verdict |
|---|---|---|
| The tune ends on the home note even if the last bar rests | 23% of tunes end elsewhere | Small, clear, ready to try |
| Chords that move as little as they can | 30% less movement with a one-line rule | Ready to try, for the ears |
| Surprise as a dial | Loops range from 3 to 9 bits a note | Useful as a measure first |
| Variety as one number | 24 kinds of drum bar in 1,069 | Useful as a check now |
| A string that glides after a strong pluck | Stable, 20 products a mode a sample | A sketch voice |
| Partials that slide between two sounds | Not tested here | Worth a lab test |
| Exact sampling with rules | Checked against brute force | For new kinds of tune |
| Networks that write notes or sound | Read only | Only worth knowing |

## The end of a tune

**The find.** `gen_melody` moves the closing bar of a tune so that its last note is the home note. In 2,311 tunes with two or more phrases, the last note was home in 77%. The rest has one main cause: a phrase may skip its last bar for a breath (`rest_phrase`), and when the closing bar is skipped, no other bar takes over its task. That happened in 484 tunes, and 392 of them ended on another note.

The other 147 tunes play their last bar and still end elsewhere; the cause was not traced.

**The idea.** When the tune is written and its closing bar rested, move the last bar that plays by the same rule: shift it along the scale so that its last note is the home note and its middle stays near the middle of the tune. This needs no new draw, so nothing else in the loop changes.

**A second number.** The phrases before the last one end on the home note 19% of the time. In popular songs it is about 35% at the ends of phrases and 20% elsewhere ([[Structure in generated music|Background/Structure in generated music]]). The inner phrases of the generator land on a tone of the chord instead, so the ends of its phrases do not stand out by this measure. A tune that floats may be what Mikey wants, so this is a question for his ears and not a fault.

## Chords that move less

**The idea.** Each chord is stacked in thirds from its root, folded into a range, and moved by an octave if its average is far from the last chord's (`gen_harmony` in `plan.rs`). It is never turned into another inversion to stay near the last chord. [[Geometry of chords|Background/Geometry of chords]] gives the exact smallest movement.

**The test.** The test took each loop with two or more different chords, kept the notes of every chord and the range of the loop, allowed no more semitones inside a chord than the loop has now, and looked for the octave of each note that makes the whole loop move least. The bass is a layer of its own and stays as it is. Movement is counted in semitones for each note at each change, around the loop. The last two rows come from every fifth loop.

| | Average movement | Loops |
|---|---|---|
| As it plays | 1.75 | 2,828 |
| The best possible | 1.07 | 2,828 |
| First chord kept, the rest the best | 1.19 | 566 |
| First chord kept, each next one the nearest | 1.24 | 566 |

A third of the loops move at least half more than they need to, and 37% are already the best. The simple rule in the last row gets most of the gain. It tries the few octave choices of each chord and keeps the one nearest to the chord before:

```text
for each next chord:
  for each way to place its notes between low and high, at most 19 semitones wide:
    cost = sum of |old[i] - new[i]|, both sorted    (equal number of notes)
  keep the smallest cost; on a tie, the first in a fixed order
```

With a different number of notes, each note goes to its nearest partner in order, as the background page shows. All numbers are whole, so every target gives the same bits. The best path for the whole loop needed 49 comparisons of two chords on average and 1,764 at most.

**What it would change.** Pads and organs would glide instead of hop, and the top note would no longer jump. Loops that slide one chord shape up and down (`planing.rs`) do so on purpose and should stay out.

**What to measure.** The movement above, the refusals of the voice budget, the balance lock, and pairs for Mikey's ears with a pad, a piano and an organ.

## Surprise as a dial

**The idea.** A model that has read many tunes can say how surprising each next note is, in bits ([[Expectation and surprise in music|Background/Expectation and surprise in music]]). A calm loop should have few surprises, and a loop that never surprises is dull.

**The test.** A counting model of the last three steps of a tune (each step is an interval and a gap in time) learned from half of the 2,499 loops with a tune and read the other half. It also learned from the loop itself while reading, as a listener does. The middle loop had 5.4 bits a note, and nine out of ten lay between 2.9 and 8.9. The number hardly follows the energy of a loop (correlation -0.28), so it says something that the feel settings do not.

**A use.** Draw a few tunes for one loop and keep the one nearest to a wished value. With four tries the average miss fell from 1.7 to 0.5 bits. For a long piece the wish can be a curve: low at the start, higher before a return. At run time this needs a table of counts, which can be whole numbers that ship with the core.

**Order.** First show that the number means something: 20 loops at each end of the scale, for Mikey to say which are calm. Only then build a dial.

## Variety as one number

The Vendi Score counts how many truly different things a set holds ([[Measuring generated music|Background/Measuring generated music]]). For the first drum bars of 1,069 loops with 16 steps it gave 24, and 23 for half of them, so it does not depend much on the number of loops. Simple counts of exact repeats say more about single parts:

| Part | Loops | Kinds | Two random loops match |
|---|---|---|---|
| Scale and shape of the chords | 3,000 | 724 | 1 in 196 |
| Rhythm of the tune's first bar | 2,499 | 288 | 1 in 68 |
| Melody cell | 2,499 | 42 | not counted |

The rhythm of the tune is the narrowest of these, so new cells add more variety than new chord shapes. As a check beside `tools/stats.mjs`, the numbers would show if a change of weights makes the loops more alike.

## Sound

- **A gliding string.** A plucked string that is hit hard starts sharp and falls to its note. The scheme on [[Physical models with nonlinear parts|Background/Physical models with nonlinear parts]] was run here with 12 modes at 110 Hz and 44.1 kHz: a weak pluck stayed at 110.0 Hz, a strong one began at 123 Hz and reached 110.65 Hz after about half a second, and the energy never rose. It needs about 20 products for each mode and sample. Its cost on a phone was not measured. It fits the twang and the low bell. A sketch in `core/sketch/` comes first.
- **Sliding partials.** Where two sounds of a loop are banks of sines, such as bells, organ and glass, each partial of one can slide to a partial of the next in place of a crossfade. [[Optimal transport between sounds|Background/Optimal transport between sounds]] gives the pairing in one pass. For `n` and `m` partials there are at most `n + m` sines. No published listening test compares it with a crossfade, so the ears decide.
- **Fitting a recipe.** A search that breeds settings can fit a voice to a sound of an instrument ([[Fitting a synthesizer to a sound|Background/Fitting a synthesizer to a sound]]). It runs before shipping, on a computer. Mikey's rule that a loop never takes the sound of a record limits the targets to free recordings of single notes, or to sounds from his own tools.

## Tunes with rules

[[Constrained Markov models in music|Background/Constrained Markov models in music]] shows how to draw a tune that keeps a style, ends on a given note, fills its bars exactly and never copies more than a few notes in a row, with no trial and error. A test program of the method agreed with a full count of all possible tunes, and none of 40,000 drawn tunes broke a rule. The composer's cells already end where they should, apart from the case above, and give a tune its shape, so this method is not a replacement. It fits new things: a fill that must land on a given note, a second voice against a finished tune, or a bridge between two themes of a long piece. The tables are fractions and can be stored as whole numbers.

## Only worth knowing

- **Neural models of notes and of sound.** The good ones need far more memory than the core has, or a graphics card, and their arithmetic differs from one processor to another. That breaks the promise that a seed always plays the same loop ([[Neural models of written music|Background/Neural models of written music]], [[Neural audio models|Background/Neural audio models]]).
- **Balanced rhythms.** [[Balance and evenness in rhythm|Background/Balance and evenness in rhythm]] gives families of patterns that could join the grooves as data. The present patterns were tuned by ear, so a formula adds candidates and no fix.

## Tests for the lab

1. The closing bar: the share of tunes that end on the home note before and after, and that no other note moves.
2. The nearest voicing: movement, refusals and the balance lock over 3,000 loops, then clips.
3. Surprise: 40 loops from the two ends of the scale, shuffled, for Mikey to sort.
4. The gliding string against the present twang: cost for a block on the wasm build, and clips.
5. Sliding partials against a crossfade between two organ or bell chords: clips.

## Related pages

- [[Measures and checks|Ballad Falls/Measures and checks]]
- [[Experiments|Ballad Falls/Experiments]]
- [[How it works|Ballad Falls/How it works]]

## Sources

The tests of December 27, 2026, described above. In the repo `nowmichaelclark/balladfalls` at commit 00341dd: `core/src/generator/plan.rs`, `core/src/generator/melody.rs`, `core/src/generator/planing.rs`, `core/examples/dlgen/` and `docs/inbox.md`.
