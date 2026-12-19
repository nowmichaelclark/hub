# Data-driven game audio

---

In game development, **data-driven game audio** is a way of building a game's sound in which the behavior of each sound is stored as data that sound designers edit, not as program code. The game only names a sound event when something happens, and the data decides which files play, how loud they are and how they change while they play. Valve's engines work in this way. The Portal 2 branch of the Source engine added stacks of small operators to its sound definitions, and Source 2 keeps its sounds in sound event files that can inherit from each other. Audio middleware such as Wwise rests on the same split between the designer's data and the programmer's code.

A related tradition comes from computer music. Max, which Miller Puckette developed at IRCAM in Paris in the 1980s, and its open-source successor Pure Data (Pd) let a user build a sound program by joining boxes on the screen. Both systems separate two kinds of work. Control computations happen at irregular moments, such as a key press or a timer, while audio computations make a steady stream of samples. Audio is computed in blocks of samples, so control has a coarser grain in time than the sound itself. Csound has the same split in its control-rate and audio-rate variables.

| **Data-driven game audio** | |
|---|---|
| Field | Game audio; computer music |
| Main idea | Sound behavior kept as data that designers edit |
| Source engine (Portal 2 branch) | Soundscripts with operator stacks |
| Source 2 | Sound events in .vsndevts files |
| Graphical patchers | Max (IRCAM, 1980s); Pure Data (UC San Diego, 1990s) |
| Two rates | Control rate (events at irregular times); audio rate (every sample) |
| Pd block size | 64 samples by default |

**Contents**

- 1 Definition
- 2 Designers and programmers
- 3 Valve's sound systems
  - 3.1 Operator stacks
  - 3.2 Sound events in Source 2
  - 3.3 Mix groups and voice counts
- 4 Max and Pure Data
  - 4.1 History
  - 4.2 Objects and messages
- 5 Control rate and audio rate
  - 5.1 Logical time and blocks
  - 5.2 Crossing between rates
- 6 See also
- 7 References

## Definition

In a data-driven audio system, a sound is defined in a data file that the engine reads, and game code refers to it only by name. Valve's documentation for SteamVR environments, on the Valve Developer Community, a wiki that Valve runs, describes a sound event as a named definition that ties a name to one or more sound files and to settings for playback.[1] The same wiki's guide for Counter-Strike 2 adds that each event has a type and a set of property values that suit that type. Game code, map entities, animations or other events can then start, change or stop the event by its name.[2]

Node-based tools go a step further and build the behavior of a sound from small units joined together. In Max and Pd, a program is called a patch and looks like a flowchart: the user places objects on the screen and joins them with patch cords, and the objects pass messages to each other along the cords.[3] Puckette calls this the Max paradigm, a way of putting ready-made building blocks together into setups for live computer music. In his account it has three parts: a protocol for scheduling, a way of dividing work into modules, and a graphical editor for patches.[4]

## Designers and programmers

[[Audio middleware|Background/Audio middleware concepts]] divides the work of game sound between two roles. Audiokinetic's guide to Wwise says that audio objects are made and managed only by the sound designer inside the Wwise application, and that programmers cannot reach them through the software development kit. The designer makes events, each a list of actions such as play, stop, pause or set volume, and the programmer posts an event from game code by its name or ID. A change to the actions of an event takes effect in the game with no need to recompile the code. The designer then packs events into SoundBanks, which the game loads.[5]

Valve's Portal 2 team worked in a similar way. In a magazine feature by Richard Wentk and John Broomhall, the composer Mike Morasky described the game's sound operator system as open and scalable. Because the system was open, staff could adapt it or add features without help from engineers, and its core was divided into modules so that a new feature carried less risk of bugs that spread to other parts. Sound designers made and refined each sound and then submitted it to a shared database that the team and the testers used.[6]

## Valve's sound systems

### Operator stacks

Operator stacks came into soundscripts, the text files that define sounds in the Source engine, in the Portal 2 branch of the engine. Counter-Strike: Global Offensive and Dota 2 also support them, and the Valve wiki says that Dota 2, which runs on Source 2, greatly expanded the system and renamed many of its operators. A sound entry turns the system on with the line `soundentry_version 2` and an `operator_stacks` block.[7]

An entry can have up to four stacks, which run at different moments. The prestart stack and the start stack run once when the sound begins, the update stack runs again and again while it plays, and the stop stack runs once when it ends. An operator in the stop stack can hold the sound for a time after the stop, so that it can fade out. An empty update stack gives no sound at all.[7]

Each operator has a name that the designer chooses, a type that fixes what it does, such as `math_float` or `sys_output`, and a set of attributes. An attribute can be a constant or a reference to the output of an earlier operator, written as `@name.output`, and the operators run in the order in which they are listed, so the order matters. In the wiki's example, a `math_random` operator makes a random number between minus three and three, and a `sys_output` operator then uses that number as the start delay of the sound.[7] The list of Portal 2 operators sorts the types into families. Some start or stop other sounds, and others send values such as pitch and speaker volumes back to the sound system. Math operators make and process numbers, get operators read engine data such as console variables, the time and the positions of sources and players, and calc operators run fixed algorithms for distance, falloff, placement in the speakers and occlusion.[8]

Stacks that many sounds share are kept in a file named `sound_operator_stacks.txt`, which is split into blocks of start, update and stop stacks.[9] A sound entry copies one of them with `import_stack` and can then replace single operators by reusing their names. One of the ready-made stacks, `limit_sound`, caps how many copies of a sound can play at once.[7]

### Sound events in Source 2

In Source 2, sounds are defined in sound event files with the extension `.vsndevts`, which the Valve wiki says replace the older soundscripts. An event can name a base event with the `base` key, take its settings and override only some of them.[10] The tools for Half-Life: Alyx give a chain as an example, in which a default zombie footstep inherits from a metal footstep, which in turn inherits from a base footstep event.[11] The `type` key chooses a ready-made kind of sound. In Counter-Strike 2, `csgo_mega` is used for most sounds, `csgo_music` for music, whose level follows the player's music volume setting, and `csgo_3d` for general ambient noise. An addon overrides one of the game's own events by declaring it again in the addon's own sound event file.[2]

The keys of an event cover the files to play, volume, pitch and delay, curves of volume against distance or time, effects presets and reverb, and limits on how many copies may play, such as `instance_limit` and `block_matching_events`.[10] When the files key holds a list, the engine picks one file at random and does not use it again until it has played the rest of the list. An entity in a map, an animation event, a VScript (Lua) script or the Panorama interface can start an event by its name. Events refer to compiled `.vsnd` resources, not to the original audio files, such as `.wav` files.[1]

### Mix groups and voice counts

The `mixgroup` key places a sound in a mix group. The Valve wiki describes the groups as priorities: sounds in a group of lower priority are ducked, or turned down, under sounds of higher priority. It lists Ambient and World as groups of low priority, and Footsteps, Weapons, Explosions, Foley and UI as groups of high priority.[10]

At GameSoundCon 2026, Morasky, the sound designer David Feise and Carlye Nyte gave a panel named "Valve's Approach to an Open and Flexible Audio Engine", according to GamesRadar+.[12] The conference took place on October 20 and 21, 2026, at the Burbank Convention Center in California.[13] PC Gamer reported that in the questions after the talk, Morasky was asked how Valve manages [[voice counts|Background/Voice budget]], that is, the most sounds that the engine plays at one time.[14] According to GamesRadar+, he described a system of groups that feeds into what Valve calls its HDR system, and he said that each project, such as Deadlock, has its own version of it. Feise answered that groups would need a talk of an hour on their own.[12]

## Max and Pure Data

### History

Max began as the control part of a program called Music500, on which Puckette worked in about 1982. In the summer of 1985 he took it to IRCAM in Paris and renamed it Max in acknowledgement of RTSKED, a real-time scheduler by Max Mathews that he names as probably its most important influence. The first version ran on IRCAM's 4X machine and was first heard at IRCAM's tenth-anniversary concerts, in works by Lancino and Manoury. From the summer of 1987 Puckette rewrote it in C for the Macintosh, and Manoury's piece Pluton, first performed in July 1988, pushed it into a usable musical tool.[4]

With the IRCAM Signal Processing Workstation (ISPW), Puckette added tilde objects for audio signal processing. The real-time part, named FTS, ran on the ISPW, while the graphical interface ran on a NeXT computer. David Zicarelli turned Max into a commercial product and later founded Cycling '74. After Puckette moved to the University of California, San Diego, in 1994, he began Pd, which was open source from the start. Zicarelli took the tilde objects that Puckette wrote for Pd as the starting point for MSP, the audio side of Cycling '74's Max.[4] IEEE Spectrum dates the start of Pd to about 1996. It quotes Puckette as saying that, as an employee of IRCAM, the code he wrote belonged to IRCAM, and that in Pd he changed many things that he thought were bad about Max.[3]

### Objects and messages

Objects that process audio have names that end in a tilde, such as `osc~` in Pd[15] or `cycle~` in Max.[16] In Pd, signal connections are drawn with thicker lines than control connections, and joining an audio outlet to a control inlet is an error. Control messages run depth-first: each message sets off a tree of further messages, which finishes before the next one starts. By convention, an object with several outlets sends from right to left. Only the leftmost inlet, called hot, makes an object produce output, while the other inlets, called cold, store values for later use.[15]

Puckette wrote in 2002 that Max is oriented more toward processes than toward data. He also wrote that it is less a programming environment than, at heart, a scheduler of real-time tasks that also handles the traffic between them.[4] The Max documentation compares the cost of objects. Simple arithmetic such as `*~` is cheap, and `cycle~` is also fairly cheap, since its table lookup needs only a few calculations. The most costly objects, such as filters and FFT objects, do many calculations for each sample.[16] Andy Farnell's book Designing Sound, published by the MIT Press in 2010, uses Pd to build sound objects for video games, film and animation, an approach that it calls [[procedural audio|Background/Procedural sound effects]].[17]

## Control rate and audio rate

Audio signals are sequences of samples at evenly spaced times, so the time of each sample is implicit. Control events come at irregular times, or not at all, so each one needs a time of its own.[18] The Max documentation puts numbers on the gap. Max's scheduler works in milliseconds, about 1,000 times a second, while audio at 44,100 samples per second needs about 44 samples in each millisecond.[16] Csound has three rates for its variables. An i-rate value changes once per note, a k-rate value once per control pass, and an a-rate variable holds a vector of `ksmps` samples that is renewed on each control pass.[19]

### Logical time and blocks

Puckette's textbook The Theory and Technique of Electronic Music gives each computation a logical time, which fixes the first output sample that shows its result. Logical time is kept apart from the time on the clock, so that the results do not depend on how fast the computer runs. With a block size of one, all control work for a moment is done before the sample for that moment. In practice, audio is computed in blocks of `B` samples, and the control work for the whole block is done first, so the output comes `B` samples late. Each call of a unit generator costs about as much as twenty samples, which is an overhead of about 2,000 percent with blocks of one sample and about 30 percent with Pd's default of 64.[20]

Pd interleaves the two kinds of work. Its default block of 64 samples lasts about 1.45 milliseconds at 44,100 hertz, and messages are never passed to objects in the middle of a block. Pd keeps logical time as a 64-bit floating-point number that never goes backward, and it never reorders a calculation for real-time reasons, which keeps it deterministic. A subpatch can set its own block size with `block~`, and `switch~` turns parts of the audio work off to save processing.[15] Puckette wrote that the blocks give control an inherent grain, and that control depends on order while audio suits dataflow better, so the two can confuse users when they share one patch.[4]

In Max, the signal vector size sets how many samples the MSP objects compute at one time, and the I/O vector size sets how many move between MSP and the sound hardware in each transfer.[21] With the option Scheduler in Audio Interrupt, the high-priority scheduler runs in the audio thread once per signal vector, so that timed events line up with the audio. The cost is that events bunch together at the start of each vector, and heavy work in the scheduler can make the audio drop out.[22] The same trade-off between block size, timing and load comes up in [[real-time audio programming|Background/Real-time audio programming]] and [[sample-accurate scheduling|Background/Sample-accurate scheduling]] in general.

### Crossing between rates

In Max, `sig~` and `line~` turn messages into signals, and `snapshot~` reads the value of a signal back as a message, at most once a millisecond.[16] Puckette's textbook compares ways to turn a control stream into audio. The simplest uses the latest control value for every sample, but it gives [[aliasing|Background/Aliasing]] when updates come often compared with the block size. Applying each change at the nearest sample hides the block size, and interpolating between two points is more accurate in time, at the price of more computing and a slight delay. Ramps, each with a start time, a target value and a target time, smooth out sudden jumps, often in amplitude.[18] In Pd, a number sent to a signal inlet becomes a signal automatically, but a signal needs an explicit conversion before it can reach a control inlet.[15]

## See also

- [[Web Audio API|Background/Web Audio API]]
- [[Godot audio|Background/Godot audio]]
- [[Adaptive music|Background/Adaptive music]]
- [[FM synthesis|Background/FM synthesis]]

## References

1. ["SteamVR/Environments/Adding Sound/Soundevents"](https://developer.valvesoftware.com/wiki/SteamVR/Environments/Adding_Sound/Soundevents). *Valve Developer Community*. Valve. Retrieved December 19, 2026.
2. ["Addon Sounds"](https://developer.valvesoftware.com/wiki/Counter-Strike_2_Workshop_Tools/Addon_Sounds). *Counter-Strike 2 Workshop Tools*. Valve Developer Community. Retrieved December 19, 2026.
3. Mandelbaum, Ryan (February 21, 2017). ["Miller Puckette: The Man Behind the Max and Pd Languages (and a Lot of Crazy Music)"](https://spectrum.ieee.org/miller-puckette-the-man-behind-the-max-and-pd-languages-and-a-lot-of-crazy-music). *IEEE Spectrum*. Retrieved December 19, 2026.
4. Puckette, Miller (2002). ["Max at Seventeen"](https://msp.ucsd.edu/Publications/dartmouth-reprint.dir/). *Computer Music Journal*. 26 (4): 31-43.
5. ["Integrating Audio in your Game: The Wwise Approach"](https://www.audiokinetic.com/download/documents/TheWwiseApproach.pdf). *Audiokinetic*. Retrieved December 19, 2026.
6. Wentk, Richard; Broomhall, John. ["Game On"](https://www.audiotechnology.com/PDF/83/AT83_Game_Sound_Design_Portal_2_and_Limbo.pdf). *AudioTechnology*. Retrieved December 19, 2026.
7. ["Soundscripts/Operator Stacks"](https://developer.valvesoftware.com/wiki/Soundscripts/Operator_Stacks). *Valve Developer Community*. Valve. Retrieved December 19, 2026.
8. ["Sound operators"](https://developer.valvesoftware.com/wiki/Sound_operators). *Valve Developer Community*. Valve. Retrieved December 19, 2026.
9. ["Sound operator stacks.txt"](https://developer.valvesoftware.com/wiki/Sound_operator_stacks.txt). *Valve Developer Community*. Valve. Retrieved December 19, 2026.
10. ["Soundscape (Source 2)"](https://developer.valvesoftware.com/wiki/Soundscape_(Source_2)). *Valve Developer Community*. Valve. Retrieved December 19, 2026.
11. ["Addon Sounds"](https://developer.valvesoftware.com/wiki/Half-Life:_Alyx_Workshop_Tools/Addon_Sounds). *Half-Life: Alyx Workshop Tools*. Valve Developer Community. Retrieved December 19, 2026.
12. Wood, Austin (October 22, 2026). ["Valve dev mentions rumored Half-Life game HLX at a presentation, coworker immediately calls him out: 'Nice work'"](https://www.gamesradar.com/games/fps/valve-dev-mentions-rumored-half-life-game-hlx-at-a-presentation-coworker-immediately-calls-him-out-nice-work/). *GamesRadar+*. Retrieved December 19, 2026.
13. ["GameSoundCon 2026 Schedule"](https://www.gamesoundcon.com/schedule). *GameSoundCon*. Retrieved December 19, 2026.
14. Chalk, Andy (October 22, 2026). ["Half-Life 3 re-re-re-confirmed: A Valve dev just said 'HLX' out loud"](https://www.pcgamer.com/games/fps/half-life-3-re-re-re-confirmed-a-valve-dev-just-said-hlx-out-loud/). *PC Gamer*. Retrieved December 19, 2026.
15. Puckette, Miller. ["Pure Data Manual"](https://msp.ucsd.edu/Pd_documentation/x2.htm). *University of California, San Diego*. Retrieved December 19, 2026.
16. ["How MSP Works: Max Patches and the MSP Signal Network"](https://docs.cycling74.com/legacy/max8/tutorials/03_msphowmspworks). *Max 8 Documentation*. Cycling '74. Retrieved December 19, 2026.
17. Farnell, Andy (2010). [*Designing Sound*](https://www.penguinrandomhouse.com/books/655213/designing-sound-by-andy-farnell/). The MIT Press. ISBN 9780262014410.
18. Puckette, Miller. ["Control streams"](https://msp.ucsd.edu/techniques/latest/book-html/node43.html). *The Theory and Technique of Electronic Music*. Retrieved December 19, 2026.
19. ["Types, Constants and Variables"](https://csound.com/manual/OrchKvar.html). *Csound*. Retrieved December 19, 2026.
20. Puckette, Miller. ["Control"](https://msp.ucsd.edu/techniques/latest/book-html/node42.html). *The Theory and Technique of Electronic Music*. Retrieved December 19, 2026.
21. ["MSP: Audio Input and Output"](https://docs.cycling74.com/max8/tutorials/04_mspaudioio). *Max 8 Documentation*. Cycling '74. Retrieved December 19, 2026.
22. ["Scheduler and Priority"](https://docs.cycling74.com/userguide/scheduler/). *Cycling '74 Documentation*. Retrieved December 19, 2026.
