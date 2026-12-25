# Audio middleware concepts

---

In video game development, **audio middleware** is software that sits between a game and its sound files, so that sound designers can build the behavior of the game's audio in a separate tool. The two best-known products are Wwise, made by Audiokinetic, and FMOD, made by Firelight Technologies. Each has two parts: an authoring application in which the designer arranges sounds and rules, and a runtime sound engine that the game links in and calls while it runs. Programmers send the middleware a small set of named messages and values, and the rules that the designer built decide what is heard.

A handful of ideas cover most of the work. An event is a named sound action that the game asks for, such as a footstep or the start of the music. Parameters, called RTPCs in Wwise, carry changing numbers from the game, such as speed or distance, and the designer maps them to volume, pitch or filters. States change sound properties across the whole game, while switches choose between versions of a sound, such as footsteps for each ground surface. Containers group sounds and decide which one plays, and buses mix groups of sounds together on their way to the speakers. In Wwise, properties set on a parent object pass down to the objects inside it, so one change can adjust many sounds. Finished content is packed into banks that the game loads into memory.

| **Audio middleware concepts** | |
|---|---|
| Field | Game audio |
| Main products | Wwise (Audiokinetic); FMOD (Firelight Technologies) |
| Parts | Authoring tool; runtime sound engine |
| Core objects | Events; parameters (RTPCs); states; switches; buses |
| Grouping | Containers (Wwise); instruments (FMOD) |
| Packaging | SoundBanks (Wwise); banks (FMOD) |
| Wwise maker | Audiokinetic, Montreal, founded 2000 |
| FMOD maker | Firelight Technologies, Melbourne, founded January 2002 |

**Contents**

- 1 Definition
- 2 History
  - 2.1 Wwise
  - 2.2 FMOD
- 3 Principles
  - 3.1 Events
  - 3.2 Parameters and RTPCs
  - 3.3 States and switches
  - 3.4 Containers and instruments
  - 3.5 Buses and mixing
  - 3.6 Property inheritance
  - 3.7 Banks
- 4 See also
- 5 References

## Definition

Audiokinetic says that one goal of Wwise was a clear division of work between programmers and sound designers. In its model, the designer builds sound objects in the authoring tool, and the programmer handles the game's objects and listeners in code. The game drives the audio by posting events, and it passes game information to Wwise as game syncs, a group that includes states, switches and RTPCs.[1] Brett Paterson, the original developer of FMOD, told GamingBolt in 2015 that FMOD Studio has an interface in the style of a digital audio workstation (DAW), comparable to Ableton, Logic or Pro Tools, for making interactive sound events and music. Programmers use a runtime API in the game to connect it with its sound content.[2]

The authoring side and the runtime side meet through names. The FMOD manual defines an event as a piece of sound content that game code can start, control and stop, and parameters as values that game code can update through the FMOD Studio API at any time.[3] On the Wwise side, the actions inside an event decide the result, and one Audiokinetic example is an event that lowers the volume of the music bus by 10 dB.[1]

## History

### Wwise

Audiokinetic was founded in 2000 by Martin H. Klein and a team from the music, film and games industries, and it has its headquarters in Montreal, Quebec. Its main product, Wwise, joins a runtime sound engine with an authoring application for interactive audio.[4] In 2006, *Mix* magazine reviewed Wwise version 2006.2.1, which then ran on Windows, Xbox 360 and PlayStation 3 and came as a sound engine SDK (software development kit) with an authoring tool. *Mix* named FASA Studio's *Shadowrun* as the first game to use Wwise in production.[5] Audiokinetic filed a United States patent application on December 12, 2006, for a tool that authors media content through a hierarchy of sound objects. It names Martin Klein and Simon Ashby among the inventors, was published on August 9, 2007, and is now listed as abandoned.[6]

Sony Interactive Entertainment announced on January 8, 2019, that it would buy Audiokinetic. At that time, Sony said that Wwise was used in more than 500 titles shipped each year, on consoles, mobile devices, desktop computers and AR/VR systems. Sony said Audiokinetic would keep working independently and would keep licensing its tools for many platforms.[4]

### FMOD

Firelight Technologies was founded in Melbourne, Australia, in January 2002. Its chief executive, Brett Paterson, wrote the original FMOD. In 2010, GameSpot reported that the company had 11 full-time staff and sold mostly to developers outside Australia, and it listed games that used FMOD, among them *BioShock*, *World of Warcraft* and the *Guitar Hero* series. Its products then included the FMOD Ex programming interface and the FMOD Designer tool.[7] In March 2012, Firelight introduced FMOD Studio, with a multi-track editor, a mixer deck that works with hardware control surfaces and a live tool for creating, editing and mixing audio in real time. The report added that it was designed to use fewer resources than FMOD Designer.[8] In 2008, *MCV* reported Paterson's account, from an interview with music4games, that FMOD Designer had started about four years before as a basic tool. The company moved its effort to it after sound designers at the Game Developers Conference kept asking for tools.[9] FMOD began as an interface for programmers that loaded sounds and played them in 3D, and it later grew into FMOD Studio, which Paterson called a professional tool suite.[2]

## Principles

### Events

An event is the basic object that the game calls. In Wwise, each event holds one or more actions, such as play, stop or set volume, and applies them to sound objects or groups of objects. Programmers post events from the game code, and each action in an event can act on all objects or on one game object.[1] *Mix* described a single Wwise event that triggers several layered sounds, such as a rifle shot with a separate boom layer. Events can also apply effects and broad level changes to a group, such as voice ducking, which lowers other sounds while a voice plays.[5]

FMOD events can play many times at once, because the game creates instances of them. Each instance shares the event's content but has its own timeline position, 3D position, random results and parameter values.[10] Inside an FMOD event, an action sheet triggers its instruments as soon as the event starts, while a parameter sheet triggers an instrument when its parameter reaches certain values.[3] An FMOD event is 3D when its sound depends on where it is relative to the listener, and 2D when it does not.[11]

### Parameters and RTPCs

A parameter carries a changing number from the game into the sound design. In Wwise, such a value is called a game parameter, and the link from it to a sound property is a real-time parameter control (RTPC). The Audiokinetic patent application describes the RTPC as a graph with control points that maps each value of the game parameter to a value of a sound property.[6] In one Audiokinetic blog example, a forward-speed game parameter with a range of 0 to 25,000 raises the pitch of an engine loop once it passes 12,500, and a distance value crossfades between near and far explosion sounds.[12]

FMOD has three kinds of user parameter. A continuous parameter takes any decimal value between a minimum and a maximum, a discrete parameter takes whole numbers, and a labeled parameter takes one of a list of names that have no natural order. A local parameter can have a different value in each event instance, while a global parameter has one value for the whole project and can also control the mixer. Built-in parameters update by themselves from the 3D positions of the event and the listener, and they include distance, direction, elevation and speed. A designer links a parameter to a property with an automation curve, which is a line graph of the property's value against the parameter's value.[13] A 2024 video guide by the sound designer Sergio Ronchetti for *A Sound Effect* also teaches continuous, discrete and labeled parameters, and built-in parameters such as distance and direction.[21] Before FMOD Studio's release, Firelight's lead designer Raymond Biggs told *MCV* in 2011 that its multi-track editor could automate effects from the timeline or from game parameters.[14]

### States and switches

States and switches are both named choices, but they differ in reach. Wwise Help describes states as global changes to the properties of sounds and music, a kind of mixer snapshot that answers a change in the game without new audio files. Its example is an underwater state that lowers the volume of gunfire and grenade sounds that are already playing and adds a low-pass filter to them.[15] In 2009, Simon Ashby of Audiokinetic told the audio designer Rob Bridgett that the state mechanism works like a set of mixer snapshots, with custom transitions between them.[16] A switch stands for one of the alternatives of an element of the game, such as the ground surface, the weather or a weapon, and a switch container plays the objects assigned to the switch that is active. In the Help's example, a character's footsteps change from concrete sounds to grass sounds when the character walks from concrete onto grass.[17] The Audiokinetic patent application describes states as global changes to the properties of the objects that subscribe to them, which lets a designer reuse the same sounds in new conditions without copies. It also groups switches into switch groups, which game parameters can drive.[6] *Mix* also used footsteps to explain the switch container, which picks between groups of footstep sounds, such as concrete and grass, by the surface under the player.[5]

### Containers and instruments

Containers let a designer group sounds and choose how they play. Audiokinetic's overview names random, sequence and switch behaviors, and gives the example of a random container that holds several gunshot recordings.[1] The patent application adds that containers can hold sound objects and other containers, that a random container can weight its choices and can avoid repeats with a shuffle mode, that a sequence container follows a playlist, and that a switch container chooses its content from the current switch, state or RTPC.[6] In an Audiokinetic blog example, a blend container holds near and far explosion sounds and crossfades between them as a distance value changes.[12]

FMOD groups sounds with instruments, which are placed inside an event. A multi instrument holds a list of possible sounds to play, rather than one audio file. A scatterer instrument works like a multi instrument but also spreads its sounds in time and in space. An event instrument plays an instance of another event, so events can be nested. Random modulators give each trigger a random change, and in FMOD a random volume change can only make a sound quieter, while a random pitch change can go up or down.[11]

### Buses and mixing

A bus takes the output of many sounds and mixes them into one signal, called a submix, that has its own volume and effects. In FMOD, events and buses route into group buses, which route on to the master bus, and the master bus makes the final mix for the speakers. A return bus does not accept routing; instead, a send copies the signal at one point in a chain and feeds the copy to the return bus. Return buses suit an effect that many events or buses share, and a new FMOD project includes a return bus for [[reverb|Background/Reverb and delay]].[18] In Bridgett's 2009 article, Tom Colvin of Ninja Theory said that FMOD gave *Heavenly Sword* a hierarchy of buses, each with a volume and a pitch that could change in real time.[16] In Wwise, the buses form the Master-Mixer hierarchy, which groups sounds into parts of the final mix such as dialogue, sound effects, ambience and music.[5] One Audiokinetic blog example gives separate buses to an engine, a boost, explosions, weapons and collisions, and lowers some buses while others play.[12]

FMOD also has two other mixing tools. A VCA sets the volume of buses that do not share a route, and audio does not pass through it. Game code can set the value of a VCA, and the manual says that VCAs often serve as the volume controls on a game's settings screen, for example for sound effects, dialogue and music. A snapshot changes mixer settings while it is active. An overriding snapshot replaces the current values, a blending snapshot suits relative changes, such as a small cut in volume, and the snapshots' order in the project sets their priority.[18] Biggs named mixer snapshots in 2011 as one of the features that users had long asked for.[14] With a live connection to the running game, a designer can adjust the mix while playing.[3] Biggs said in 2011 that FMOD Studio's live update system lets designers and composers change content while the game runs, without a rebuild.[14] Its predecessor FMOD Designer already let a designer audition sounds over a network on the target platform while the game ran, according to *Mix* in 2007.[19]

### Property inheritance

Wwise arranges its sound objects in a tree. In the Actor-Mixer hierarchy, an actor-mixer can hold sounds, containers and other actor-mixers.[5] The patent application explains that properties and behaviors set on a parent are shared by the children below it. It separates absolute properties, which pass down to the children automatically, from relative properties such as volume, whose values add up from level to level into one total. A child can override an inherited setting in the Property Editor.[6] Audiokinetic's overview states the general rule that properties and behaviors can be set at any level of the hierarchy.[1]

The FMOD manual describes shared control of many sounds through the mixer. A group bus mixes the output of many events and buses, so its effects and routing apply to all of them, and a VCA changes the volume of several buses at once.[18]

### Banks

In Wwise, designers package events into SoundBanks, which the game loads so that its code can post those events.[1] Wwise Help explains that the game loads each SoundBank into the platform's memory at a chosen point and can unload it later, so that only the content in use takes up memory. A special initialization bank holds the general data of the project, such as the bus hierarchy and the states, switches and RTPCs, and it must load before the other banks.[20] In FMOD, each event must be assigned to a bank, and the bank must be built before the game can use it. The game loads banks to control what is in memory, and the master bank must be loaded before any event plays, so the FMOD manual advises that it stay small.[3] FMOD formats and compresses each bank for the engine version that the game uses.[10]

## See also

- [[Voice budget|Background/Voice budget]]
- [[Real-time audio programming|Background/Real-time audio programming]]
- [[Dynamics processing|Background/Dynamics processing]]
- [[Procedural sound effects|Background/Procedural sound effects]]

## References

1. ["Integrating Audio in your Game: The Wwise Approach"](https://www.audiokinetic.com/download/documents/TheWwiseApproach.pdf). *Audiokinetic*. Retrieved December 20, 2026.
2. Sayed, Rashid (March 6, 2015). ["FMOD Studio Interview: Crafting Interactive Sound for the Current Generation (and Beyond)"](https://gamingbolt.com/fmod-studio-interview-crafting-interactive-sound-for-the-current-generation-and-beyond). *GamingBolt*. Retrieved December 19, 2026.
3. ["FMOD Studio Concepts"](https://www.fmod.com/docs/2.03/studio/fmod-studio-concepts.html). *FMOD Studio User Manual 2.03*. Firelight Technologies. Retrieved December 19, 2026.
4. ["Sony Interactive Entertainment to Acquire Audiokinetic, a Leading Provider of Interactive Audio Solutions to the Gaming Industry"](https://sonyinteractive.com/en/press-releases/sony-interactive-entertainment-to-acquire-audiokinetic-a-leading-provider-of-interactive-audio-solutions-to-the-gaming-industry/). *Sony Interactive Entertainment*. January 8, 2019. Retrieved December 19, 2026.
5. Henein, Michel (October 1, 2006). ["Technology Spotlight: Audiokinetic Wwise"](https://www.mixonline.com/technology/technology-spotlight-audiokinetic-wwise-371260). *Mix*. Retrieved December 19, 2026.
6. Klein, Martin; Ashby, Simon; Michaud, Nicolas; et al. (August 9, 2007). ["Tool for authoring media content for use in computer applications or the likes and method therefore"](https://patents.google.com/patent/US20070185909A1/en). *US Patent Application 2007/0185909 A1*. Google Patents. Retrieved December 19, 2026.
7. Parker, Laura (February 18, 2010). ["Oz Developer Watch: Firelight Technologies"](https://www.gamespot.com/articles/oz-developer-watch-firelight-technologies/1100-6251086/). *GameSpot*. Retrieved December 19, 2026.
8. Caoili, Eric (March 7, 2012). ["Firelight introduces FMOD Studio audio middleware"](https://www.gamedeveloper.com/audio/firelight-introduces-fmod-studio-audio-middleware). *Game Developer*. Retrieved December 20, 2026.
9. ["Firelight: We've big plans for FMOD"](https://www.mcvuk.com/firelight-weve-big-plans-for-fmod/). *MCV*. May 19, 2008. Retrieved December 19, 2026.
10. ["Glossary"](https://www.fmod.com/docs/2.03/studio/glossary.html). *FMOD Studio User Manual 2.03*. Firelight Technologies. Retrieved December 19, 2026.
11. ["Authoring Events"](https://www.fmod.com/docs/2.03/studio/authoring-events.html). *FMOD Studio User Manual 2.03*. Firelight Technologies. Retrieved December 19, 2026.
12. Hamparsomian, Alexander. ["Wwise: Intimidating at First Glance – Until You Actually Start Using It"](https://www.audiokinetic.com/en/blog/wwise-intimidating-at-first-glance-until-you-actually-start-using-it). *Audiokinetic Blog*. Retrieved December 19, 2026.
13. ["Parameters"](https://www.fmod.com/docs/2.03/studio/parameters.html). *FMOD Studio User Manual 2.03*. Firelight Technologies. Retrieved December 19, 2026.
14. ["Opening the DAW"](https://mcvuk.com/development-news/opening-the-daw/). *MCV*. October 19, 2011. Retrieved December 20, 2026.
15. ["Working with States"](https://www.audiokinetic.com/en/public-library/2026.1.5_9357/?source=Help&id=working_with_states). *Wwise Help 2026.1.5*. Audiokinetic. Retrieved December 20, 2026.
16. Bridgett, Rob (June 18, 2009). ["The Game Audio Mixing Revolution"](https://www.gamedeveloper.com/audio/the-game-audio-mixing-revolution). *Game Developer*. Retrieved December 20, 2026.
17. ["Working with Switches"](https://www.audiokinetic.com/en/public-library/2026.1.5_9357/?source=Help&id=working_with_switches). *Wwise Help 2026.1.5*. Audiokinetic. Retrieved December 20, 2026.
18. ["Mixing"](https://www.fmod.com/docs/2.03/studio/mixing.html). *FMOD Studio User Manual 2.03*. Firelight Technologies. Retrieved December 19, 2026.
19. Brandon, Alexander (May 1, 2007). ["Audio Middleware, Part 3"](https://www.mixonline.com/sfp/audio-middleware-part-3-369340). *Mix*. Retrieved December 20, 2026.
20. ["Managing SoundBanks"](https://www.audiokinetic.com/en/public-library/2026.1.5_9357/?source=Help&id=managing_soundbanks). *Wwise Help 2026.1.5*. Audiokinetic. Retrieved December 20, 2026.
21. Andersen, Asbjoern (October 3, 2024). ["Supercharge Your FMOD Game Audio Skills – with Sergio Ronchetti"](https://www.asoundeffect.com/fmod-game-audio-guide/). *A Sound Effect*. Retrieved December 25, 2026.
