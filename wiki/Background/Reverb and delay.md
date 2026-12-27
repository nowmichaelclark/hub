# Reverb and delay

---

In audio signal processing, **reverb and delay** are effects that add copies of a sound to itself after a short time. A **delay** effect plays back distinct echoes, often fed back so that each echo makes another, quieter one. A **reverb** (artificial reverberation) builds so many echoes so close together that the ear hears one smooth tail that dies away, like the sound of a room. Both effects are built from the same part, a delay line that stores samples and returns them later, together with feedback, filters and gains.

Before digital audio, studios made reverb with real rooms called echo chambers, and with plates and springs that vibrate. Manfred Schroeder and Ben Logan began digital reverberation at Bell Labs in the early 1960s with two units: the feedback comb filter, a delay line that feeds back on itself, and the allpass filter, which spreads echoes without changing the tone of a steady sound. Later designs put a lowpass filter in each feedback loop so that high frequencies die faster, as they do in a room. Freeverb, a public-domain program, uses eight such combs and four allpass stages for each channel. Feedback delay networks join several delay lines through a mixing matrix, and since the 1990s they have been a common way to make reverb.

Tape echo machines made delay with a loop of magnetic tape that runs past a record head and one or more playback heads. Each repeat is re-recorded, so it becomes duller and more distorted than the one before it. Dub engineers in Jamaica made long feedback echoes, filtered and pushed close to runaway, a part of the music. The cost of all these effects lies mostly in the memory of their delay lines and in the number of operations for each sample.

**Contents**

- 1 Definitions
- 2 History
  - 2.1 Chambers, plates and springs
  - 2.2 Digital reverberation
- 3 Building blocks
  - 3.1 Delay lines and feedback combs
  - 3.2 Allpass filters
  - 3.3 Lowpass filters in the loop
- 4 Reverberator designs
  - 4.1 Schroeder reverberators
  - 4.2 Freeverb
  - 4.3 Plate-style networks
  - 4.4 Feedback delay networks
- 5 Delay effects
  - 5.1 Tape echo
  - 5.2 Dub delay
- 6 Cost
- 7 See also
- 8 References

## Definitions

The usual measure of a reverb is its reverberation time, written RT60 or T60. It is the time that the reverb takes to fall by 60 decibels after the sound stops. Pre-delay is a gap between the dry sound and the first reflections. The early reflections, the first distinct echoes, can come from a delay line with several output taps. Most digital reverbs then pass these reflections into delays that recirculate through filters to make the tail. Diffusion sets how fast the reflections become dense after the sound starts, and high-frequency damping makes the treble of the tail die sooner than the rest. Paul White, writing in Sound On Sound in 2001, says that a convincing tail needs between 1,000 and 3,000 separate echoes each second.[1]

A single echo is the plainest delay. Julius O. Smith of Stanford's Center for Computer Research in Music and Acoustics (CCRMA) describes a delay line with feedback as a model of a train of echoes that are equally spaced in time and that decay exponentially. One example is a plane wave that travels to and fro between two parallel walls and loses some energy on each round trip.[2]

## History

### Chambers, plates and springs

In the early 1920s American radio networks such as NBC and CBS built chambers for dramatic effects in their radio shows. These chambers had a loudspeaker that played the sound and a microphone that picked up the result. In the 1940s studios turned bathrooms, basements and storerooms into echo chambers. At Universal Recording in Chicago, Bill Putnam Sr. used the studio's washroom as a chamber for the Harmonicats' "Peg O' My Heart", which reached number one in 1947.[3] Columbia's engineers in New York sent the signal through a tape machine running at 38 centimeters per second (15 in/s) before the chamber, which gave a pre-delay. The Capitol Records Tower in Hollywood, completed in April 1956, eventually had eight chambers without parallel surfaces under its parking lot, each with a reverb time of up to five seconds. Jason O'Bryan, writing in Sound On Sound in 2025, dates the golden age of the chamber to roughly 1956 to 1958.[3]

Studios also used plates and springs.[1] In Jon Dattorro's description of the reverb plate, one or two transducers put the signal into the plate, and each output adds together signals picked up at several places on it. Some plates fill a small room, and the best use gold foil.[4] A Roland history by Jim Bybee says that spring reverb was first made for home organs.[5] The short spring in Roland's RE-201 Space Echo had a metallic sound, in Paul White's account.[6]

### Digital reverberation

Manfred Schroeder and Ben Logan began digital reverberation in the early 1960s.[7] Schroeder did this work with delay lines at Bell Labs.[4] He used comb filters with feedback and allpass filters as a cheap way to simulate many echoes.[8] In the 1970s Gerzon extended the Schroeder allpass to several inputs and outputs. Stautner and Puckette then introduced what Davide Rocchesso and Smith call feedback delay networks: sets of delay lines joined in a loop through a feedback matrix. Moorer was apparently the first to add separate early reflections, with a tapped delay line in series with Schroeder allpasses and combs.[8] J.-M. Jot later studied these networks at length. He proposed cheap feedback matrices and ways to set the decay time at each frequency.[8] By 2025 the feedback delay network had been in wide use for digital reverb since the 1990s, according to a paper by Gloria Dal Santo and colleagues at Aalto University.[9]

The first commercial units had little memory. Dattorro writes that the EMT-250, sold in the United States from 1977, ran at a sample rate of 32 kHz with 8K words of delay memory. The Lexicon 224 of 1979 first had 16K words at 20 kHz. He names David Griesinger and Barry Blesser as the early commercial inventors of such networks, and notes that both published little about them.[4]

## Building blocks

### Delay lines and feedback combs

A delay line holds the last `M` samples of a signal and outputs each one `M` samples after it went in. A feedback comb filter adds the delayed output, scaled by a gain, back into the input: `y(n) = x(n) + g * y(n - M)`. Here `x` is the input, `y` is the output, `n` is the sample number, `M` is the delay in samples, and `g` is the feedback gain. Each trip around the loop makes one more echo, `g` times as loud as the one before. The filter is stable only if the size of `g` is below 1. Otherwise the echoes grow without end.[2]

### Allpass filters

An allpass filter passes every frequency at the same gain and changes only the phase.[10] The Schroeder allpass has a delay line of `N` samples and a coefficient `g`.[7] It is a feedback comb filter followed by a feedforward comb filter.[10] Unlike a comb, it gives the same steady gain at all frequencies, so a chain of them can make dense echoes without coloring the tone. Smith adds a limit: the ear hears an allpass response as colorless only when it is very short, under about 10 milliseconds. A longer one sounds much like a comb filter.[7] Dattorro makes the same point about long allpasses, whose output can be heard as separate events.[4]

### Lowpass filters in the loop

Reverb damping imitates the way that the materials of a real room absorb sound.[1] Schroeder and Moorer introduced a comb filter with a lowpass filter inside its feedback loop, called a lowpass-feedback comb filter. Freeverb uses a one-pole lowpass in this place. Each trip through the loop takes away some more treble, so the reverb time falls as frequency rises. In Freeverb the "damping" control sets how fast this happens.[11] Tape echo machines lose treble in a similar way, so each repeat is duller than the one before.[12]

## Reverberator designs

### Schroeder reverberators

Early Schroeder reverberators had three parts: a chain of allpass filters in series, a bank of feedback combs in parallel, and a mixing matrix that makes the output channels. The allpasses, also called diffusers, give a dense run of echoes in the tail.[7] Schroeder chose the allpass delays near 100 milliseconds divided by powers of three, with lengths that are mutually prime (no two share a factor). Five allpasses in series give about 810 echoes per second, close to the 1,000 that he wanted.[7]

The combs give the frequency response the uneven fluctuation of a real room. Schroeder wrote that three or four combs in parallel, with delays that share no common ratio, are needed for a reverb time of one second, and that the loop gain should stay below about 0.85. His paper chose four delays between 30 and 45 milliseconds.[7] Smith gives two early examples, SATREV and John Chowning's JCREV. Each has three allpasses in series and four combs in parallel.[13] Chowning tuned the delays of a later JCREV by ear for a sample rate of 25 kHz.[7]

Too few delay lines give coloration: resonances in the spectrum that are often heard as metallic ringing. Dal Santo and colleagues note that Schroeder and Logan tried to avoid it by chaining allpasses.[9] Jot gave a design rule against it: in each frequency band, all modes should decay at about the same rate, because single modes that ring on sound metallic.[8]

### Freeverb

Freeverb is a public-domain C++ reverb by "Jezar at Dreampoint", and Smith reports that it has a name for careful tuning. For each channel it has eight lowpass-feedback combs in parallel, followed by four Schroeder allpasses in series, for twelve delay lines. The right channel uses the same structure with 23 samples added to each delay length, a value called the stereo spread, so the two outputs differ.[14]

By default the comb feedback is 0.84 and the damping is 0.2. The "room size" control sets the feedback, which must stay below 1 for stability, and the usual maximum is 0.98. At high frequencies the reverb time is set mostly by the allpasses, whose coefficient is fixed at 0.5.[11] Freeverb's allpass stages are not true allpasses: they are a feedback comb followed by a feedforward comb, and they give a flat response only at a coefficient of about 0.618.[15]

### Plate-style networks

Dattorro published a reverb in 1997 in "the style of Griesinger" that imitates a plate. He calls it the smallest network that he found that sounds good, and says that it is more efficient than most others. Four allpass diffusers first scramble the phase of the input, so that the loop does not repeat it as clear cycles. The signal then enters a "tank" of four more diffusers that feed back on themselves in a figure eight. Decay coefficients set how fast the tank loses energy, and lowpass filters inside it make high frequencies die faster. A lowpass at the input limits the bandwidth.[4]

Two delay lines in the tank are slowly modulated, at about 1 Hz and by about eight samples. The small changes of pitch break up strong resonances and in effect add more of them. Dattorro writes that without this modulation, the space that the network imitates sounds as if a picket fence surrounds it. He adds that some engineers do not want a real room, whose reflections take time to build. They want dense reflections at once and a smooth decay, which is the sound of a plate. Some favored commercial reverbs are colored, he notes, and listeners differ on them.[4]

### Feedback delay networks

A feedback delay network (FDN) has several delay lines of different lengths. Their outputs pass through a feedback matrix, which mixes them before they return to the inputs. It is a feedback comb in which the single delay becomes a set of delays and the single gain becomes a matrix.[8] If the matrix is diagonal, the network falls back to parallel combs.[9] Jot and Chaigne designed in two stages. The first stage is a lossless network, whose matrix keeps all energy so that it rings forever. Rocchesso and Smith write that a good lossless prototype answers a click with even white noise. The second stage adds an attenuation filter to each delay line, with a loss that grows with the delay's length, so that every mode decays at the rate that the target reverb time gives.[8][9]

Coloration is worse with fewer delay lines. Dal Santo and colleagues write that with fewer than about 16 lines, a fast build-up of echoes becomes harder. In 2025 they tuned the matrix and gains of an FDN with four delay lines by numerical optimization, and a [[listening test|Background/Listening tests]] found less coloration in the late tail.[9]

## Delay effects

### Tape echo

A tape echo machine records the sound on a loop of tape. The tape then reaches a playback head, and the time that it takes to get there is the delay. An erase head clears the tape before the next pass. A faster motor gives a shorter delay. The "intensity" control sends part of the output back to the input. At full intensity the repeats never stop, and the machine self-oscillates. Small changes in tape speed give a slight wobble of pitch, which sounds like a mild chorus when mixed with the dry sound. Loud signals overdrive the tape, an effect known as tape saturation.[16] This wobble is called wow and flutter.[12]

Roland did not invent tape echo. Bybee writes that early portable units used a single short loop of tape and broke easily, and that the short "slapback" echo was a key sound of early rock and roll records.[5] Roland's RE-201 Space Echo combined tape echo with spring reverb, and Bybee dates it to 1974.[5] Another page on Roland's site gives 1982, and says that production stopped in 1990.[16] The RE-201 had three playback heads, and its bass and treble controls acted only on the repeats.[16] Combining the heads in different ways gives rhythmic patterns. In White's description, each pass through the loop re-records the signal, so each repeat loses some treble, gains distortion and picks up more tape wear. Wear on the machine, such as dents in the pinch roller, adds wow and flutter, although the RE-201 had only a little.[12]

### Dub delay

Dub began in Jamaica in the late 1960s with the engineer Osbourne Ruddock, known as King Tubby. Lee "Scratch" Perry's Black Ark studio in Kingston made some of the best-known dub mixes of the 1970s.[17] Sean Williams, in a 2012 chapter, argues that Tubby's sound came from the way he put his equipment to new uses, among it a high-pass filter and a four-track tape recorder, and that the limits of these machines shaped his work.[18]

Andrea Terrano, writing in Sound On Sound in 2007, gives a method for a dub echo with a mixing desk and a delay unit. The delay time is about 0.7 seconds, in a triplet feel, with feedback raised until each repeat sounds four or five times. In a digital setup, a loop that feeds the delay back into itself should have an EQ or filter on the return that cuts some high frequencies, so that the frequencies that suffer most from digital phasing do not circulate. A [[limiter|Background/Dynamics processing]] on the return keeps the echoes from building up until they distort. Engineers also put a phaser or a reverb on the delay return.[17] White calls a sound set just short of self-oscillation a classic dub technique.[12] On Boss's RE-202 pedal, reviewed in 2022, full intensity gives what he calls dub-style runaway oscillation.[6]

## Cost

The main cost of a delay-based effect is memory for its delay lines and the arithmetic for each sample. A real concert hall has several hundred thousand poles and zeros (resonances and anti-resonances) in the audio band, so a direct model would be far too costly. Rocchesso and Smith write that a reverberator must instead capture what the ear notices at a reasonable cost.[8] Dattorro derives from Schroeder's work a need for about three resonances per hertz for a colorless sound. At a sample rate of 20 to 24 kHz, which he says suffices for a room, this means about 30,000 resonances and 64K words of delay memory. That was too costly in the 1960s.[4] His own plate network uses about 22K words at a sample rate of about 30 kHz, which shows that the memory rule is not strict. The density of echoes in time matters as much.[4]

Freeverb needs twelve delay lines for each channel, each with one comb or allpass.[14] In an FDN, each sample needs an update of the delay lines and a product of the feedback matrix with a vector. For a general matrix of size `N`, this takes about `N^2` multiplications and additions.[8] The Householder matrix that Jot proposed needs at most one multiplication and `2N - 1` additions, and none of the multiplications when `N` is a power of two.[19] Rocchesso and Smith proposed circulant feedback matrices. The product with such a matrix is a circular convolution, and when `N` is a power of two it can be done with fast Fourier transforms, which is efficient in hardware.[8] Smaller networks are cheaper but color the sound more, which is the trade-off that Dal Santo and colleagues set out to reduce.[9]

## See also

- [[Real-time audio programming|Background/Real-time audio programming]]
- [[Web Audio API|Background/Web Audio API]]
- [[FM synthesis|Background/FM synthesis]]
- [[Voice budget|Background/Voice budget]]
- [[Plucked strings|Background/Plucked strings]]
- [[Feedback delay networks|Background/Feedback delay networks]]

## References

1. White, Paul (October 2001). ["Advanced Reverberation: Part 1"](https://www.soundonsound.com/techniques/advanced-reverberation-part-1). *Sound On Sound*. Retrieved December 6, 2026.
2. Smith, Julius O., III. ["Feedback Comb Filters"](https://ccrma.stanford.edu/~jos/pasp/Feedback_Comb_Filters.html). *Physical Audio Signal Processing*. CCRMA, Stanford University. Retrieved December 6, 2026.
3. O'Bryan, Jason (September 2025). ["The Golden Age Of Reverb Chambers"](https://www.soundonsound.com/techniques/golden-age-reverb-chambers). *Sound On Sound*. Retrieved December 6, 2026.
4. Dattorro, Jon (1997). ["Effect Design, Part 1: Reverberator and Other Filters"](https://ccrma.stanford.edu/~dattorro/EffectDesignPart1.pdf). *Journal of the Audio Engineering Society*. 45 (9): 660-684.
5. Bybee, Jim. ["The Roland RE-201 Space Echo Story"](https://www.roland.com/uk/blog/the-roland-re-201-space-echo-story/). *Roland*. Retrieved December 6, 2026.
6. White, Paul (August 2022). ["Boss Space Echo RE-202 & RE-2"](https://www.soundonsound.com/reviews/boss-space-echo-re-202-re-2). *Sound On Sound*. Retrieved December 6, 2026.
7. Smith, Julius O., III. ["Schroeder Reverberators"](https://ccrma.stanford.edu/~jos/pasp/Schroeder_Reverberators.html). *Physical Audio Signal Processing*. CCRMA, Stanford University. Retrieved December 6, 2026.
8. Rocchesso, Davide; Smith, Julius O. (1997). ["Circulant and Elliptic Feedback Delay Networks for Artificial Reverberation"](https://www.di.univr.it/documenti/ArticoloRivista/allegato/allegato574545.pdf). *IEEE Transactions on Speech and Audio Processing*. 5 (1): 51-63.
9. Dal Santo, G.; Prawda, K.; Schlecht, S. J.; et al. (2025). ["Optimizing tiny colorless feedback delay networks"](https://doi.org/10.1186/s13636-025-00401-w). *EURASIP Journal on Audio, Speech, and Music Processing*. 2025: 13. doi:10.1186/s13636-025-00401-w.
10. Smith, Julius O., III. ["Allpass Filters"](https://ccrma.stanford.edu/~jos/pasp/Allpass_Filters.html). *Physical Audio Signal Processing*. CCRMA, Stanford University. Retrieved December 6, 2026.
11. Smith, Julius O., III. ["Lowpass-Feedback Comb Filter"](https://ccrma.stanford.edu/~jos/pasp/Lowpass_Feedback_Comb_Filter.html). *Physical Audio Signal Processing*. CCRMA, Stanford University. Retrieved December 6, 2026.
12. White, Paul. ["Space Echo Sounds and How to Use Them"](https://articles.boss.info/space-echo-sounds-and-how-to-use-them/). *BOSS Articles*. Retrieved December 6, 2026.
13. Smith, Julius O., III. ["Example Schroeder Reverberators"](https://ccrma.stanford.edu/~jos/pasp/Example_Schroeder_Reverberators.html). *Physical Audio Signal Processing*. CCRMA, Stanford University. Retrieved December 6, 2026.
14. Smith, Julius O., III. ["Freeverb"](https://ccrma.stanford.edu/~jos/pasp/Freeverb.html). *Physical Audio Signal Processing*. CCRMA, Stanford University. Retrieved December 6, 2026.
15. Smith, Julius O., III. ["Freeverb Allpass Approximation"](https://ccrma.stanford.edu/~jos/pasp/Freeverb_Allpass_Approximation.html). *Physical Audio Signal Processing*. CCRMA, Stanford University. Retrieved December 6, 2026.
16. ["Demystifying the Magic of Tape Echo"](https://www.roland.com/uk/blog/demystifying-magic-tape-echo/). *Roland*. Retrieved December 6, 2026.
17. Terrano, Andrea (July 2007). ["Dub Mixing"](https://www.soundonsound.com/techniques/dub-mixing). *Sound On Sound*. Retrieved December 6, 2026.
18. Williams, Sean (2012). ["Tubby's dub style: The live art of record production"](https://www.research.ed.ac.uk/en/publications/tubbys-dub-style-the-live-art-of-record-production/). In *The Art of Record Production: An Introductory Reader for a New Academic Field*. Ashgate. 235-246. ISBN 9781409406785.
19. Smith, Julius O., III; Lee, Nelson (2007). ["Householder Feedback Matrix"](https://ccrma.stanford.edu/realsimple/Reverb/Householder_Feedback_Matrix.html). *Artificial Reverberation and Spatialization*. CCRMA, Stanford University. Retrieved December 6, 2026.
