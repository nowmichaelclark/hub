# Structure in generated music

---

In computer music, **structure in generated music** is the plan of a piece above the level of single notes: which phrases return, how much each return changes, where sections begin and where the music comes to rest. Programs that write music note by note tend to miss it. Their output sounds right for some seconds and then wanders, or it settles into one pattern and repeats it.

Studies of popular songs since 2022 have put numbers on what is missing. Real songs repeat more than half of their phrases at once, spend 15 to 35% of their length on new material, and end phrases on the home note about twice as often as they touch it elsewhere. The methods that do better plan from the top down: a form first, then a sketch of harmony and tune for each section, then the notes. This holds for neural networks and for programs that follow rules.

| **Structure in generated music** | |
|---|---|
| Field | Computer music; music information retrieval |
| Main finding | Note-by-note models lack phrase repetition (Dai and others, 2022) |
| New material in a song | 15 to 35% of the length, in 79% of songs studied |
| Top-down models | Form, reduced lead sheet, lead sheet, accompaniment (2024) |
| Rule-based tools | Grammars of harmony and rhythm |
| Newest large study | Suno and Udio against 20,010 human songs (2026) |

**Contents**

- 1 What real songs do
- 2 How generators fail
  - 2.1 Models of notes
  - 2.2 Models of whole recordings
- 3 Planning from the top down
  - 3.1 Four levels
  - 3.2 Grammars
- 4 Returning with a change
- 5 Measuring structure
- 6 Limits
- 7 See also
- 8 References

## What real songs do

Shuqi Dai, Huiran Yu and Roger Dannenberg studied 909 Chinese pop songs and 348 American ones from 1580 to 1924 in 2022.[1] Their main results describe repetition at three sizes.

- **Inside a phrase,** real melodies use fewer different rhythms than chance would give. In the American songs, 7% of phrases have the same rhythm in every bar, and 28% follow a simple pattern such as abab.[1]
- **Between phrases,** more than half of all phrases are repeated at once, and nearly all are repeated within a quarter of the song.[1]
- **Over the whole song,** 79% of the songs spend between 15 and 35% of their length on new material. Nearly all of the first tenth is new. By one fifth of the length repetition has risen sharply, and the second half is mostly repetition or variation.[1]

Position matters too. The home note stands at the end of a phrase about 35% of the time, and about 20% of the time elsewhere. Notes at the start of a section are the hardest to predict (over 3.5 bits), other phrase starts are easier (3.2 bits), and notes in the middle of a phrase are easiest (2.6 bits).[1] A predictor that had learned from the rest of the same song beat one that had learned from all other songs by about one bit for each note. The best mixture took 70% from the song and 30% from the style.[1]

## How generators fail

### Models of notes

The same study tested two neural generators. A variational autoencoder, which made phrases of four and eight bars, placed the home note about 20% of the time at every position, so its phrases had no ends. A Transformer used a larger set of rhythms than real songs, with more that never came back. Over the last 30% of its pieces, its notes became too predictable, below one bit each. Models that write from left to right made nothing like the repeated phrases of songs.[1]

How far back a model looks decides much of this. A 2026 preprint trained small Transformers on folk tunes with different lengths of memory. Going from 6 to 336 symbols removed 71% of the error, and about 90% of that gain came from places where the tune repeated itself. When the earlier copy was erased, the gain was lost. On piano performances, which rarely repeat exactly, long memory helped by only 9%.[2] By this account, much of what a model learns about the structure of simple tunes is to copy at the right distance.

### Models of whole recordings

Services such as Suno and Udio make whole songs with sound. A 2026 study compared 20,002 songs from each service, collected in 2024, with 20,010 human recordings. Suno used the most common chord patterns much more often than people: the loop I, V, vi, IV and its relatives filled at least a tenth of 28% of its songs, against 8.6% of human ones. Udio was close to the human figure at 10.5%.[3] Human songs had 6,020 different forms, Udio's 3,814 and Suno's 3,349. The pattern of chorus, verse, chorus and outro came twice as often in Suno's songs as in human ones.[3] The study covers Suno only up to version 3.5, and its tools for finding chords and sections make errors of their own.[3]

## Planning from the top down

### Four levels

Ziyu Wang, Lejun Min and Gus Xia presented a system for whole pop songs at the ICLR conference in 2024. It writes four levels, each guided by the one above.[4]

1. The form: the key and the type of phrase for each bar, such as verse, chorus, intro or bridge, for up to 256 bars.
2. A reduced lead sheet: a simplified tune and chords, one step for each beat.
3. The lead sheet: the full tune and chords.
4. The accompaniment.

Each level looks only at a short window, but it also sees the level above and earlier parts of the same type. The authors measured how alike phrases of the same type are, compared with all phrases. Their system scored 1.32 for chords and real songs 1.42, while a Transformer that was told the phrase types scored 0.68. For the rhythm of the tune the Transformer did better, with 1.71 against 1.49.[4] The system still ends some songs away from the home chord.[4]

### Grammars

A grammar describes the plan as a tree. In a grammar for jazz chords by Daniel Harasim and colleagues, a chord can be prolonged, which writes it twice, or prepared, which puts another chord before it. Each rule has a probability taken from 75 standards that experts analyzed by hand.[5] A second grammar divides time: a span is cut in two, most often in half, and otherwise at a ratio such as 3 to 1. Pairing the two so that every cut in harmony is also a cut in time explained the experts' trees better than harmony alone.[5]

*Harmony and time from one tree, in pseudocode*

```text
expand(chord, length):
  if length is short enough or a draw says stop:
    play chord for length
  else if a draw says prolong:
    cut length at a ratio (1/2 most often)
    expand(chord, first part), expand(chord, second part)
  else prepare:
    other = a chord that often leads to chord
    cut length at a ratio
    expand(other, first part), expand(chord, second part)
```

A tree of this kind costs a few steps for each chord. It gives each chord a rank, so a program can thin the harmony or change its speed and keep the plan. A 2025 study learned such rules from chord symbols alone, without trees by experts, and reports results that often overlap with the experts' analysis.[6]

## Returning with a change

Pure copying keeps a form together but tires the ear, and free writing loses it. A system called Yin-Yang, a preprint of 2025, treats each new phrase in one of two ways. Either it writes a fresh phrase from what came before, or it takes the motif, applies a classic change and lets a second model repair the result so that it fits its place. The changes are the ones taught in composition: a fragment, a new order of notes, inversion, the tune backward, longer or shorter notes, and leaving notes out.[7] The second model learned its job by restoring folk tunes that had been damaged in such ways on purpose. In the listening test each motif was followed by two fresh phrases, one repaired variation and one more fresh phrase.[7]

In a test with 22 listeners, its pieces of 20 phrases in the form ABACA scored 3.3 to 3.6 out of 5, and those of two Transformers 2.3 to 2.9.[7] The idea does not need a neural network: the change is a rule, and the repair can be a search for the nearest phrase that fits the chords and the range.

## Measuring structure

Several measures from these studies can be computed for any generator that outputs notes.

- **The share of new material over time:** the part of each phrase that has no near match earlier in the piece, plotted along the piece, against the 15 to 35% of real songs.[1]
- **The home note at phrase ends** against its rate elsewhere.[1]
- **Likeness within and between types of phrase,** as a ratio: above 1, verses resemble verses more than they resemble choruses.[4]
- **The count of different forms** among many outputs. This is a measure of variety, and the one on which the services of 2024 fell short.[3]

A review of the questions that researchers put to listeners, taken from 150 papers of the ISMIR conference between 2020 and 2025, found that they fall into six groups. One of the six is structure, and its most typical item is "long-term structure".[8] No standard questionnaire exists, and only 5 of the 150 papers had a working link to the questions that were asked.[8]

## Limits

The figures come from popular songs in 4/4 time. Dai and colleagues write that classical music may need other methods, and that their measures do not show that more structure makes music better.[1] Ambient music and other styles without phrases are not covered. Two of the sources here are preprints that had not been through review when they were read.[2][7]

## See also

- [[Algorithmic composition|Background/Algorithmic composition]]
- [[Melody|Background/Melody]]
- [[Constrained Markov models in music|Background/Constrained Markov models in music]]
- [[Neural models of written music|Background/Neural models of written music]]
- [[Leitmotif and character themes|Background/Leitmotif and character themes]]

## References

1. Dai, S.; Yu, H.; Dannenberg, R. B. (2022). ["What is missing in deep music generation? A study of repetition and structure in popular music"](https://ar5iv.labs.arxiv.org/html/2209.00182). *Proceedings of the 23rd International Society for Music Information Retrieval Conference*. Authors' copy.
2. Fathi, Amir (2026). ["How Far Back Should a Transformer Look? Repetition and Copying in Music Sequence Models"](https://arxiv.org/pdf/2610.02837). Preprint, not peer reviewed.
3. Dalmazzo, D.; Cros Vila, L.; Casini, L.; et al. (2026). ["Data-Driven Analysis of Musical Form and Harmonic Structure in AI-Generated Popular Music: A Case Study with Suno and Udio"](https://doi.org/10.5334/tismir.348). *Transactions of the International Society for Music Information Retrieval*. 9 (1): 491–509. doi:10.5334/tismir.348.
4. Wang, Z.; Min, L.; Xia, G. (2024). ["Whole-Song Hierarchical Generation of Symbolic Music Using Cascaded Diffusion Models"](https://proceedings.iclr.cc/paper_files/paper/2024/file/39d239a30bb40536a5e4e78b5780ba82-Paper-Conference.pdf). *International Conference on Learning Representations*.
5. Harasim, D.; O'Donnell, T. J.; Rohrmeier, M. (2019). ["Harmonic Syntax in Time: Rhythm Improves Grammatical Models of Harmony"](https://infoscience.epfl.ch/record/273863/files/ismir2019_paper_000039.pdf). *Proceedings of the 20th International Society for Music Information Retrieval Conference*.
6. Cartuyvels, R.; Koslovsky, J.; Moens, M.-F. (2025). ["The Potential of Unsupervised Induction of Harmonic Syntax for Jazz"](https://doi.org/10.5334/tismir.217). *Transactions of the International Society for Music Information Retrieval*. 8 (1): 165–178. doi:10.5334/tismir.217.
7. Bhandari, K.; Wiggins, G. A.; Colton, S. (2025). ["Yin-Yang: Developing Motifs With Long-Term Structure And Controllability"](https://arxiv.org/html/2501.17759v1). *Artificial Intelligence in Music, Sound, Art and Design (EvoMUSART)*. Springer. Authors' copy.
8. Silveira, J. C. S.; Morais, C. V. R.; Ferreira, L. N.; et al. (2026). ["Evaluating the Evaluation of Music Generation Models with Generative Psychometrics"](https://arxiv.org/pdf/2611.21809v1). *2nd Latin American Music Information Retrieval Workshop*. Authors' copy.
