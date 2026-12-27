# Neural audio models

---

In sound synthesis, **neural audio models** produce the samples of a sound directly from a trained network. They cover a wide range: networks that make whole pieces of music from a text, instruments that turn a voice into a violin while someone sings, and tiny voices that speak on a chip worth a few dollars. What they share is that the sound comes from millions of learned numbers instead of from oscillators and filters that a person designed.

As of late 2026, the models for music run on a good laptop, and one makes ten seconds of sound on a phone in about seven. That is close to real time, but it takes gigabytes of memory. Small instruments run in real time with a delay of about ten milliseconds. The same network often gives slightly different numbers on different processors, which matters for any program that promises the same sound from the same seed.

| **Neural audio models** | |
|---|---|
| Field | Sound synthesis; machine learning |
| Music on a phone | Stable Audio Open Small (2025): 10 seconds of sound in about 7 |
| Music on a laptop | Magenta RealTime 2 (2026): 230 million or 2.4 billion parameters |
| Playable instrument | BRAVE (2025): 4.9 million parameters, about 10 milliseconds |
| Smallest voice | saanoTTS (2026): 0.57 million parameters |
| Same result everywhere | Only with special care |

**Contents**

- 1 Models that make music
  - 1.1 On a phone
  - 1.2 On a laptop
- 2 Models that can be played
- 3 Very small models
- 4 The same sound on every device
- 5 Compared with a synthesizer
- 6 Limits
- 7 See also
- 8 References

## Models that make music

### On a phone

Stable Audio Open Small, by Stability AI with the chip designer Arm, makes up to about 12 seconds of stereo sound from a text. Its training method, described in a 2025 paper, cuts the number of steps from 100 to 8. On a data-center graphics card the sound takes 75 milliseconds.[1] On a phone, Arm reports about 7 seconds for 10 seconds of sound, on processor cores alone. The full version needs 5.2 gigabytes on disk and 6.5 gigabytes of memory, and a compressed one 2.9 and 3.6 gigabytes.[2]

### On a laptop

Google's Magenta RealTime 2, released on June 4, 2026, plays without end and answers to its player. It works in steps of 40 milliseconds and follows text, a sound example or notes from a MIDI keyboard after about 200 milliseconds. The small version has 230 million parameters and runs on any Apple laptop with the company's own chips. The large one, with 2.4 billion, needs a faster model.[3] Its sound passes through a codec that packs 48 kHz stereo into about 3 kilobits a second. The team learned the model from about 71,000 hours of mostly instrumental stock music, and says that direct control of single drum hits was not practical with this delay.[3]

## Models that can be played

RAVE is a family of small networks that learn one kind of sound, such as a saxophone, and then turn any input into it. Franco Caspe and colleagues measured in 2025 why it feels slow: its delay was at least 245 milliseconds and changed from note to note. Large blocks, a filter bank and training that looks ahead each add a part.[4]

Their redesign, BRAVE, uses blocks of 128 samples, looks only at the past and halves the width of the network. The delay fell to about 10 milliseconds and the size from 17.6 to 4.9 million parameters, with slightly lower sound quality. With a library made for small networks it used 29% of real time on one laptop processor.[4] The paper gives no figures for phones.

## Very small models

A 2026 preprint by A. Thapa describes saanoTTS, which speaks text on a microcontroller. Its whole network has 567,008 parameters in 680 kilobytes. On a chip with two cores at 240 MHz and no special hardware it needs 22% of real time, about 45 million multiplications for each second of sound.[5] The network does not make samples one by one. It makes 86 spectra a second, and an ordinary inverse Fourier transform turns them into sound, which saves most of the work.[5] The voice is audibly worse than that of its large teacher (2.5 against 4.7 on a scale from 1 to 5, as judged by a program), and versions with 1.5 to 1.8 million parameters come close to it.[5]

The differentiable synthesizers described in [[Fitting a synthesizer to a sound|Background/Fitting a synthesizer to a sound]] are a middle way: a small network steers an ordinary synthesizer a few hundred times a second, and the synthesizer makes the samples.[6]

## The same sound on every device

A network adds long rows of numbers, and rounding makes the result depend on the order. Processors with different vector widths, and libraries with different code, add in different orders. For sound alone the difference is far below hearing. It matters where a result feeds back into a choice. A 2024 paper on learned compression found that data packed on one graphics card could not be unpacked on another, because of errors near one part in a million, and that a single wrong bit can stop a decoder.[7] A music model that draws its next symbol from slightly different odds will, sooner or later, draw another one and play a different piece from there on.

Whole numbers avoid the problem, because their sums do not depend on the order. A preprint of November 2026 runs language models entirely in integers, with tables for the curved functions. A model of half a billion parameters gave identical bits on an Arm laptop and an AMD server. The author claims no gain in speed.[8] The network of saanoTTS is not a full example of this: its weights are whole numbers, but parts stay in floating point, and its versions for different chips agree closely and not exactly.[5]

## Compared with a synthesizer

*Rough size and work of each kind, from the sources*

| Kind | Stored numbers | Runs in real time on |
|---|---|---|
| Fitted synthesizer | tens for each instrument | any phone |
| saanoTTS[5] | 0.57 million | a microcontroller |
| BRAVE[4] | 4.9 million | a laptop, one voice |
| Magenta RealTime 2, small[3] | 230 million | an Apple laptop |
| Stable Audio Open Small[2] | 2.9 gigabytes, compressed | no phone yet |

A synthesizer has a setting for each quality of a sound, and a change to one leaves the others alone. A network has none by itself, and each control must be planned before training. In return, a network can make sounds that nobody knows how to describe with settings, such as a believable singing voice or a whole band.

## Limits

Most speeds come from the makers of the models, each on its own machine, and none of the sources measures battery use. Models that are trained on recordings raise questions about rights that depend on the source: Google names stock music as its source.[3] Models for whole music follow a text only roughly, and none of these sources reports exact control of single notes at low delay on a phone.

## See also

- [[Neural models of written music|Background/Neural models of written music]]
- [[Real-time audio programming|Background/Real-time audio programming]]
- [[Low-end Android as a target|Background/Low-end Android as a target]]
- [[Floating-point determinism|Background/Floating-point determinism]]
- [[Synthetic voices|Background/Synthetic voices]]

## References

1. Novack, Z.; Evans, Z.; Zukowski, Z.; et al. (2025). ["Fast Text-to-Audio Generation with Adversarial Post-Training"](https://arxiv.org/html/2505.08175v3). Authors' copy.
2. Iodice, Gian Marco (May 14, 2025). ["Unlocking audio generation on Arm CPUs to all: Running Stable Audio Open Small with KleidiAI"](https://developer.arm.com/community/arm-community-blogs/b/ai-blog/posts/audio-generation-arm-cpus-stable-audio-open-small-kleidiai). *Arm Community*. Retrieved December 27, 2026.
3. ["Magenta RealTime 2: Open & Local Live Music Models"](https://magenta.withgoogle.com/magenta-realtime-2). *Magenta*. Google. June 4, 2026. Retrieved December 27, 2026.
4. Caspe, F.; Shier, J.; Sandler, M.; et al. (2025). ["Designing Neural Synthesizers for Low-Latency Interaction"](https://arxiv.org/html/2503.11562v2). *Journal of the Audio Engineering Society*. Accepted manuscript.
5. Thapa, A. (2026). ["saanoTTS: The Smallest Real-Time Neural TTS on a General-Purpose Microcontroller"](https://arxiv.org/html/2608.21378). Preprint, not peer reviewed.
6. Hayes, B.; Shier, J.; Fazekas, G.; et al. (2024). ["A review of differentiable digital signal processing for music and speech synthesis"](https://frontiersin.org/articles/10.3389/frsip.2023.1284100/full). *Frontiers in Signal Processing*. 3. doi:10.3389/frsip.2023.1284100.
7. Pang, J.; Lodhi, M. A.; Ahn, J.; et al. (2024). ["Towards Reproducible Learning-based Compression"](https://arxiv.org/pdf/2410.09872). Authors' copy.
8. Karim, Sayed Amir (2026). ["Deterministic, Reproducible Inference in Exact Integer Arithmetic, and Verifiable Distributed Inference as Its Consequence"](https://arxiv.org/pdf/2611.13730). Preprint, not peer reviewed.
