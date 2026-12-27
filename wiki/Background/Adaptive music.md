# Adaptive music

---

In video game audio, **adaptive music** (also called interactive or dynamic music) is a score that changes while the game runs, so that it follows what the player does and what state the game is in. A fixed piece of music runs in one order from start to end, but a game cannot know when a fight will begin or end. Adaptive scores solve this by storing music as short pieces and parts, with rules that decide which ones sound and when. The two main methods are horizontal re-sequencing, which chooses which section plays next, and vertical layering, which turns the parts of one piece up or down. Short phrases called stingers mark single events on top of the music.

Simple forms appeared in arcade games of the late 1970s. In 1991 the LucasArts composers Michael Land and Peter McConnell filed a patent for iMUSE, a system built on MIDI in which the composer marks the places where a change may happen and the game asks for changes that the music carries out at those places. Later games moved from MIDI to recorded audio, and the work passed to stems, loops and audio middleware. Many systems hold a change until the next beat or bar, and many bridge two pieces with a fade or a short transition phrase. The Godot engine has had resources for interactive music since version 4.3 in 2024.

| **Adaptive music** | |
|---|---|
| Field | Video game music |
| Other names | Interactive music; dynamic music |
| Main methods | Horizontal re-sequencing; vertical layering; stingers |
| Early system | iMUSE, by Michael Land and Peter McConnell of LucasArts |
| iMUSE patent | US 5,315,057, filed November 25, 1991, granted May 24, 1994 |
| Usual change points | Next beat; next bar; end of a clip |
| Engine support | Wwise; Unreal Engine Quartz; Godot 4.3 interactive music resources |

**Contents**

- 1 Definition
- 2 History
  - 2.1 Early dynamic scores
  - 2.2 iMUSE
  - 2.3 Recorded audio and stems
- 3 Methods
  - 3.1 Horizontal re-sequencing
  - 3.2 Vertical layering
  - 3.3 Stingers
  - 3.4 Combined methods
- 4 Transitions
  - 4.1 Timing to the beat and bar
  - 4.2 Bridges and fades
  - 4.3 Smoothness
- 5 Engine support
- 6 See also
- 7 References

## Definition

EGM calls such scores dynamic music,[1] and Audiokinetic calls them interactive music.[2] Most music is written to be heard in one fixed order, while play in a game has no fixed order or length. Austin Wintory, the composer of Journey, told EGM that music is by its nature a linear art, and he described his task as a balance between the player's freedom and a good musical result.[1] The iMUSE patent of 1994 describes the method that came before. Game music then played straight through, and when the scene changed, for example at the end of a fight, the game stopped one track and started another, so the change was sudden and choppy.[3]

The music theorist Elizabeth Medina-Gray describes game music as a set of separate modules, together with rules for when each module starts and how it changes. The game assembles the modules in real time, placing some on top of others and joining others end to end, so that the music fits the play of each person.[4] She calls these two ways of combining modules vertical, or layered, structure and horizontal, or switching, structure.[4]

## History

### Early dynamic scores

Music that reacts to play is older than any dedicated system. Jack Yarwood of EGM points to Space Invaders of 1978, whose music gets faster as the enemies come lower, and to Frogger of 1981, which plays a short tune of celebration when the player gets across the road. Wing Commander, from 1990, moved through different sections of its tracks so that the music repeated less.[1]

### iMUSE

Land and McConnell were given the job of writing new sound drivers at LucasArts, but they chose to experiment with an interactive music system instead.[1] McConnell told Retro Gamer that the idea of live, flexible playback of music inside a simulation was Land's, and that the two of them worked together to make it real. Their model was the pit orchestra of a stage musical, whose conductor watches the action closely and can take the players smoothly to any point in the score. McConnell recalls that the first version took about nine months. At the time, the drivers and their MIDI files filled a whole floppy disk of a game that came on five disks, so he suggested presenting the work as a system with its own name, and the two chose the name over dinner.[5]

EGM describes its use in Monkey Island 2: LeChuck's Revenge. In the town of Woodtick the music changes without a break as the hero, Guybrush, walks from screen to screen and uses objects. The system could add and remove instruments, knew which measure and beat the music had reached, and could choose a short musical fill to bridge two pieces, so that separate pieces joined into one long performance.[1] McConnell says that the system was hard to use at first and that it took about five years of revisions before it was less of a burden for audio programmers. It could either lead the game, with the music cueing voices and animation, or follow it. In his view it did its work so smoothly that many players never noticed it.[5]

Land and McConnell filed their patent on November 25, 1991, and it was granted on May 24, 1994, as US 5,315,057, with LucasArts as assignee. The system uses [[MIDI|Background/MIDI]] files, which hold the notes of a performance, and adds its own system-exclusive messages for control.[3] The composer places decision points at moments where the music is likely to change, and there the sound driver tests conditions and answers the requests of the game. A hook message carries an identifier, and when the game has set a matching value, the hook carries out an action that the composer chose: a jump to another place in the sequence, a transposition, a change of volume or instrument, or turning one instrument part on or off. A marker message works with a queue of commands, which the game fills and which run only when the music reaches the matching marker.[3]

The patent explains the method with a fight. The composer writes short transition phrases that lead from the fight music into victory music or into defeat music. Jump hooks at several points in the fight music send playback into the right phrase, and a marker at the end of that phrase starts the next piece. The game can also ask the sound driver about its current state and change its own behavior to match.[3]

### Recorded audio and stems

MIDI let a program rearrange a score note by note. Create Digital Music wrote in 2010 that newer consoles had moved game music from flexible MIDI to recorded audio, which sounds better but is harder to change, and that game scoring now needed methods close to electronic music and DJ work, built on stems, the separately recorded parts of a track, and on loops.[6] Some scores of the late 1990s still used MIDI. For Banjo-Kazooie in 1998, the composer Grant Kirkhope assigned MIDI tracks to areas of a level, and the team drew invisible circles in the level that worked as triggers. When the player crossed one, the music changed to another version of the same theme, for example one for underwater areas.[1]

## Methods

### Horizontal re-sequencing

In horizontal re-sequencing, the music is cut into sections that can loop, and the game decides which section plays next. Joe Thwaites, a principal composer at Sony Interactive Entertainment, spoke about Sackboy: A Big Adventure at the Interactive Music Symposium, in a talk that Audiokinetic summarized. Depending on what the player did, a track either moved on to a new section or repeated an earlier one. His team used this to build momentum, to change the mood, to add a cadence at the end of a phrase and to switch to a different piece without a break.[2] Jay Waters, the audio director of the developer Sumo Digital, wrote on the PlayStation Blog that every track in the game was cut into its sections as well as split into layers of instruments, so that the team could rearrange the music in real time to follow where the player went and what the player did.[7] Audiokinetic's Wwise Help calls this a horizontal structure, in which a score changes by choosing which short, separate segments play at a given time. It recommends this structure for a score of many short and fairly simple pieces, and in particular for a game whose states change often.[8]

### Vertical layering

In vertical layering, the parts of one piece play together in time, and the game adds or removes layers to change the mood or the intensity of the piece.[1] Thwaites's team split each track in its own way, most often into drums, bass, lead, accompaniment and vocals. Layers came in or went out on events in the game, to give variety, to change the mood, to build or release tension and to support the story.[2] The Wwise Help calls this a vertical structure, which varies the tracks inside a segment, and gives an example of four tracks. While the game is in a quiet exploration state, no drums sound and a piano part plays. When the state changes to a fight, the piano fades until it cannot be heard, and the drums and the guitar grow louder. Audiokinetic suggests this structure for a score of a few complex pieces whose state changes seldom.[8]

Layers must fit together in any combination. The score of the first Red Dead Redemption was written by Bill Elm and Woody Jackson,[6] and most of it consists of stems recorded at 130 beats per minute in A minor, so that they can be combined freely for a gunfight or a quiet ride. Petri Alanko, who scored Quantum Break and Control, follows a similar plan with less strict rules for tempo and key, and aims for material that can be exchanged with other stems in the same level or project.[1]

### Stingers

A stinger is a short musical phrase that plays over the music that is already sounding. In the [[audio middleware|Background/Audio middleware concepts]] Wwise, the game calls a trigger that is linked to a stinger segment, and the stinger is mixed on top of the current music, which goes on playing after the stinger ends. The designer chooses when the stinger may begin, for example at once, on the next beat or bar, or at a cue in the music, and can set a number of seconds before the same stinger is allowed to play again, so that it keeps its effect.[9] Michel Henein's review of Wwise 2007.1 in Mix describes stingers as a way to add interactivity at key moments of the action.[10] Thwaites says that stingers reward the player, support the game mechanics and help to smooth transitions, and that they draw attention to a moment of play at once.[2] Michael Sweet's book Writing Interactive Music for Video Games, from 2014, covers stingers that play over the current music and stingers that bring a piece to an end, and it separates them, as it does transitions, into synchronized and nonsynchronized kinds.[11] In No Man's Sky, most of the music for exploration is [[generative|Background/History of generative music]], but events such as a first flight into space or certain discoveries set off stingers.[1]

### Combined methods

Many scores use more than one method. Journey has one long theme in which instruments such as the flute and the harp stand for the player and the world. In the piece "Apotheosis", sections loop until the player reaches a waterfall, and the first violin comes back after that point. Untitled Goose Game uses stems made from six of Debussy's Preludes, cut into sections that the game combines according to the state of the player.[1] Thwaites's team also changed the music while it played, with filters and effects that reacted to the state of play.[2] Audiokinetic writes that most projects made with Wwise mix the horizontal and the vertical structures, for example with a separate segment for each state and tracks inside each segment that vary at random.[8]

## Transitions

### Timing to the beat and bar

A change that starts at an arbitrary moment can fall between [[beats and bars|Background/Meter, swing and groove]] and break the meter. Wilbert Roget, who arranged the music of the special edition of Monkey Island 2, told EGM that a transition can wait for the next bar, or for the next pair of bars, so that it keeps time with the music.[1] Medina-Gray gives an example from The Legend of Zelda: The Wind Waker. During a fight at sea, the music moves from its "Early Combat" module to "Late Combat" only at the end of the second or the fourth measure. With so few possible points of change, the join is smooth in every respect.[4]

Exact timing is hard to get from game code. Epic Games explains that the audio engine of Unreal Engine renders sound in buffers of hundreds or thousands of samples and reads new commands only at the start of a buffer, so a buffer of 2,048 samples at 48 kHz can add about 43 milliseconds of delay. The game thread is also uneven, and it can stall during garbage collection or when assets load. Its Quartz system runs a clock on the audio render thread, with a metronome that knows the tempo and the time signature, and it can hold a sound until a chosen bar or beat, even in the middle of a buffer. Epic says that Quartz gives [[sample-accurate|Background/Sample-accurate scheduling]] playback and that it can drive dynamic music systems.[12]

### Bridges and fades

A transition can also add music of its own. The Wwise Help describes a transition as a bridge from a source, the music object that stops, to a destination, the object that starts. A transition can be set up between single segments or between the containers that hold them, and it sets when the change happens and whether fades go with it. It can also play a short passage called a transition segment between the two. Audiokinetic warns that badly joined segments sound jarring to the listener.[13] Each music switch or playlist container keeps the rules for these changes in a table called the transition matrix. When a change is due, Wwise searches the matrix from the bottom up and stops at the first rule that fits, and when no rule fits, it uses a default rule from any object to any object. For this reason Audiokinetic advises putting general rules near the top of the matrix and specific rules below them.[14] In his review of the 2007.1 version, Henein ordered his own rules in the same way.[10] Sweet treats transitions that join two pieces at scene changes, on loading screens and in horizontal re-sequencing, and his chapter on them has a section on transition matrices.[11] In a crossfade, one piece fades out while the next fades in, so that the two overlap for a moment.[4] The phrases in the iMUSE fight example are bridges of the composed kind.[3]

### Smoothness

Medina-Gray uses the term smoothness for the quality of two modules that fit well together, and disjunction for the opposite, when they clash and stay apart in the ear. The place where two modules meet is a seam. At a sequential seam one module stops before the next begins, and at a simultaneous seam the two overlap; layering always gives simultaneous seams, and a crossfade is one too.[4] She judges each seam in five respects: meter, pitch, timbre, volume and abruptness, where a fade or a natural decay counts as smooth and a hard cut as disjunct.[4]

A seam can be smooth in some respects and not in others, and a clash can carry meaning. In The Wind Waker, the move from the sea music to the music of Outset Island fades out, leaves about 0.4 seconds of silence and fades in. The gradual fades make the seam smooth in abruptness, but it is disjunct in meter, since the tempo goes from 140 to 119 beats per minute, and also in volume and timbre, while its pitch is mildly smooth. When a fight at sea begins, the crossfade into "Early Combat" is disjunct in meter, pitch and volume, and Medina-Gray reads that break as a signal of danger.[4]

## Engine support

In Wwise, a score is built in the Interactive Music Hierarchy. A music segment holds one or more music tracks, and the tracks hold clips of music that can be lined up and arranged inside the segment. Music containers group segments and other containers. A music playlist container plays its contents in sequence or in random order, and a music switch container plays the object that matches the switch or state that the game calls.[15] Henein's review of the 2007.1 version gives fight scenes, tense moments and a stealth mode as examples of such states.[10] Game engines have added similar tools. Godot's [[sound system|Background/Godot audio]] gained three resources in version 4.3, released on August 15, 2024, for layered music and transitions: AudioStreamInteractive, AudioStreamPlaylist and AudioStreamSynchronized.[16]

AudioStreamInteractive holds a list of clips and a transition table. Each transition, from one clip or from any clip to another, sets when it begins: at once, on the next beat, on the next bar, or when the current clip ends. It also sets where the new clip starts: at its beginning, at the same position as the old clip, which suits clips of equal length, or at the point where it last stopped. The fade can be off, a fade-in, a fade-out, a crossfade or an automatic choice, and its length is given in beats. A transition can play a filler clip between the two clips, and it can remember the clip that it left, so that playback returns there after another clip ends.[17] AudioStreamSynchronized starts up to 32 streams at exactly the same moment and gives each its own volume.[18]

## See also

- [[Algorithmic composition|Background/Algorithmic composition]]
- [[Real-time audio programming|Background/Real-time audio programming]]
- [[Procedural sound effects|Background/Procedural sound effects]]
- [[Web Audio API|Background/Web Audio API]]
- [[Silence in game music|Background/Silence in game music]]
- [[Optimal transport between sounds|Background/Optimal transport between sounds]]

## References

1. Yarwood, Jack. ["Playing Your Song: The Evolution of Dynamic Music in Games"](https://egmnow.com/playing-your-song-the-evolution-of-dynamic-music-in-games/). *EGM*. Retrieved December 19, 2026.
2. ["How to Use Interactive Music to Score Gameplay"](https://www.audiokinetic.com/en/blog/how-to-use-interactive-music-to-score-gameplay/). *Audiokinetic Blog*. Retrieved December 19, 2026.
3. Land, Michael Z.; McConnell, Peter N. (May 24, 1994). ["Method and apparatus for dynamically composing music and sound effects using a computer entertainment system"](https://patents.google.com/patent/US5315057). *US Patent 5,315,057*. Google Patents. Retrieved December 19, 2026.
4. Medina-Gray, Elizabeth (2019). ["Analyzing Modular Smoothness in Video Game Music"](https://www.mtosmt.org/issues/mto.19.25.3/mto.19.25.3.medina.gray.pdf). *Music Theory Online*. 25 (3).
5. Al Bustani, Hareth (2018). ["In The Chair: Peter McConnell"](https://www.pressreader.com/uk/retro-gamer/20181228/281698320841260). *Retro Gamer*. Retrieved December 19, 2026.
6. ["Making of Red Dead Redemption: Game Music Score as Interactive Collage"](https://cdm.link/2010/07/making-of-red-dead-redemption-game-music-score-as-interactive-collage/). *CDM Create Digital Music*. July 30, 2010. Retrieved December 19, 2026.
7. Waters, Jay (December 14, 2020). ["Craftworld's highest score — The music of Sackboy: A Big Adventure"](https://blog.playstation.com/2020/12/14/craftworlds-highest-score-the-music-of-sackboy-a-big-adventure/). *PlayStation Blog*. Retrieved December 19, 2026.
8. ["Interactive music project structure"](https://www.audiokinetic.com/en/public-library/2024.1.19_9223/?source=Help&id=interactive_music_project_structure). *Wwise Help 2024.1.19*. Audiokinetic. Retrieved December 20, 2026.
9. ["Using Stingers"](https://www.audiokinetic.com/en/public-library/2024.1.19_9223/?source=Help&id=using_stingers). *Wwise Help 2024.1.19*. Audiokinetic. Retrieved December 20, 2026.
10. Henein, Michel (September 1, 2007). ["Field Test: Audiokinetic Wwise 2007.1 Videogame Software"](https://www.mixonline.com/technology/field-test-audiokinetic-wwise-20071-videogame-software-370316). *Mix*. Retrieved December 19, 2026.
11. Sweet, Michael (2014). [*Writing Interactive Music for Video Games: A Composer's Guide*](https://www.oreilly.com/library/view/writing-interactive-music/9780133563528/ch10.html). Addison-Wesley Professional. ISBN 9780133563528.
12. ["Overview of Quartz in Unreal Engine"](https://dev.epicgames.com/documentation/unreal-engine/overview-of-quartz-in-unreal-engine). *Epic Developer Community*. Epic Games. Retrieved December 19, 2026.
13. ["Working with transitions"](https://www.audiokinetic.com/en/public-library/2024.1.19_9223/?source=Help&id=working_with_transitions). *Wwise Help 2024.1.19*. Audiokinetic. Retrieved December 20, 2026.
14. ["Understanding the transition matrix"](https://www.audiokinetic.com/en/public-library/2024.1.19_9223/?source=Help&id=understanding_transition_matrix). *Wwise Help 2024.1.19*. Audiokinetic. Retrieved December 20, 2026.
15. ["Building the Interactive Music Hierarchy"](https://www.audiokinetic.com/en/public-library/2024.1.19_9223/?source=Help&id=building_interactive_music_hierarchy). *Wwise Help 2024.1.19*. Audiokinetic. Retrieved December 20, 2026.
16. ["Godot 4.3, a shared effort"](https://godotengine.org/releases/4.3/). *Godot Engine*. August 15, 2024. Retrieved December 19, 2026.
17. ["AudioStreamInteractive"](https://docs.godotengine.org/en/stable/classes/class_audiostreaminteractive.html). *Godot Engine documentation*. Retrieved December 19, 2026.
18. ["AudioStreamSynchronized"](https://docs.godotengine.org/en/stable/classes/class_audiostreamsynchronized.html). *Godot Engine documentation*. Retrieved December 19, 2026.
