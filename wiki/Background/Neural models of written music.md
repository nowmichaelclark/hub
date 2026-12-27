# Neural models of written music

---

In computer music, **neural models of written music** learn from notes instead of sound. They read and write music as a string of symbols, such as pitches, lengths and bar lines, in the way that a language model reads and writes words. Such a model predicts the next symbol from the ones before it, or fills in a whole page of notes by removing noise step by step. The field calls this symbolic music generation.

The newest models are strong at short range. In a 2025 listening test, listeners could not reliably prefer human continuations of piano pieces over those of a model with 650 million parameters. The weak points are the same as those of older methods, only larger: phrases that do not return, copying from the source, and rules that the model follows most of the time but not always. Even small models need far more memory and arithmetic than a table of note statistics.

| **Neural models of written music** | |
|---|---|
| Field | Computer music; machine learning |
| Also called | Symbolic music generation |
| Main designs | Transformers; diffusion models |
| Formats | MIDI-like events; ABC notation; piano rolls |
| Small model | 86 million parameters (SymPAC, 2024) |
| Large model | 4.23 billion parameters (MuPT, 2025) |
| Known faults | Weak form, copying, rules broken at times |

**Contents**

- 1 Music as symbols
- 2 Transformers
  - 2.1 Large models
  - 2.2 Listening tests
- 3 Diffusion models
- 4 Making a model obey rules
- 5 Copying
- 6 Cost and speed
- 7 Limits
- 8 See also
- 9 References

## Music as symbols

There are three common ways to turn music into symbols. An event list names each note's pitch, its length, its loudness and the time to the next note. ABC notation is a text format from folk music, which can write repeats and bar lines in a few letters. A piano roll is a picture with time on one side and pitch on the other.[1][2]

The order of the symbols matters. MuPT, a family of models for ABC notation, found that text with several voices, one whole voice after another, puts notes that sound together far apart. Its version writes the same bar of all voices side by side. Listeners preferred the result in 53% of comparisons, a small but clear difference.[1]

## Transformers

### Large models

A Transformer looks back over a window of earlier symbols and learns which of them matter for the next one. MuPT, presented at the ICLR conference in 2025, comes in five sizes from 190 million to 4.23 billion parameters, trained on 33.6 billion symbols. The model with 1.07 billion parameters began to learn its data by heart after about three passes.[1] Its pieces repeated bars about as often as real ones, 43.7% against 43.5%, while GPT-4 reached 16.9%.[1]

A model named Aria, also from 2025, learned from 60,473 hours of solo piano that a program had transcribed from recordings. It has about 650 million parameters, took nine days on eight large graphics processors to train, and works with times in steps of 10 milliseconds, so it writes performances and not only scores.[3]

### Listening tests

In Aria's test, 46 people with some musical training compared pairs of continuations, each 45 seconds long. Aria beat an earlier symbolic model by 38 to 6. Against the real continuation of the piece it won 15 times and lost 17 times, with 9 ties, which is no reliable difference.[3] The prompts were only five, and 45 seconds do not test the form of a piece. MuPT won 77% of comparisons against GPT-4.[1]

## Diffusion models

A diffusion model starts from noise and cleans it in many steps until a piano roll appears. It sees the whole passage at once, so it can also fill a gap in the middle or be steered while it works. A system of 2024 for whole pop songs uses four such models in a row, from the form down to the accompaniment ([[Structure in generated music|Background/Structure in generated music]]).[2] The price is the number of steps: a typical sampler runs the network 1,000 times for one passage.[4]

## Making a model obey rules

A trained model can be asked to keep to a chord sequence, a density of notes or a set of pitches in several ways.

- **Extra symbols.** The model learns from music that is labeled with its chords and sections and is then given the labels that are wanted. SymPAC, with 86 million parameters, followed the requested chords 87% of the time.[5]
- **Forbidding symbols.** At each step a small machine removes the symbols that a format or a rule does not allow. This never fails for rules about single symbols.[5] It cannot tell whether an allowed symbol leads to a dead end later. For chains of note statistics, that problem has an exact solution ([[Constrained Markov models in music|Background/Constrained Markov models in music]]).
- **Choosing among tries.** In a method for diffusion models from the ICML conference of 2024, the model makes several candidates for each step, guesses the finished music for each, and keeps the one that comes closest to the rule. The rule may be any program that gives a score. The error in note density fell from 2.49 to 0.13. The cost was large: with 16 candidates, four short passages took 1,243 seconds instead of 25.[4]

The last idea works for any generator that can make several candidates, and it is the simplest to add to a program that already exists.

## Copying

Large models can repeat their source. Several measures exist. SSIMuse, a preprint of 2025, compares two piano rolls folded into twelve pitch classes, slides one along the other in time and pitch, and counts the share of notes that coincide. It found exact copies of a single bar reliably, but it was tested only on copies that had been put in by hand.[6] The team behind the four-level pop system reports that its output was no closer to the training songs than unseen songs were.[2] The paper on Aria describes how repeated works were removed from the training data, but gives no measurement of copying.[3]

A 2026 preprint shows how central copying is even inside one piece. In small Transformers trained on folk tunes, almost all of the gain from a longer memory came from places where the tune had occurred before.[7]

## Cost and speed

*Sizes and speeds given in the sources*

| Model | Parameters | Measured speed |
|---|---|---|
| Folk tune test model[7] | 2.5 million | not given |
| SymPAC[5] | 86 million | not given |
| StreamMUSE[8] | 120 million | real time on a graphics card |
| Aria[3] | 650 million | not given |
| MuPT, largest[1] | 4.23 billion | not given |

StreamMUSE, a preprint of 2026, uses a model of 120 million parameters to accompany a live player. With the model on the same computer as a professional graphics card, it kept up at 120 beats a minute in steps of a sixteenth note. When the model ran on another machine, delays of 100 to 150 milliseconds broke most of its settings. In real time the music was also worse than when the same model had time: the distance from real songs rose from 84 to 279.[8]

Memory follows from the size. At one byte for each parameter, 86 million parameters take about 86 megabytes, and 650 million take 650. The results also depend on arithmetic that differs between processors, so the same seed does not promise the same notes on two devices unless the network runs in whole numbers ([[Neural audio models|Background/Neural audio models]]).

## Limits

Most models know piano, pop songs or folk tunes in Western scales, because those are the collections that exist. ABC notation leaves out loudness and fine timing.[1] Models trained on 32-bar excerpts say little about long pieces. The figures in this article come from the authors of each model, and the studies marked as preprints had not been through review when they were read.

## See also

- [[Algorithmic composition|Background/Algorithmic composition]]
- [[Measuring generated music|Background/Measuring generated music]]
- [[MIDI|Background/MIDI]]
- [[Expectation and surprise in music|Background/Expectation and surprise in music]]

## References

1. Qu, X.; Bai, Y.; Ma, Y.; et al. (2025). ["MuPT: A Generative Symbolic Music Pretrained Transformer"](https://proceedings.iclr.cc/paper_files/paper/2025/file/73f6f8897896f7bda86ea7d1ebc1dc4f-Paper-Conference.pdf). *International Conference on Learning Representations*.
2. Wang, Z.; Min, L.; Xia, G. (2024). ["Whole-Song Hierarchical Generation of Symbolic Music Using Cascaded Diffusion Models"](https://arxiv.org/html/2405.09901). *International Conference on Learning Representations*. Authors' copy.
3. Bradshaw, L.; Fan, H.; Spangher, A.; et al. (2025). ["Scaling Self-Supervised Representation Learning for Symbolic Piano Performance"](https://arxiv.org/html/2506.23869v1). *Proceedings of the 26th International Society for Music Information Retrieval Conference*. Authors' copy.
4. Huang, Y.; Ghatare, A.; Liu, Y.; et al. (2024). ["Symbolic Music Generation with Non-Differentiable Rule Guided Diffusion"](https://proceedings.mlr.press/v235/huang24g.html). *Proceedings of the 41st International Conference on Machine Learning*. 235: 19772–19797.
5. Chen, H.; Smith, J. B. L.; Spijkervet, J.; et al. (2024). ["SymPAC: Scalable Symbolic Music Generation With Prompts And Constraints"](https://www.arxiv.org/pdf/2409.03055v2). *Proceedings of the 25th International Society for Music Information Retrieval Conference*. Authors' copy.
6. Ji, S.; Wang, Z.; Ma, L.; et al. (2025). ["Assessing Data Replication in Symbolic Music via Adapted Structural Similarity Index Measure"](https://arxiv.org/html/2509.13658v1). Preprint, not peer reviewed.
7. Fathi, Amir (2026). ["How Far Back Should a Transformer Look? Repetition and Copying in Music Sequence Models"](https://arxiv.org/pdf/2610.02837). Preprint, not peer reviewed.
8. Zheng, B.; Yang, A. H.; Ruan, J.; et al. (2026). ["Real-Time Language Model Jamming: A Case Study for Live Music Accompaniment Generation"](https://arxiv.org/html/2606.11886v1). Preprint, not peer reviewed.
