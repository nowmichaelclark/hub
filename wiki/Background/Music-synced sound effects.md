# Music-synced sound effects

---

In video game audio, **music-synced sound effects** are sounds caused by the player, such as shots, hits and moves, that the game plays in time with the music and fits to its key and style, so that the player's actions become part of the song. The main tool is quantization, the musical idea of moving an event onto the nearest point of a rhythmic grid. A game can quantize the sound alone, so that the player may act at any moment and the game delays the sound to the next beat, or it can quantize or judge the action itself, so that moves count only on the beat.

Rez, made by Tetsuya Mizuguchi's team at Sega and released in 2001, centered its design on shots whose sounds are quantized to the music, and Tetris Effect, a later game from Mizuguchi, gives the placement and rotation of pieces sounds that suit the current stage. Crypt of the NecroDancer by Ryan Clark makes every move a step on the beat, with a wide and self-correcting timing window. Later action games such as BPM: Bullets Per Minute and Hi-Fi Rush combine both approaches. Developers and researchers say that quantization lets any player stay in time, so that play sounds good and feels musical. To build such systems, game engines and audio middleware give beat and bar notifications and clocks that run on the audio thread, because the timing of the ordinary game loop is too coarse for music.

| **Music-synced sound effects** | |
|---|---|
| Field | Game audio; interactive music |
| Core technique | Quantization to a beat grid |
| Early example | Rez (2001) |
| Other examples | Tetris Effect; Crypt of the NecroDancer; BPM: Bullets Per Minute (2020); Hi-Fi Rush |
| Engine support | Wwise beat callbacks; Unreal Engine Quartz clocks |
| Main difficulty | Latency between input, game logic and audio output |

**Contents**

- 1 Definition
- 2 History
  - 2.1 Rez
  - 2.2 Tetris Effect
  - 2.3 Crypt of the NecroDancer
  - 2.4 Rhythm action games
- 3 Principles
  - 3.1 Quantizing the sound or the action
  - 3.2 Timing windows and forgiveness
  - 3.3 Fitting the key and style
  - 3.4 Why play feels musical
- 4 Implementation
  - 4.1 Clocks and latency
  - 4.2 Beat callbacks and quantized triggers
  - 4.3 Music that the player chooses
- 5 See also
- 6 References

## Definition

In music production, quantization in its general sense means forcing a continuous value onto a set of fixed steps. In a sequencer, it moves the start of each recorded note to the nearest point of a grid, so that the notes sit exactly on the rhythm. A swing setting shifts the grid to give a [[swung|Background/Meter, swing and groove]] feel. Mark Wherry, writing in Sound On Sound, advises setting the grid to the shortest note value in the part, such as a sixteenth note, because a coarser grid would destroy the rhythm. The Cubase sequencer also offers a random mode, which keeps a part in time without making it fully mechanical, and an iterative mode, which moves notes only part of the way to the grid.[1]

Martin Pichlmair and Fares Kayali, in a 2007 paper on music video games, call quantization the basis of most rhythms. They note that it limits what a musician can express but makes it easier to produce music that is pleasant to hear.[2] They separate rhythm games, in which success means that the player's input was close to a rhythm set by the game, from instrument games, which are built on quantization. In Rez the player can shoot at any moment, and the game moves the resulting sound onto the beat.[2] The paper also describes the technique called mickey mousing, in which sound mimics or exaggerates on-screen movement, and says that in games it gives the player reliable feedback.[2]

## History

### Rez

Mizuguchi pitched games of interactive music to Sega's president in 1998. The project that became Rez took shape at United Game Artists (UGA), a Sega studio in Shibuya, Tokyo, whose first game, Space Channel 5, was already in production. Its working title was K-Projekt, named after the painter Wassily Kandinsky, who explored links between music, color and art. Rez was released in Japan on November 22, 2001, for the PlayStation 2 and the Dreamcast.[3] Its idea was that shooting would make sounds that fit the music. Quantization kept those sounds in step with the track, so that any player could play in time. Mizuguchi told Time Extension that the design came together once shooting objects also changed the backing track, and that it then felt like magic.[4]

Video Games Chronicle describes the lock-on as a call and response: a short gap separates each shot from its explosion, and the music answers each enemy that the player dispatches with a hi-hat or a synthesizer note.[3] The PlayStation Blog says that Rez quantized every sound effect, from shots to explosions, to the beat and key of the music. The DJ Adam Freeland, who wrote the track for Area 5, had to build it so that the developers could split it into parts and loop and layer each one. Freeland also made sound effects for explosions and other events.[5] Pichlmair and Kayali write that the challenge of Rez is not to hit the beat but to keep up a steady flow of sound, and that the controller vibrates on every beat.[2]

### Tetris Effect

Mizuguchi's Tetris Effect applies the same idea to a puzzle game. Mizuguchi told Wccftech that the team writes the music first, then cuts sounds from it and ties each one to a player action. The team adjusted each idea by asking whether it felt fun, and mostly wanted to build the music from the game's own sound effects.[6] In Game Informer's review, Jeff Cork gave the example of a winter theme, in which placing blocks might bring the sound of crunching snow and rotating them the sound of jingling bells. In a space stage, fragments of radio messages play in time with the soundtrack and with the moves of the blocks.[7]

The game does not require players to act on the beat. Cork reported rotating blocks in time with the music without meaning to, although this gave no benefit to the score.[7] Devin Raposo, writing for Splice, makes the same point: placing pieces on the beat is not required but is often hard to resist. Within a stage, the music changes tempo at points set by the number of lines cleared, with exciting parts at about 135 beats per minute and calmer parts at about 100 to 120.[8]

### Crypt of the NecroDancer

Crypt of the NecroDancer, by Ryan Clark of Brace Yourself Games, is a roguelike in which the player and the enemies move at fixed intervals. Clark told Game Developer in January 2014 that the idea came from testing such a prototype, in which moving at a fixed interval felt like moving to a beat. Playing it to "Thriller" felt so good that the pun of the title followed.[9] Movement is the core action. Moving into an enemy attacks it, and an enemy that moves into the player's square attacks the player.[10]

In Clark's design, tempo sets difficulty, because a faster song leaves less time to think before the next move. Clark also described ways to vary a pattern, such as dropping a beat or switching to double time.[9] A beat indicator runs along the bottom of the screen. Clark told Wireframe that tying the rules to the music is restrictive. If a boss had a slower song, according to Clark, the game would have to make up for it with more enemy health, speed, pattern complexity or numbers.[11]

### Rhythm action games

BPM: Bullets Per Minute, a first-person shooter released in 2020 by Awe Interactive, runs its gameplay as a step sequencer in 4/4 time at 88 beats per minute. Player actions land on half-beats, and each half-beat allows one action, such as firing, reloading, dodging or casting a spell, while jumping is free at any time.[12] Enemies also ask for a beat a few beats ahead, and the sequencer refuses if too many attacks would fall on that beat or if another enemy holds it. Their grunts and growls are locked to the beat too.[12]

In Hi-Fi Rush, by Tango Gameworks, the developers made attacks execute on the beat whatever the timing of the button press. They tested delays of an eighth note or a quarter note between press and action, and they left jumps, dashes, parries and ordinary movement free, because locking them felt too restrictive.[13] Animations with a lead-in change their timing so that their finishing point lands on the beat. Props and level features move to the music as well, and cutscenes start on the first beat of a bar.[13]

## Principles

### Quantizing the sound or the action

Two designs are common. In the first, the input is free and only its sound waits for the grid, as in Rez.[2] In the second, the game judges the input against the beat, as in Crypt of the NecroDancer, where a move made too far from the beat fails.[10] Hybrids sit between the two. In BPM, for players with low enough latency, a shot pressed early is held until the next beat, while one pressed late fires at once.[12] Hi-Fi Rush delays the action itself until the next beat instead of rejecting it.[13]

The delay that quantization adds depends on the grid. The length of one beat in milliseconds is `60000 / T`, where `T` is the tempo in beats per minute. At 120 beats per minute a beat lasts 500 milliseconds, so a sound held for the next beat can wait up to that long.[10]

### Timing windows and forgiveness

Clark first gave players about 20 percent leeway around each beat. At 120 beats per minute that meant a move had to come within 100 milliseconds of the beat. Players under stress moved less accurately, missed moves and grew frustrated, and after widening the window Clark found that it felt best at 100 percent. In early prototypes the enemies moved halfway between beats, but Clark changed this so that player and enemies both move on the beat, with the player's move resolved first.[10] Logs showed that stressed players drift away from the beat and then recover. Clark added a leaky integrator, a running average that slowly forgets old values, to move the game's idea of the beat toward the player's own timing, by at most half a beat.[10]

The Hi-Fi Rush team designed the rhythm to reward the player rather than to punish mistakes, and avoided a fail state for a badly timed press.[13] The BPM team called the timing of player input a "cursed problem". Their calibration keeps the game's clock within about 10 milliseconds of the music, but frame time, the renderer, the controller, the console and the television all add delay that cannot be measured. They assumed a total of under 80 milliseconds. A calibration at startup finds players whose delay is greater and switches them to an automatic rhythm mode.[12]

### Fitting the key and style

Timing is only one half of the effect. A shot in Rez lands on the beat and also matches the key of the song.[5] Mizuguchi says that the Tetris Effect team cuts its sounds out of music that it has already written, and then ties them to actions.[6] Cork's review gives the snow and bells of a winter theme as examples of sounds that suit their stage.[7] Freeland had to write the Rez track in separable parts so that the game could loop and layer them.[5]

### Why play feels musical

Mizuguchi's early idea, as Time Extension reports it, was a game in which the player creates music while shooting down enemies.[4] Pichlmair and Kayali point out that Rez gives the player a feeling of control while the game decides most of the musical outcome. In their words the player enjoys "the illusion of control". They add that in quantized instrument games such as Sim Tunes and Electroplankton it is much harder to make an arrangement that sounds bad than one that sounds good. They also quote Henry Jenkins's view that music games build on the excess kinetic energy that has always surrounded play.[2]

Clark describes a similar state for a judged rhythm: on fast songs, players who have learned the enemies' patterns react without conscious thought.[9] Writers on Tetris Effect report the same pull toward the beat, even though the game does not require it.[7][8]

## Implementation

### Clocks and latency

The ordinary game loop is a poor clock for music. Epic Games' documentation for Quartz, an Unreal Engine system for [[sample-accurate scheduling|Background/Sample-accurate scheduling]], explains that the audio engine renders sound in blocks, or buffers, and reads new commands only at the start of each block. A block of 2,048 samples at 48 kHz holds about 43 milliseconds of sound, so a command can wait almost that long before it starts. The game thread adds its own delay and jitter, because its ticks are timed for gameplay and graphics, not for audio. A command that just misses a block waits nearly a whole extra block, and the documentation's worst case reaches 56 milliseconds.[14]

Quartz therefore keeps its clocks on the audio render thread. Each clock has a metronome that counts time from a tempo and a time signature and decides when queued commands run, so a sound can start at an exact sample.[14] The documentation names interactive music, rhythmic effects and precisely timed repeating weapon fire, such as a submachine gun, as typical uses.[14]

### Beat callbacks and quantized triggers

[[Audio middleware|Background/Audio middleware concepts]] can report musical time to the game. In BPM, the programmer David Jones registered a callback on the music event in Wwise and listened for its beat notifications. On each beat the game compares its own clock with the position of the track, and if the gap is over 10 milliseconds it recalibrates and tells the actors that depend on it. Music transitions use Wwise's switch and playlist containers, whose timing settings keep each change on the beat.[12] The minigun fires on every quarter note, so the team limited it to one voice at a time to keep the mix clear.[12]

Quartz offers the same musical units directly. A command can be quantized to the next bar, which the time signature sets, to the next beat, or to note values from a thirty-second note to a whole note, and a multiplier sets how many units to wait. Counting can start from the bar, from the start of the clock or from the present moment.[14] In the documentation's drum-machine example, a command fires on the next second beat of a bar. Counting from the present moment suits musical stingers, short phrases played over the music. Gameplay code can also subscribe to the metronome, for instance to play a sound at the start of every bar.[14]

### Music that the player chooses

Crypt of the NecroDancer also lets players use their own songs. Clark said that a beat detection algorithm would do its best to find the beats, and that players could pick fast genres such as death metal to make the game harder or slow ones to make it easier. Clark added that tracks with no clear beat, such as spoken word, would be hard to play to.[9]

## See also

- [[Game feel and juice|Background/Game feel and juice]]
- [[Polyrhythm and phase music|Background/Polyrhythm and phase music]]
- [[Procedural sound effects|Background/Procedural sound effects]]
- [[Adaptive music|Background/Adaptive music]]
- [[Real-time audio programming|Background/Real-time audio programming]]
- [[Timing of natural movement|Background/Timing of natural movement]]

## References

1. Wherry, Mark (August 2006). ["All About Quantise"](https://www.soundonsound.com/techniques/all-about-quantise). *Sound On Sound*. Retrieved December 19, 2026.
2. Pichlmair, Martin; Kayali, Fares (2007). ["Levels of Sound: On the Principles of Interactivity in Music Video Games"](https://dl.digra.org/index.php/dl/article/view/326). *Proceedings of DiGRA 2007 Conference: Situated Play*. Digital Games Research Association.
3. Robinson, Andy (November 23, 2026). ["'It was the coolest thing I'd ever seen': The story of Rez, 25 years on"](https://www.videogameschronicle.com/features/the-story-of-rez-25-years-on/). *Video Games Chronicle*. Retrieved December 19, 2026.
4. McFerran, Damien (May 12, 2023). ["The Making Of Rez - 'We Had a Long Leash and Big Dreams'"](https://timeextension.com/features/the-making-of-rez-tetsuya-mizuguchis-timeless-masterpiece). *Time Extension*. Retrieved December 19, 2026.
5. ["Classic Levels Deconstructed: Tetsuya Mizuguchi & musician Adam Freeland dissect Rez Infinite's Area 5"](https://blog.eu.playstation.com/2017/10/20/classic-levels-deconstructed-tetsuya-mizuguchi-musician-adam-freeland-dissect-rez-infinites-area-5). *PlayStation Blog*. Retrieved December 19, 2026.
6. Aubrey, Dave (May 13, 2019). ["Interview with Tetsuya Mizuguchi on Synesthesia, Tetris Effect, Rez, Lumines and more"](https://wccftech.com/interview-tetsuya-mizuguchi-synesthesia-tetris-effect-rez-lumines/). *Wccftech*. Retrieved December 19, 2026.
7. Cork, Jeff (November 9, 2018). ["Tetris Effect Review: A Dazzling Reimagining"](https://www.gameinformer.com/review/tetris-effect/a-dazzling-reimagining). *Game Informer*. Retrieved December 19, 2026.
8. Raposo, Devin (February 1, 2019). ["Hydelic on creating music for Tetris Effect, their creative process, and more"](https://splice.com/blog/hydelic-q-and-a/). *Splice*. Retrieved December 19, 2026.
9. Wawro, Alex (January 27, 2014). ["Road to the IGF: Brace Yourself Games' Crypt of the NecroDancer"](https://www.gamedeveloper.com/business/road-to-the-igf-brace-yourself-games-i-crypt-of-the-necrodancer-i-). *Game Developer*. Retrieved December 19, 2026.
10. Clark, Ryan (September 17, 2014). ["Game Design Deep Dive: Finding the beat in Crypt of the NecroDancer"](https://www.gamedeveloper.com/audio/game-design-deep-dive-finding-the-beat-in-i-crypt-of-the-necrodancer-i-). *Game Developer*. Retrieved December 19, 2026.
11. Nightingale, Ed. ["Beyond rhythm: the new face of musical action games"](https://wireframe.raspberrypi.com/articles/beyond-rhythm-the-new-face-of-musical-action-games). *Wireframe*. Retrieved December 19, 2026.
12. Sullivan, Josh; Houghton, Sam; Jones, David. ["Syncing Music and Gameplay in BPM: Bullets Per Minute"](https://audiokinetic.com/en/blog/syncing-music-and-gameplay-in-bpm). *Audiokinetic Blog*. Retrieved December 19, 2026.
13. Crecente, Brian (March 16, 2023). ["Hi-Fi RUSH was inspired by Shaun of the Dead and Futurama"](https://www.unrealengine.com/developer-interviews/hi-fi-rush-was-inspired-by-shaun-of-the-dead-and-futurama). *Unreal Engine*. Retrieved December 19, 2026.
14. ["Quartz Overview"](https://dev.epicgames.com/documentation/en-us/unreal-engine/quartz-overview?application_version=4.27). *Unreal Engine 4.27 Documentation*. Epic Games. Retrieved December 19, 2026.
