# The mood pilot, measured

**The mood pilot** measured ten of the 88 [[mood words|Ballad Falls/Mood words and vibes]] of [[Ballad Falls]] in December 2026: [[happy|Ballad Falls/Mood words and vibes/Happy]], [[joyful|Ballad Falls/Mood words and vibes/Joyful]], [[merry|Ballad Falls/Mood words and vibes/Merry]], [[glacial|Ballad Falls/Mood words and vibes/Glacial]], [[bubbly|Ballad Falls/Mood words and vibes/Bubbly]], [[adventurous|Ballad Falls/Mood words and vibes/Adventurous]], [[moonlit|Ballad Falls/Mood words and vibes/Moonlit]], [[peaceful|Ballad Falls/Mood words and vibes/Peaceful]], [[heartwarming|Ballad Falls/Mood words and vibes/Heartwarming]] and [[mysterious|Ballad Falls/Mood words and vibes/Mysterious]]. Each has its own page with four or five ways to sound. This page holds the numbers, the method and the plan for the lab that follows. It is queue item 147, and the lab is item 148.

## What the lab changed

The lab ran on the same day: [[Several ways for each word|Ballad Falls/Experiments/Several ways for each word]]. It corrects this page in two places.

- **The table of the ways shows strictness more than fit.** When the lab dealt the ways to random words, a program named those almost as well.
- **The model `larger_clap_music` is published untrained.** The lab used its sibling `larger_clap_music_and_speech`, which failed the exam below with 16 of 24 pairs.

## The question

The app has one recipe for each word. Mikey wants a listener to get what they meant when they pick a word, and he sees many ways to sound for every word. The pilot asked three things. How clearly does a word mark its loops today? Which words run together? What does a mix of words do?

Three measures answer that, and none of them hears anything. All three read the settings and the notes of a loop.

- **Against no word.** A program sees one loop drawn with the word and one drawn with none, and says which is which. A guess is right 50 times in 100. Two sets that are both drawn with no word gave 48, so the method finds nothing where there is nothing.
- **Among ten.** The program sees only the ten [[dials|Ballad Falls/Mood words and vibes/How the words were tested]] of a loop and names one of the ten words. A guess is right 10% of the time.
- **Distance.** The mean distance between two loops of one word, where 1.00 is the distance between two loops of the whole catalog.

## Ten words, measured

Each row is 1,000 loops with that word alone. The tempo, kit, twelve-step, profile and tune figures come from `tools/stats.mjs --vibe-each` with 400 loops for each word.

| Word | Against no word | Among ten, today | Distance | Median tempo | With a kit | Twelve steps | Top profile | Top tune |
|---|---|---|---|---|---|---|---|---|
| no word | 48 of 100 | | 1.00 | 99 | 61% | 40% | glade 13% | fiddle 12% |
| happy | 64 | 11% | 0.97 | 100 | 67% | 38% | glade 17% | whistle 15% |
| joyful | 80 | 25% | 0.91 | 111 | 76% | 48% | glade 24% | whistle 32% |
| merry | 75 | 23% | 0.92 | 103 | 68% | 61% | tide 24% | fiddle 28% |
| glacial | 97 | 56% | 0.82 | 59 | 6% | 30% | vapor 19% | sine 30% |
| bubbly | 86 | 34% | 0.92 | 99 | 64% | 41% | bloom 27% | moog 18% |
| adventurous | 78 | 24% | 0.94 | 123 | 78% | 48% | wayfare 24% | fiddle 28% |
| moonlit | 95 | 42% | 0.87 | 68 | 9% | 32% | thaw 16% | piano 19% |
| peaceful | 71 | 10% | 0.96 | 86 | 47% | 40% | tide 13% | fiddle 12% |
| heartwarming | 78 | 30% | 0.98 | 84 | 56% | 33% | dust 20% | ocarina 16% |
| mysterious | 88 | 45% | 0.93 | 83 | 53% | 36% | clockwork 10% | fiddle 11% |

The medians of the ten dials say where each word sits. 0.50 is the middle of the catalog.

| Word | Lift | Energy | Warmth | Room | Ground | Edge | Height | Bounce | Tang | Oddness |
|---|---|---|---|---|---|---|---|---|---|---|
| no word | .49 | .48 | .48 | .48 | .49 | .50 | .52 | .48 | .55 | .55 |
| happy | .65 | .52 | .55 | .47 | .52 | .48 | .50 | .55 | .52 | .47 |
| joyful | .72 | .62 | .45 | .49 | .57 | .41 | .47 | .58 | .51 | .40 |
| merry | .64 | .55 | .43 | .52 | .56 | .41 | .49 | .46 | .52 | .31 |
| glacial | .33 | .10 | .36 | .86 | .21 | .14 | .67 | .26 | .54 | .62 |
| bubbly | .62 | .48 | .41 | .45 | .51 | .56 | .44 | .55 | .54 | .51 |
| adventurous | .57 | .69 | .47 | .48 | .60 | .44 | .48 | .59 | .49 | .39 |
| moonlit | .37 | .18 | .26 | .76 | .30 | .29 | .61 | .42 | .52 | .62 |
| peaceful | .41 | .32 | .50 | .52 | .44 | .41 | .49 | .42 | .53 | .57 |
| heartwarming | .44 | .39 | .71 | .53 | .38 | .50 | .51 | .45 | .55 | .53 |
| mysterious | .24 | .32 | .52 | .61 | .40 | .39 | .48 | .42 | .54 | .69 |

## Words that run together

The five hardest pairs hold four glad words. The first figure uses the dials alone, the second every setting.

| Pair | By the dials | By every setting |
|---|---|---|
| joyful and merry | 62 of 100 | 76 |
| happy and joyful | 64 | 76 |
| happy and merry | 65 | 75 |
| merry and adventurous | 66 | 73 |
| joyful and adventurous | 66 | 74 |
| peaceful and heartwarming | 68 | 76 |
| happy and adventurous | 68 | 80 |
| glacial and moonlit | 73 | 87 |
| happy and heartwarming | 73 | 80 |
| happy and bubbly | 73 | 88 |

Happy and peaceful are the faintest words. By the dials, nobody could name them.

## Aim, not sameness

The queue began from the idea that the loops of one word sound too much alike. The numbers do not support that. Two loops of one word are already 82% to 98% as far apart as any two loops of the catalog. No word of the ten always sounds the same. Glacial and moonlit come nearest.

The fault is the aim. A word pushes many small weights a little, so most loops land on no clear picture of the word. The loops of *happy* differ a lot, and few of them are happy in a way that a listener could name.

## The ways, measured

The 42 ways on the ten pages were written as requests, and every one was accepted by the core. Each was drawn 250 times. With the ways in place of today's recipes, the same program names the right word more often, from the dials alone:

| Word | Today | With the ways | Distance today | Distance with the ways |
|---|---|---|---|---|
| happy | 11% | 56% | 0.97 | 0.83 |
| joyful | 25% | 76% | 0.91 | 0.87 |
| merry | 23% | 73% | 0.92 | 0.84 |
| glacial | 56% | 69% | 0.82 | 0.90 |
| bubbly | 34% | 52% | 0.92 | 0.88 |
| adventurous | 24% | 62% | 0.94 | 0.88 |
| moonlit | 42% | 81% | 0.87 | 0.98 |
| peaceful | 10% | 69% | 0.96 | 0.89 |
| heartwarming | 30% | 64% | 0.98 | 0.93 |
| mysterious | 45% | 87% | 0.93 | 0.89 |

**These figures prove little by themselves.** A request is strict and a recipe only leans, so the ways were bound to be easier to name. They show that the ways are distinct and that the variety survives. They do not show that a way sounds like its word. Inside a word, the two closest ways are still told apart at least 93 times in 100.

## A mix of three words

Mikey's example is bubbly, adventurous and moonlit. To count which words are left in a mix, a program first learned each word alone. A word counts as present in a loop when the program is surer of it than it is in 80% of loops with no word. So about 20% is what chance gives.

| Loops drawn with | Bubbly present | Adventurous present | Moonlit present |
|---|---|---|---|
| that word alone | 77% | 64% | 96% |
| bubbly and adventurous | 46% | 37% | |
| bubbly and moonlit | 43% | | 62% |
| adventurous and moonlit | | 26% | 58% |
| all three | 38% | 23% | 43% |

With all three words, 17% of the loops carry none of them, 62% carry one, 20% carry two and 1% carry all three. With no word at all, the figures are 47%, 45%, 7% and 0%. So a mix today mostly gives one word or none, and adventurous is nearly lost.

The share decides. When a word has under about a sixth of the weight, it is present as often as by chance (bubbly 23%, adventurous 12%, moonlit 18%). When it has nearly half or more, it is present in 59%, 43% and 76%. The recipe's arithmetic explains it: a lean of 20 is worth about 8 to a word alone, but only 2 at a third of the weight.

By the whole-catalog figures, the mix is almost a loop with no word. The median tempo is 95 bpm against 98, and 42% have twelve steps against 41%. Only the kit moves, from 64% of loops to 45%.

## A second listener

Claude cannot hear, so the lab needs a model that scores audio against words. Four free ones were compared from their published pages on 25 December 2026. None was downloaded.

| Model | License | Size of the weights | Note |
|---|---|---|---|
| [LAION larger_clap_music](https://huggingface.co/laion/larger_clap_music) | Apache 2.0 | 776 MB | made for music; its page shows it running on a processor without a graphics card |
| [Microsoft CLAP 2023](https://huggingface.co/microsoft/msclap) | MS-PL | 690 MB | made for sounds in general |
| [MuQ-MuLan large](https://huggingface.co/OpenMuQ/MuQ-MuLan-large) | CC BY-NC 4.0 | 2,654 MB | not for commercial use |
| [CLaMP 3](https://github.com/sanderwood/clamp3) | MIT | about 2,571 MB | needs a second model, MERT, under CC BY-NC 4.0 |

The first is the best fit: small, free to use and made for music. A study that compared four such models with human words for timbre found LAION's the most consistent, but the agreement was weak in all of them.[1] Another study found a clear limit. These models do not reliably notice which quality belongs to which instrument, so "a distorted guitar over a clean piano" can score like the reverse.[2] Both papers are preprints. So the model should only compare one loop across short, plain descriptions, and it must pass an exam before it has a vote.

## The search for the rankings

In October 2026 Mikey ranked words in 181 trials. The answers themselves are in neither the repo nor its old history. The page `/rank` kept them in the storage of the browser that he used, and its Export button wrote them to a file named `driftloom-ranks-` and the date. That storage belongs to the app's old address. Since November 2026 the old address forwards every visit to balladfalls.com, so `/rank` opens empty. Two ways are left: the exported file, if he still has it, or a small page at the old address that saves the answers.

The loops behind the answers can be made again. The old code at commit `1c4422c` gives the same share code for the first seed, 19000, and a replay of the 181 rounds gives the seven repeats that the notes report. So his answers are the only missing piece.

Without it, 15 answered loops are left: the eight of the heartwarming album and seven of the joyful one.[3] Their codes are in the old `docs/ALBUMS.md`.

## The plan for the lab

**1. Correct the hypothesis.** Item 148 expects that several ways make the loops of one word *differ more*. They already differ. The better claim is: "with several ways, more loops land on a clear picture of the word, and they fit it better than its near neighbors, with no loss of variety."

**2. Examine the second listener first.** Render the 15 answered loops with the old code. The model scores each for its album's word. Then count the pairs in which a loop that Mikey said yes to beats one that he said no to. The model passes at 75% of the pairs, where a guess gets 50%. If the rankings arrive, it must also name his first word more often than 38%, which is what always betting on the commonest words gives. On his own repeats Mikey chose the same first word 4 times in 7, so no model should be expected to do much better than that.

**3. Test the ways on sound.** Keep today's recipe as the control. For each word, render the same number of loops from today's recipe and from the ways, on seeds that this pilot did not use. Judge the audio with the ear tools, and with the second listener if it passed. Do not judge by the settings, because the ways were built from the settings.

**4. Test three kinds of mix** with 1, 3, 5 and 8 words:

- today's average;
- a lead word that takes at least half and draws one of its ways, while each other word colors one part, such as the texture, the mode or the tempo;
- turns, in which each section of a long piece belongs to one word.

**5. Ask Mikey little.** One album of ten loops at most, with yes or no for each: today's loops and the ways, mixed and with no labels.

## Results that would prove it wrong

- **The listener:** it wins fewer than 75% of the pairs. Then it has no vote, and the plan rests on the ear tools and the album. Fifteen loops are few, so even a pass is only a weak yes.
- **The ways:** on rendered audio, a word is no easier to tell from its two nearest neighbors than it is today. Joyful and merry are the pair to watch.
- **One way:** it is closer to a neighbor's loops than to its own word's, or it cannot be told from another way of the same word. Then that way goes, and not the whole idea.
- **The variety:** the distance inside a word falls below 0.80 of the catalog's. Then the ways are too narrow.
- **The lead word:** the share of three-word loops that carry two words or more does not rise well above today's 21%, for example to 40%. Or the loops stop sounding like one piece.
- **Turns:** a listener who starts in the middle hears only one word and never the mix.
- **Many words:** at five and eight words, a loop carries no more of them than it does at three. Then the app should say which words a loop really has. That is item 151.
- **Mikey's ears:** the ways get no more yes answers than today's loops. That beats every number above.

## The method

The loops come from the committed core, on corpus seed 1 for `tools/stats.mjs` and on seeds of their own for the rest. The script draws loops for one word or one request and writes the settings and the dials of each:

```js
// node draw.mjs REQUEST COUNT SEED, from the root of the balladfalls repo.
// REQUEST is a text such as "merry", "merry,happy" or "style=tide,bpm=112-140",
// or "-" for none.
import { newSpec, render } from './tools/gen-lib.mjs';
import { measureSpec, scaled, loadScale } from './tools/dials.mjs';
import { Rng } from './js/rng.js';
const [, , request, count, seed] = process.argv;
const scale = loadScale(), master = new Rng(+seed);
for (let i = 0; i < +count; i++) {
  const spec = newSpec(master.seed32(), request === '-' ? null : request);
  const piece = render(spec);
  console.log(JSON.stringify({ seed: spec.seed, bpm: spec.bpm,
    steps: spec.stepsPerBar, mode: spec.scale,
    tune: piece.meta.melodyVoice, drums: piece.tracks.drums.length > 0,
    dials: scaled(measureSpec(spec, scale).raw, scale) }));
}
```

The program that tells loops apart is a random forest from scikit-learn, with 150 to 200 trees and at least 5 loops in a leaf. It is always tested on loops that it did not learn from, in four folds. "64 of 100" is the area under the ROC curve: the chance that it ranks a loop of the word above the other loop.

Two limits are known. A kit that a request mutes still counts a little in the energy and ground dials, so those are slightly high for the ways with no kit. And the figures for a mix depend on the 80% line, which is a choice.

## Sources

1. Deng, Pardo and Pappas, "Do Joint Language-Audio Embeddings Encode Perceptual Timbre Semantics?", [arXiv 2510.14249](https://arxiv.org/abs/2510.14249), a preprint.
2. Cheng and Lerch (2026), "Don't CLAP: Are Music-Text Models Bag-of-Words?", [arXiv 2609.30540](https://arxiv.org/abs/2609.30540), a preprint.
3. Mikey's answers on the two word albums, 11 October 2026 (`docs/ALBUMS.md` at commit `75d5e94`). The results are told in [[How the vibes were tuned|Ballad Falls/Mood words and vibes/How the vibes were tuned]].

## See also

- [[How the words were tested|Ballad Falls/Mood words and vibes/How the words were tested]]
- [[How the vibes were tuned|Ballad Falls/Mood words and vibes/How the vibes were tuned]]
- [[Measuring a record|Ballad Falls/What the ears found/Measuring a record]]
- [[Music, emotion and words|Background/Music, emotion and words]]
