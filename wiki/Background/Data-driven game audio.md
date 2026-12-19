# Data-driven game audio

---

In game development, **data-driven game audio** is a way of building a game's sound in which the behavior of each sound is stored as data that sound designers edit, not as program code. The game only names a sound event when something happens, and the data decides what plays and how. Audio middleware such as Wwise rests on this split between the designer's data and the programmer's code. Valve's engines work in a similar way. Its staff describe the sound system of Portal 2 and the audio engine of Source 2 as open systems that the sound team can extend, and Valve's games choose spoken lines by matching rules that writers keep in text files.

A related tradition comes from computer music. Max, which Miller Puckette developed at IRCAM in Paris in the 1980s, and its open-source successor Pure Data (Pd) let a user build a sound program by joining boxes on the screen. Both systems separate two kinds of work. Control computations happen at irregular moments, such as a key press or a timer, while audio computations make a steady stream of samples. Audio is computed in blocks of samples, so control has a coarser grain in time than the sound itself. Csound has the same split in its control-rate and audio-rate variables.

| **Data-driven game audio** | |
|---|---|
| Field | Game audio; computer music |
| Main idea | Sound behavior kept as data that designers edit |
| Portal 2 | Open sound operator system |
| Source 2 | Sound events with hierarchical inheritance |
| Valve dialog | Writers' rules matched against facts about the world |
| Graphical patchers | Max (IRCAM, 1980s); Pure Data (UC San Diego, 1990s) |
| Two rates | Control rate (events at irregular times); audio rate (every sample) |
| Pd block size | 64 samples by default |

**Contents**

- 1 Definition
- 2 Designers and programmers
- 3 Valve's sound systems
  - 3.1 Portal 2
  - 3.2 Source 2
  - 3.3 Dialog rules
  - 3.4 Voice counts
- 4 Max and Pure Data
  - 4.1 History
  - 4.2 Objects and messages
- 5 Control rate and audio rate
  - 5.1 Logical time and blocks
  - 5.2 Crossing between rates
- 6 See also
- 7 References

## Definition

In a data-driven audio system, the sound designer sets the behavior of a sound in data that the engine reads, and game code refers to the sound only by a name or an ID. Audiokinetic's guide to Wwise says that game code posts an event by a string or an ID, and that the designer's later changes take effect in the game with no extra work from the developer.[1]

Node-based tools go a step further and build the behavior of a sound from small units joined together. In Max and Pd, a program is called a patch and looks like a flowchart: the user places objects on the screen and joins them with patch cords, and the objects pass messages to each other along the cords.[2] Puckette calls this the Max paradigm, a way of putting ready-made building blocks together into setups for live computer music. In his account it has three parts: a protocol for scheduling, a way of dividing work into modules, and a graphical editor for patches.[3]

## Designers and programmers

[[Audio middleware|Background/Audio middleware concepts]] divides the work of game sound between two roles. Audiokinetic's guide to Wwise says that audio objects exist only in the Wwise application, where the sound designer makes and manages them, and that the software development kit does not expose them to programmers. The designer makes events, whose actions set whether objects play, stop or pause, and the programmer posts an event from game code. The designer then packs events into SoundBanks, which the game loads.[1]

Valve's Portal 2 team worked in a similar way. In a magazine feature by Richard Wentk and John Broomhall, the composer Mike Morasky described the game's sound operator system as open and scalable. Because the system was open, staff could adapt it or add features without help from engineers, and its core was divided into modules so that a new feature carried less risk of bugs that spread to other parts. Sound designers made and refined each sound and then submitted it to a shared database that the team and the testers used.[4]

## Valve's sound systems

### Portal 2

Morasky told the same feature that the Portal 2 system let the team tailor its interactive audio and music to what was happening in the game. He described it as a patchwork of systems, many of which worked across most of the game with no changes, and said that the large audio feature set of the Source engine could be controlled through it.[4]

In an interview with Tyler Wilde of GamesRadar in April 2011, Morasky said that Valve had built a new system for all of the dynamic audio in Portal 2, and that its openness let the team design the interactivity for each part of the gameplay. In puzzles, music was added as the player solved each part, and each new layer came from the device that took part in the mechanic in use. Much of the music was also positional, so its mix and volume changed as the player moved through a space.[5]

### Source 2

In a 2020 interview with Jennifer Walden of A Sound Effect about Half-Life: Alyx, Morasky said that the Source 2 audio engine was built as an open system that could be extended and changed as far as possible, because each Valve game that uses it has different needs. He described two subsystems. One handles game events, starts sounds and manages their positions, spatialization and bus send levels, and the other does lower-level work such as summing buffers and digital signal processing. He also said that the engine has several forms of hierarchical inheritance, so that the team could set behavior at the top level and pass it down to sounds, without editing each of the thousands of sound events in the game.[6]

The sound designer David Feise named the tools that he found most useful. Voice graphs are small chains of signal processing attached to a single sound, such as a low-pass filter whose cutoff depends on the distance to the player. Fixed rotation sound events place the four channels of a looping ambience around the player, and animated sound events move sounds through the world. A global stack is a script that runs all the time and sets global values, such as how far the player is outdoors, which ambient sounds read to set their volume and filtering.[6]

### Dialog rules

The same split between data and code chooses what Valve's characters say. At the Game Developers Conference (GDC) in 2012, Elan Ruskin of Valve gave a talk in the programming track on a system that matches the state of the game against thousands of possible lines kept in a database, so that writers can add special cases without programmers changing code.[7] In his slides, a criterion is a test that returns true or false for one fact about the world, and a rule is a list of criteria that must all be true for the rule to match. A query gathers facts from the speaking character, its memory and the world into one associative array. When a rule matches, its response runs, which can be a voice file, an animation or a script, and the rule with the most criteria wins. Writers added rules to text files, at first with a plain text editor, and Ruskin said that Valve used the system in The Orange Box, Left 4 Dead, Portal and Dota.[8]

### Voice counts

At GameSoundCon 2026, Morasky, Feise and the sound designer Carlye Nyte gave a panel named "Valve's Approach to an Open and Flexible Audio Engine", according to GamesRadar+.[9] The conference took place in October 2026 in Burbank, California.[10] PC Gamer reported that in the questions after the talk, Morasky was asked how Valve manages [[voice counts|Background/Voice budget]], that is, the most sounds that the engine plays at one time.[11] According to GamesRadar+, he described a system of groups that feeds into what Valve calls its HDR system, and he said that each project, such as Deadlock, has its own version of it. Feise answered that groups would need a talk of an hour on their own.[9]

## Max and Pure Data

### History

Max began as the control part of a program called Music500, on which Puckette worked in about 1982. In the summer of 1985 he took it to IRCAM in Paris and renamed it Max in acknowledgement of RTSKED, a real-time scheduler by Max Mathews that he names as probably its most important influence. The first version ran on IRCAM's 4X machine and was first heard at IRCAM's tenth-anniversary concerts, in works by Lancino and Manoury. From the summer of 1987 Puckette rewrote it in C for the Macintosh, and Manoury's piece Pluton, first performed in July 1988, pushed it into a usable musical tool.[3]

With the IRCAM Signal Processing Workstation (ISPW), Puckette added tilde objects for audio signal processing. The real-time part, named FTS, ran on the ISPW, while the graphical interface ran on a NeXT computer. David Zicarelli turned Max into a commercial product and later founded Cycling '74. After Puckette moved to the University of California, San Diego, in 1994, he began Pd, which was open source from the start. Zicarelli took the tilde objects that Puckette wrote for Pd as the starting point for MSP, the audio side of Cycling '74's Max.[3] IEEE Spectrum dates the start of Pd to about 1996. It quotes Puckette as saying that, as an employee of IRCAM, the code he wrote belonged to IRCAM, and that in Pd he changed many things that he thought were bad about Max.[2]

### Objects and messages

Objects that process audio have names that end in a tilde, such as `osc~` in Pd[12] or `cycle~` in Max.[13] In Pd, signal connections are drawn with thicker lines than control connections, and joining an audio outlet to a control inlet is an error. Control messages run depth-first: each message sets off a tree of further messages, which finishes before the next one starts. By convention, an object with several outlets sends from right to left. Only the leftmost inlet, called hot, makes an object produce output, while the other inlets, called cold, store values for later use.[12]

Puckette wrote in 2002 that Max is oriented more toward processes than toward data. He also wrote that it is less a programming environment than, at heart, a scheduler of real-time tasks that also handles the traffic between them.[3] The Max documentation compares the cost of objects. Simple arithmetic such as `*~` is cheap, and `cycle~` is also fairly cheap, since its table lookup needs only a few calculations. The most costly objects, such as filters and FFT objects, do many calculations for each sample.[13] Andy Farnell's book Designing Sound, published by the MIT Press in 2010, uses Pd to build sound objects for video games, film and animation, an approach that it calls [[procedural audio|Background/Procedural sound effects]].[14]

## Control rate and audio rate

Audio signals are sequences of samples at evenly spaced times, so the time of each sample is implicit. Control events come at irregular times, or not at all, so each one needs a time of its own.[15] The Max documentation puts numbers on the gap. Max's scheduler works in milliseconds, about 1,000 times a second, while audio at 44,100 samples per second needs about 44 samples in each millisecond.[13] Csound has three rates for its variables. An i-rate value changes once per note, a k-rate value once per control pass, and an a-rate variable holds a vector of `ksmps` samples that is renewed on each control pass.[16]

### Logical time and blocks

Puckette's textbook The Theory and Technique of Electronic Music gives each computation a logical time, which fixes the first output sample that shows its result. Logical time is kept apart from the time on the clock, so that the results do not depend on how fast the computer runs. With a block size of one, all control work for a moment is done before the sample for that moment. In practice, audio is computed in blocks of `B` samples, and the control work for the whole block is done first, so the output comes `B` samples late. Each call of a unit generator costs about as much as twenty samples, which is an overhead of about 2,000 percent with blocks of one sample and about 30 percent with Pd's default of 64.[17]

Pd interleaves the two kinds of work. Its default block of 64 samples lasts about 1.45 milliseconds at 44,100 hertz, and messages are never passed to objects in the middle of a block. Pd keeps logical time as a 64-bit floating-point number that never goes backward, and it never reorders a calculation for real-time reasons, which keeps it deterministic. A subpatch can set its own block size with `block~`, and `switch~` turns parts of the audio work off to save processing.[12] Puckette wrote that the blocks give control an inherent grain, and that control depends on order while audio suits dataflow better, so the two can confuse users when they share one patch.[3]

In Max, the signal vector size sets how many samples the MSP objects compute at one time, and the I/O vector size sets how many move between MSP and the sound hardware in each transfer.[18] With the option Scheduler in Audio Interrupt, the high-priority scheduler runs in the audio thread once per signal vector, so that timed events line up with the audio. The cost is that events bunch together at the start of each vector, and heavy work in the scheduler can make the audio drop out.[19] The same trade-off between block size, timing and load comes up in [[real-time audio programming|Background/Real-time audio programming]] and [[sample-accurate scheduling|Background/Sample-accurate scheduling]] in general.

### Crossing between rates

In Max, `sig~` and `line~` turn messages into signals, and `snapshot~` reads the value of a signal back as a message, at most once a millisecond.[13] Puckette's textbook compares ways to turn a control stream into audio. The simplest uses the latest control value for every sample, but it gives [[aliasing|Background/Aliasing]] when updates come often compared with the block size. Applying each change at the nearest sample hides the block size, and interpolating between two points is more accurate in time, at the price of more computing and a slight delay. Ramps, each with a start time, a target value and a target time, smooth out sudden jumps, often in amplitude.[15] In Pd, a number sent to a signal inlet becomes a signal automatically, but a signal needs an explicit conversion before it can reach a control inlet.[12]

## See also

- [[Web Audio API|Background/Web Audio API]]
- [[Godot audio|Background/Godot audio]]
- [[Adaptive music|Background/Adaptive music]]
- [[FM synthesis|Background/FM synthesis]]

## References

1. ["Integrating Audio in your Game: The Wwise Approach"](https://www.audiokinetic.com/download/documents/TheWwiseApproach.pdf). *Audiokinetic*. Retrieved December 19, 2026.
2. Mandelbaum, Ryan (February 21, 2017). ["Miller Puckette: The Man Behind the Max and Pd Languages (and a Lot of Crazy Music)"](https://spectrum.ieee.org/miller-puckette-the-man-behind-the-max-and-pd-languages-and-a-lot-of-crazy-music). *IEEE Spectrum*. Retrieved December 19, 2026.
3. Puckette, Miller (2002). ["Max at Seventeen"](https://msp.ucsd.edu/Publications/dartmouth-reprint.dir/). *Computer Music Journal*. 26 (4): 31-43.
4. Wentk, Richard; Broomhall, John. ["Game On"](https://www.audiotechnology.com/PDF/83/AT83_Game_Sound_Design_Portal_2_and_Limbo.pdf). *AudioTechnology*. Retrieved December 19, 2026.
5. Wilde, Tyler (April 14, 2011). ["Portal 2's dynamic music - an interview with composer Mike Morasky, and five tracks to listen to now!"](https://www.gamesradar.com/portal-2s-dynamic-music-an-interview-with-composer-mike-morasky-and-five-tracks-to-listen-to-now). *GamesRadar+*. Retrieved December 19, 2026.
6. Walden, Jennifer (April 15, 2020). ["Designing Half-Life: Alyx's Superb VR Sound"](https://asoundeffect.com/half-life-alyx-vr-sound/). *A Sound Effect*. Retrieved December 19, 2026.
7. Ruskin, Elan (2012). ["AI-driven Dynamic Dialog through Fuzzy Pattern Matching. Empower Your Writers!"](https://gdcvault.com/play/1015317/AI-driven-Dynamic-Dialog-through). *GDC Vault*. Retrieved December 19, 2026.
8. Ruskin, Elan (2012). ["Rule Databases for Contextual Dialog and Game Logic"](https://cdn.fastly.steamstatic.com/apps/valve/2012/GDC2012_Ruskin_Elan_DynamicDialog.pdf). *Valve*. Retrieved December 19, 2026.
9. Wood, Austin (October 22, 2026). ["Valve dev mentions rumored Half-Life game HLX at a presentation, coworker immediately calls him out: 'Nice work'"](https://www.gamesradar.com/games/fps/valve-dev-mentions-rumored-half-life-game-hlx-at-a-presentation-coworker-immediately-calls-him-out-nice-work/). *GamesRadar+*. Retrieved December 19, 2026.
10. Robinson, Andy (October 23, 2026). ["Half-Life 3 speculation grows as Valve developer mentions 'HLX' during stage panel"](https://www.videogameschronicle.com/news/half-life-3-speculation-grows-as-valve-developer-mentions-hlx-during-stage-panel/). *Video Games Chronicle*. Retrieved December 19, 2026.
11. Chalk, Andy (October 22, 2026). ["Half-Life 3 re-re-re-confirmed: A Valve dev just said 'HLX' out loud"](https://www.pcgamer.com/games/fps/half-life-3-re-re-re-confirmed-a-valve-dev-just-said-hlx-out-loud/). *PC Gamer*. Retrieved December 19, 2026.
12. Puckette, Miller. ["Pure Data Manual"](https://msp.ucsd.edu/Pd_documentation/x2.htm). *University of California, San Diego*. Retrieved December 19, 2026.
13. ["How MSP Works: Max Patches and the MSP Signal Network"](https://docs.cycling74.com/legacy/max8/tutorials/03_msphowmspworks). *Max 8 Documentation*. Cycling '74. Retrieved December 19, 2026.
14. Farnell, Andy (2010). [*Designing Sound*](https://www.penguinrandomhouse.com/books/655213/designing-sound-by-andy-farnell/). The MIT Press. ISBN 9780262014410.
15. Puckette, Miller. ["Control streams"](https://msp.ucsd.edu/techniques/latest/book-html/node43.html). *The Theory and Technique of Electronic Music*. Retrieved December 19, 2026.
16. ["Types, Constants and Variables"](https://csound.com/manual/OrchKvar.html). *Csound*. Retrieved December 19, 2026.
17. Puckette, Miller. ["Control"](https://msp.ucsd.edu/techniques/latest/book-html/node42.html). *The Theory and Technique of Electronic Music*. Retrieved December 19, 2026.
18. ["MSP: Audio Input and Output"](https://docs.cycling74.com/max8/tutorials/04_mspaudioio). *Max 8 Documentation*. Cycling '74. Retrieved December 19, 2026.
19. ["Scheduler and Priority"](https://docs.cycling74.com/userguide/scheduler/). *Cycling '74 Documentation*. Retrieved December 19, 2026.
