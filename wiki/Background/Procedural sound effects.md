# Procedural sound effects

---

In sound design, **procedural sound effects** are sound effects that a program generates while it runs, from rules and live input, instead of playing back fixed recordings. The field is often called procedural audio. It is most useful in interactive media such as video games and virtual reality, where the exact action that makes a sound is not known in advance. A procedural model can follow the speed of a footstep, the strength of a gust or the force of an impact, so that each sound differs a little from the last.

Research in the field grew in the late 1990s and early 2000s. Perry Cook built stochastic models of shakers and other particle sounds, and Kees van den Doel and his colleagues drove physical models of struck, scraped and rolling objects from a physics simulation. Andy Farnell's 2010 textbook *Designing Sound* teaches the method with the Pure Data language, through worked examples that range from rain and wind to footsteps and engines. Common building blocks are modal synthesis, filtered noise and random streams of tiny events. Games have adopted the full method only in places, as in the creature voices of *No Man's Sky* and in middleware for wind and swishes. A simpler and much more common practice plays recordings with random changes of pitch and volume so that they do not repeat exactly.

| **Procedural sound effects** | |
|---|---|
| Field | Sound design; sound synthesis |
| Also called | Procedural audio |
| Main uses | Video games; virtual reality; film and animation |
| Early textbook | *Real Sound Synthesis for Interactive Applications*, Perry Cook (2002) |
| Best-known textbook | *Designing Sound*, Andy Farnell (2010) |
| Common methods | Modal synthesis; stochastic event models; filtered noise |
| Example middleware | SoundSeed Air for Wwise |
| Example game | *No Man's Sky* (creature voices) |

**Contents**

- 1 Definition
- 2 History
  - 2.1 Physical models of contact sounds
  - 2.2 Designing Sound
- 3 Methods
  - 3.1 Modal synthesis and contact forces
  - 3.2 Stochastic event models
  - 3.3 Filtered noise
- 4 Sound types
  - 4.1 Footsteps
  - 4.2 Water and rain
  - 4.3 Wind
  - 4.4 Cloth and paper
- 5 Random variation of recordings
- 6 Use in games
- 7 Limits
- 8 See also
- 9 References

## Definition

Dimitris Menexopoulos, Pedro Pestana and Joshua Reiss define procedural audio as sound that is generated in [[real time|Background/Real-time audio programming]] from programmed rules and live input. They describe it as a subset of sound synthesis that suits nonlinear media, such as games, virtual reality and interactive installations.[1] Farnell's publisher describes his approach as treating sound as a process, not as stored data, and calls the result a living sound effect that runs as code.[2]

The sound designer Paul Weir draws a line between two related terms. In his usage, generative audio is randomized under logical rules and need not respond to the player, while procedural audio involves synthesis that is live and interactive. He adds that neither term has an agreed definition.[3]

## History

### Physical models of contact sounds

Perry Cook of Princeton University published his Physically Informed Sonic Modeling (PhISM) work in *Computer Music Journal* in 1997.[4] His textbook *Real Sound Synthesis for Interactive Applications* came out from A K Peters in 2002. The publisher says that it focuses on physical models of interactive real-world sound effects and that it is written for game developers, graphics programmers and makers of virtual reality systems and training simulators. Its chapters cover modal synthesis, filters, strings and air cavities, and one chapter describes a complete system for synthesizing walking.[5]

At SIGGRAPH 2001 two papers tied sound to physics simulation. James O'Brien, Cook and Georg Essl analyzed the moving surfaces of solid objects in a simulation to estimate the pressure waves they would send through the air, and then modeled how those waves reach a listener.[6] Kees van den Doel, Paul Kry and Dinesh Pai presented FoleyAutomatic, a set of real-time methods that produce impact, scraping and rolling sounds for games and animation from 3D models and the forces of a simulation.[7]

### Designing Sound

The MIT Press published Andy Farnell's *Designing Sound* on August 20, 2010, in 688 pages. The book holds that any sound can be built from first principles through analysis and synthesis. Readers build their sound objects in Pure Data (Pd), which is free software. Many of the book's examples start with the physics and nature of a sound before they build a model of it, and the publisher names video games, film and animation as uses.[2]

The book's companion site, branded Applied Scientific Press and subtitled "Procedural Audio for Games and Film", gives Pd patches and audio examples for each chapter. Its 35 practical exercises fall into seven series: artificial sounds such as alarms and sirens; idiophonics such as a bouncing ball, a rolling tin can and a creaking door; nature, from fire and bubbles to thunder and wind; machines, from switches to a helicopter; lifeforms, including footsteps, insects and birds; guns, explosions and a rocket launcher; and science fiction effects.[8]

## Methods

### Modal synthesis and contact forces

In modal synthesis, an object is modeled as a bank of damped resonators, one for each mode of vibration. Each mode has a frequency, a decay rate and a gain that depends on where the object is touched.[7] Cook shows that the modes of a real object, such as a coffee mug, can be measured from a recording and then played back or changed.[4]

FoleyAutomatic runs the physics at video rates but computes the contact forces that excite the modes at audio rates. For an impact, the force follows a short raised-cosine pulse, and the authors found that the length of the pulse conveys the hardness of the contact well. For scraping, a table that holds the roughness profile of a surface is read at a speed in proportion to the speed of contact. The profile is made from fractal noise, whose power falls with frequency by a power law. Rolling uses a similar method with a low-pass filter, but the authors found it less convincing than scraping.[7] In 2001 their Java version could run about 800 modes at 44,100 samples per second on a 900 MHz Pentium III, which they judged enough for about ten fairly complex objects. A bell used its 20 largest modes.[7]

### Stochastic event models

Many sounds, such as maracas, coins in a cup or rain, consist of a large number of small collisions. Cook's Physically Inspired Stochastic Event Modeling (PhISEM) does not track each particle. Instead, each random collision sets off a short burst of noise, which resonant filters then color, while the total energy of the system dies away exponentially. Cook ran simulations with many particles and found that the collisions followed a Poisson distribution, so a simple random process can stand in for the physics. His examples include a tambourine, sleigh bells and bamboo wind chimes, and he names rain, applause and birds as other sounds made of many similar events.[4]

### Filtered noise

Noise passed through filters is a basic source for air and water sounds in Farnell's examples. His rain model sends random pulses into bands of noise, and his wind model shapes noise with band-pass and [[resonant filters|Background/Subtractive synthesis]].[8] The parameters of such filters can then follow a control signal, such as wind speed, so that the sound changes with the state of the scene.[8]

## Sound types

### Footsteps

Farnell's footstep model starts from a walking cycle that one ramp signal drives, which it divides between the left and right feet. Curves shape the force of each foot on the ground, with separate controls for the heel, the roll and the ball of the foot. This force then drives a surface texture, and the patch has textures for snow, grass, dirt, gravel and wood. The audio example shows how the curves, timing and overlap change between walking and running.[8]

Cook's group analyzed recordings of walking, extracted their timing and other features, and then resynthesized them, in work presented in 2002 as "Modeling Bill's Gait".[4] Luca Turchet described a full footstep synthesizer in *Applied Acoustics* in 2016. It combines physical and physically inspired models and covers walking, running and sliding, with shoe types, ground of solid, aggregate, liquid or mixed material, and features of the walker such as body size and foot length. Turchet built it on perceptual relevance, cartoonification, control of timing through parameters, and real-time use, and he tested it in four perceptual experiments.[9]

### Water and rain

Van den Doel wrote in 2004 that the main source of liquid sounds is the vibration of bubbles. He built a model of the sound of one bubble, checked it with a small user study, and then combined many bubble sounds by a stochastic model. The combined model makes streams, pouring water, rivers, rain and breaking waves in real time.[10] Farnell's rain practical starts with pulses whose timing follows a Gaussian distribution, uses them to excite bands of noise, and then adds bubble droplets and the sound of drops on a glass window.[8]

### Wind

Farnell's wind patches derive a varying wind speed from separate gust and squall generators. Simple wind comes from filtered noise, and a howling version adds resonant filters, delay modulation and panning. His full wind scene includes buildings, doorways, branches, wires and tree leaves, with the direction of the wind placed in the stereo field.[8]

Wind against a thin object such as a wire makes an Aeolian tone, a whistle that forms when air flows past a cylinder. Rod Selfridge, Reiss and their colleagues presented a real-time model of this tone in 2016. It uses an empirical formula derived from the equations of fluid dynamics, which avoids slow computation, and its frequencies come close to those measured in a wind tunnel and those from offline simulations.[11]

### Cloth and paper

Cloth sounds come from crumpling and friction, which are costly to simulate directly from physics. Steven An, Doug James and Steve Marschner presented a method at SIGGRAPH 2012 that joins sound models with recordings. Motion events in a cloth animation drive crumpling and friction models, estimated from measurements of real cloth, which produce a rough target sound. The method then picks very short fragments from a database of cloth recordings that match the target and joins them together.[12]

For paper, Thibault Lejemble and colleagues described a real-time simulation of tearing in 2015, in which the motions of the user's hands guide how a tear forms and grows. A procedural synthesis method makes the tearing sound while the user interacts.[13]

## Random variation of recordings

A much simpler technique keeps recorded sounds but changes how they play. Game engines and audio middleware let a designer group several recordings of one action and vary them each time they play. Unity's Audio Random Container, for example, can play its list in order, at [[random|Background/Seeded randomness]] or in a shuffle mode that plays every clip once before any repeats. An option sets how many other clips must play before the same one can play again.[14]

The same container can pick a new volume and a new pitch at random within a minimum and a maximum for each play, with pitch set in cents, a unit of one hundredth of a semitone. Setting both limits to zero turns the randomization off. In its automatic mode, the container can also randomize the time between sounds.[14] Nicolas Fournel of Sony Computer Entertainment Europe named the need for sound effects that do not repeat among the problems that procedural audio could solve, in a talk at the Game Developers Conference (GDC) in 2010. He also named the growing amount of game content and the demand for interactive music.[15]

## Use in games

Fournel's session description of 2010 says that the processing power of the new consoles allows real-time synthesis in games, but it also asks whether the industry is ready for it. His talk covered each step of the production cycle, including typical game sound models, the needs of tools and engines, and quality assurance.[15] The GDC session description of Alastair MacGregor's 2014 talk on *Grand Theft Auto V* lists real-time synthesis and digital signal processing among the advances in the game's audio.[16]

Audiokinetic sells SoundSeed Air, a pair of synthesis plug-ins for its Wwise middleware. SoundSeed Wind makes looping outdoor ambiences such as wind and aircraft engines, and SoundSeed Woosh makes motion sounds such as melee swipes and bullets that fly past. Game variables such as speed and distance can drive the plug-in parameters, and the sounds can be layered over recordings. Audiokinetic says that the plug-ins use very little CPU time and memory.[17]

In *No Man's Sky* (2016), Weir says, only the creature voices and the background sounds of fauna were procedural. Their synthesizer, VocAlien, was first built as a prototype in the Flowstone environment and then rewritten in C++ for the PlayStation 4 and Windows. Its average CPU use was low, but planets with large and unpredictable numbers of creatures caused peaks in voice allocation, so the team limited [[voices|Background/Voice budget]] by distance. Weather and nature sounds, including the variations of rain, were recordings.[3]

## Limits

Menexopoulos, Pestana and Reiss wrote in 2023 that procedural audio is not widely adopted, because few people know the range of sounds that it can make, how well its models can be controlled, or how good they sound. Their review tries to sort the sounds that procedural methods can make into categories, and it also covers neural audio synthesis.[1] The authors of FoleyAutomatic judged their results only by ear against real recordings and named the lack of a perceptual measure as a weakness of their work.[7]

Weir is more doubtful about realistic effects. He calls wide use of procedural audio too expensive and risky for the time being, says it makes sense only where it solves a problem that is otherwise hard to solve, and considers it a poor way to make realistic sounds such as wind or rain.[3]

## See also

- [[Plush squish and secondary motion|Background/Plush squish and secondary motion]]
- [[Plucked strings|Background/Plucked strings]]
- [[FM synthesis|Background/FM synthesis]]
- [[Web Audio API|Background/Web Audio API]]

## References

1. Menexopoulos, Dimitris; Pestana, Pedro; Reiss, Joshua (December 6, 2023). ["The State of the Art in Procedural Audio"](https://aes2.org/publications/elibrary-page/?id=22346). *AES E-Library*. Audio Engineering Society. Retrieved December 13, 2026.
2. Farnell, Andy (2010). [*Designing Sound*](https://www.penguinrandomhouse.com/books/655213/designing-sound-by-andy-farnell/). The MIT Press. ISBN 9780262014410.
3. Mongeau, Anne-Sophie. ["Behind the Sound of 'No Man's Sky': A Q&A with Paul Weir on Procedural Audio"](https://www.audiokinetic.com/en/blog/behind-the-sound-of-no-mans-sky-a-qa-with-paul-weir-on-procedural-audio). *Audiokinetic Blog*. Retrieved December 13, 2026.
4. Cook, Perry R. (2014). ["Computing Sound: Physics-Based Parametric Sound Synthesis"](https://www.cs.princeton.edu/~prc/ChucKU/PerryCookPhysicalModelingGameSoundCon2014.pdf). *GameSoundCon 2014*. Princeton University. Retrieved December 13, 2026.
5. Cook, Perry R. (2002). [*Real Sound Synthesis for Interactive Applications*](https://www.routledge.com/Real-Sound-Synthesis-for-Interactive-Applications/Cook/p/book/9781568811680). A K Peters/CRC Press. ISBN 9781568811680.
6. O'Brien, James F.; Cook, Perry R.; Essl, Georg (2001). ["Synthesizing Sounds From Physically Based Motion"](https://gfx.cs.princeton.edu/pubs/OBrien_2001_SSF/index.php). *Proceedings of ACM SIGGRAPH 2001*: 529-536.
7. van den Doel, Kees; Kry, Paul G.; Pai, Dinesh K. (2001). ["FoleyAutomatic: Physically-based Sound Effects for Interactive Simulation and Animation"](https://www.cs.mcgill.ca/~kry/pubs/foleyautomatic/foleyautomatic.pdf). *Proceedings of SIGGRAPH 2001*: 537-544. doi:10.1145/383259.383322.
8. Farnell, Andy. ["Designing Sound: Practical 15: Rain"](https://mitp-content-server.mit.edu/books/content/sectbyfn/books_pres_0/8375/designing_sound.zip/practical15.html), ["Practical 18: Wind"](https://mitp-content-server.mit.edu/books/content/sectbyfn/books_pres_0/8375/designing_sound.zip/practical18.html) and ["Practical 26: Footsteps"](https://mitp-content-server.mit.edu/books/content/sectbyfn/books_pres_0/8375/designing_sound.zip/practical26.html). *Designing Sound companion code*. The MIT Press. Retrieved December 13, 2026.
9. Turchet, Luca (2016). ["Footstep sounds synthesis: Design, implementation, and evaluation of foot-floor interactions, surface materials, shoe types, and walkers' features"](https://vbn.aau.dk/en/publications/footstep-sounds-synthesis-design-implementation-and-evaluation-of). *Applied Acoustics*: 46-68.
10. van den Doel, Kees (2004). ["Physically-based models for liquid sounds"](https://repository.gatech.edu/entities/publication/dcc121b6-5fdb-42db-b758-971522f01c70). *Georgia Tech Repository*. Retrieved December 13, 2026.
11. Selfridge, Rod; Reiss, Joshua; Avital, Eldad; et al. (2016). ["Physically Derived Synthesis Model of an Aeolian Tone"](https://napier-repository.worktribe.com/output/3006170/physically-derived-synthesis-model-of-an-aeolian-tone). *Audio Engineering Society Convention 141*.
12. An, Steven S.; James, Doug L.; Marschner, Steve (2012). ["Motion-driven Concatenative Synthesis of Cloth Sounds"](https://www.cs.cornell.edu/projects/Sound/cloth/). *ACM Transactions on Graphics (SIGGRAPH 2012)*. Retrieved December 13, 2026.
13. Lejemble, Thibault; Fondevilla, Amelie; Durin, Nicolas; et al. (2015). ["Interactive procedural simulation of paper tearing with sound"](https://researchportal.ip-paris.fr/en/publications/interactive-procedural-simulation-of-paper-tearing-with-sound/). *Proceedings of the 8th ACM SIGGRAPH Conference on Motion in Games (MIG 2015)*.
14. ["Audio Random Container reference"](https://docs.unity.com/en-us/engine/6000.3/manual/audio/random-container/ui). *Unity Manual*. Unity Technologies. Retrieved December 13, 2026.
15. Fournel, Nicolas (2010). ["Procedural Audio for Video Games: Are we there yet?"](https://gdcvault.com/play/1012704/Procedural-Audio-for-Video-Games). *GDC Vault*. Game Developers Conference. Retrieved December 13, 2026.
16. MacGregor, Alastair (2014). ["The Sound of Grand Theft Auto V"](https://gdcvault.com/play/1021165/The-Sound-of-Grand-Theft). *GDC Vault*. Game Developers Conference. Retrieved December 13, 2026.
17. ["SoundSeed Air"](https://www.audiokinetic.com/en/wwise/plugins/soundseed-air/). *Audiokinetic*. Retrieved December 13, 2026.
