# History of generative music

---

In music, **generative music** is music that a set of rules or a system produces each time it plays, so that the composer fixes the process and the materials but not every note in its final order. The idea is much older than computers. In the 18th century, musical dice games let players build minuets and waltzes from bars that a composer had written in advance. A publisher credited one such game to Mozart, although most scholars doubt that he made it. In the 1950s, Lejaren Hiller and Leonard Isaacson at the University of Illinois used a computer to choose notes by rules and chance, and the result was a suite for string quartet.

Brian Eno gave the field its usual name in the mid-1990s. He drew on tape-loop works by Steve Reich and on his own ambient records, and in 1996 he released twelve pieces made with Koan, software from the British company SSEYO that varied the music at every playing. Later he made generative apps with Peter Chilvers. Video games took up the same methods, because a game cannot know in advance what a player will do. The score of Spore built much of its music in real time with Eno's help. Minecraft plays sparse pieces at random moments. No Man's Sky cut new music by 65daysofstatic into fragments that a rule system recombines, and Rain World adds layers of music as danger draws near.

| **History of generative music** | |
|---|---|
| Early form | Musical dice games, 18th century |
| Dice game credited to Mozart | Published in Berlin in 1792 |
| Early computer work | *Illiac Suite*, 1956 to 1957 |
| Term "generative music" | Brian Eno, 1995 |
| Key software | SSEYO Koan; *Generative Music 1* (1996) |
| Game scores | Spore; Minecraft; No Man's Sky (2016); Rain World (2017) |

**Contents**

- 1 Definition
- 2 Dice games
- 3 The first computer scores
- 4 Brian Eno
  - 4.1 Rules and seeds
  - 4.2 Koan and Generative Music 1
  - 4.3 Apps
- 5 Generative music in games
  - 5.1 Spore
  - 5.2 Minecraft
  - 5.3 No Man's Sky
  - 5.4 Rain World
- 6 See also
- 7 References

## Definition

Brian Eno set out the idea in a talk in San Francisco in 1996. He placed classical music at one end of a line, as music that defines a whole work ahead of time and then builds it, so that it is under control and can be predicted and repeated. Generative music sits at the other end: it lays down rules and lets them make the work, so that the result is out of control, cannot be predicted and does not repeat. Eno said that real music can fall anywhere along this line.[1] Brian Heywood, writing in Sound On Sound in the same year, compared the idea with wind chimes. The notes of a chime are fixed, but the wind decides their order, their speed and how loud they are.[2]

## Dice games

Dice games for writing music go back at least to the middle of the 18th century. In 1757 Johann Philipp Kirnberger, who had studied with J. S. Bach, published a method for writing polonaises and minuets by throwing dice. About twenty years later the Austrian composer Maximilian Stadler made his own tables and bars for minuets and trios, and the London publisher Welcker issued a similar "Tabular System" for minuets.[3]

The best-known game appeared in Berlin in 1792, a year after Mozart died, and its publisher named Mozart as its author. Ivars Peterson, writing in Science News, reports that most scholars do not accept that Mozart devised it. The game makes a waltz of 16 bars from a set of 176 numbered bars, laid out in two charts of 11 rows and eight columns. For each bar the player throws two dice, takes one from the total and finds the row in the next column.[3] In principle this allows about 11 to the power of 16 different waltzes, or roughly 46 million billion. Some of the bar choices are identical, so the real number is lower. Two dice do not give each total with equal chance, so the middle row comes up most often.[3]

Yale University's music library notes that scholars have long argued over whether the game is Mozart's.[4] Simon Holland of the Open University, writing in 1996, described the Mozart game as one that builds minuets from dice and from strips of music written in advance, so that sources do not agree on which dance it makes. He treated it as an early case of composition by probability.[5] More than a century after these games, the American composer Henry Gilbert printed the fragments of music on the faces of the dice, so that no table or copying out was needed. His game fixed the fragments for bars 8 and 16 of a piece of 16 bars and let the rest fall in any order, although Yale notes that some orders sounded better than others.[4]

## The first computer scores

The chemist Lejaren Hiller and Leonard Isaacson used the ILLIAC I computer at the University of Illinois to write the *Illiac Suite* for string quartet. Each of its four movements was a separate experiment. The first followed strict rules to make simple tunes that recall Renaissance music. The second moved from random noise toward ordered music in four voices. The third used the chromatic scale and was changed by hand after the program because it was too dissonant. The fourth used probability methods, among them a Markov chain Monte Carlo method. A Markov chain is a process in which the chance of each next choice depends on the choice before it.[6]

The sources date the work in different ways. The university's Distributed Museum says that students played the first three movements in the Illini Union on August 9, 1956, and that the work was finished by the end of that year.[6] Holland dates the suite to 1957 and writes that most people regard it as the first music composed by a computer. He also argues that Koan, the software of the 1990s described below, used probability methods like those of the *Illiac Suite*, and that it added no new principle to computer music. He names dice games such as Mozart's as earlier cases of the same approach.[5]

## Brian Eno

### Rules and seeds

Eno's interest grew out of tape music. In the 1996 talk he described Steve Reich's *It's Gonna Rain*, in which two machines play identical loops of a preacher's voice. The machines drift out of step, so that the voice first sounds like an echo and then like a canon; this process is the subject of [[phase music|Background/Polyrhythm and phase music]].[1] Eno also described Terry Riley's *In C* as a set of short bars in C that each player works through at a chosen speed, which gives complex combinations that no one can predict.[1] In at least one piece on his album *Music for Airports*, sung notes sat on loops of different lengths, such as about 23.5 seconds and about 25.9 seconds. Because the lengths had no common measure, the loops were unlikely ever to line up again in the same way.[1] Holland notes that Eno coined the term "ambient" for works such as this album, and he describes [[ambient music|Background/Ambient music and kankyo ongaku]] as set materials joined in ways that no one foresaw.[5]

In the same talk Eno said that computers are a means to grow small seeds, and that he wanted to use a disc to plant such seeds in a listener's computer and let the machine grow them.[1] The A.V. Club, writing in 2017, quoted another garden image of his: "The difference between classical and contemporary music is the difference between architecture and gardening."[7]

### Koan and Generative Music 1

Eno told his audience that he had received a letter from SSEYO, a company in Beaconsfield, about 40 kilometers (25 mi) from London. Its software made pieces that he heard as clearly in his own style, by means of about 150 rules of probability that govern the scale, the harmony and the movement from note to note.[1] The software was Koan. Holland describes two programs: Koan Pro, in which a composer writes a piece, and Koan Plus, which only plays one back. The composer sets ranges for some 150 parameters, such as pitch, rhythm, tempo and key, and the program makes random choices inside those ranges each time it runs. A Koan file holds only these settings and no audio or MIDI data, so it is small enough to send easily over the Internet.[5]

The archive of SSEYO's successor company, Intermorphic, says that Eno first used the term "generative music" in 1995, while he worked with Koan Pro.[8] His *Generative Music 1* came out in 1996 on a single 3.5-inch floppy disk that held twelve pieces and the Koan Plus player. It ran under Windows on a PC with a 486 processor and eight megabytes of memory, and it needed a Creative Labs AWE32 or SB32 sound card or a TDK MusicCard. Without one of those cards, the pieces sounded very different. Intermorphic recalls that only one or two thousand copies were made, and it says that Koan later grew into its Wotja software.[8] Sound On Sound explained the need for the special cards: the pieces played samples that Eno had made for them. The magazine also noted that the release was a program, not a recording, and that each playing sounded like Eno while its notes could change every time.[2]

### Apps

Eno later made generative apps with the designer Peter Chilvers, among them Bloom, Trope and Scape.[9] Scape came out in 2012.[7] At the start of 2017, Eno released *Reflection*, an ambient work of about 54 minutes.[9] It came both as an album and as an app that takes no input from the listener and shows a grid of slowly changing colors while the music runs. Eno's notes for the release describe ambient music as music without an end, there for as long as a listener wants it. Clayton Purdom of The A.V. Club reports Eno's comparison of the app with sitting beside a river that stays the same river while it is always changing.[7]

## Generative music in games

### Spore

In January 2007 Eno confirmed that he would work on the music of Spore, a game from Will Wright's team. Engadget reported that Wright's team wanted sound as procedural as the game itself, rather than loops that change at each new level. It also reported that Eno was making a program called "The Shuffler," which would build the score from sampled fragments.[10]

Kent Jolly, who led the sound team at the studio Maxis, told Mix magazine that most of the music was not looped but generated in real time. The game could put drum loops into new random orders and played pads and other parts as [[MIDI|Background/MIDI]] notes that it chose at random. Eno worked with Jolly in London and at Maxis, and he made sounds on his Mac that the team sampled and loaded into the game as instruments.[11] A second kind of music copied Eno's Shuffler software, which had played tracks from his earlier CD sets in random order. On a planet in the space stage, for example, the system picks a new sample every 10 to 30 seconds, and groups of samples form tracks that never stop changing. Cliff Martinez wrote part of the music for space.[11]

Players also make music in Spore. In the civilization stage they pick beats and a lead instrument and write tunes in a note editor, where they can set the tempo and change the length of notes, or they let an algorithm make a random melody. Jolly, Eno, Wright and the engineer Cyril Saint-Girons conceived the note editor.[11] Saint-Girons said in an interview on the game's official site that he had built the game's procedural audio tool in an EA research group before he joined the team, and that it was based on the open-source program Pd. He said that the music of the creature stage is sparse and mainly gives feedback on play, while the cell stage is busy, and that the freedom of the procedural system sometimes cost performance.[12]

### Minecraft

Daniel Rosenfeld, who records as C418, wrote the music for Minecraft.[13] The game could not tell what the player was doing, whether in a cave or in a house of the player's own, so Rosenfeld wrote music that does not explain anything. Its music could start at random 15 to 20 minutes into play, at a time when nothing else was playing. He found that the pause between pieces helped the music. In his view, players accept music that plays while nothing happens. The game's sound engine also had limits, and two songs played at once could crash it.[13]

Rosenfeld told Chase Ramsey of Kill Screen in 2015 that because the music is random, it often arrives while the player is doing something that matters, and the player feels that the moment was made for them. Ramsey compared him with Eno, who meant *Music for Airports* to suit what travelers were already going through.[14] Rosenfeld named Eno, Vangelis and the loop experiments of Reich among his influences. He described the score as about 80 percent electronic and 20 percent acoustic, and Ghostly International reissued *Minecraft Volume Alpha* on vinyl and CD on August 21, 2015.[15] Joe Muggs of Bandcamp Daily describes the music as often a few notes in very pure tones, and quotes Rosenfeld asking himself how few notes a piano needs before it moves a listener.[16]

### No Man's Sky

Sean Murray, who led the making of No Man's Sky at Hello Games, licensed the song "Debutante" by the British band 65daysofstatic for the game's first trailer in 2013, and then asked the band for a new album that the studio would break into parts and remix.[17] In May 2016 the game's release was set for August 9, after a delay from June 21. The band's Paul Wolinski explained that the game does not make its music by synthesis, as in [[procedural sound effects|Background/Procedural sound effects]]. That would take resources the game could not spare, and the band plays loud music with guitars and drums. Instead the game stores recorded audio, and rules designed partly by the band and more by Paul Weir of Hello Games choose and combine it in response to the player.[18]

The band wrote about two hours of music, released as *No Man's Sky: Music for an Infinite Universe*, and spent a year taking it apart for the game's audio engine.[19] To test the result, the band built its own rule system in Ableton Live and Max for Live, with extra tools for Unity and FMOD, meant to imitate the game's algorithms. It recorded drones with microphones in front of amplifiers, and Wolinski said that a task might call for as many as 50 guitar drones in E minor. The band kept the fragments that a normal album would throw away.[17] Wolinski gave a rough example of such a rule, in which sounds from a pool start at random, no more than 16 at a time, with a timing of between three and seven seconds.[19]

In the game, a tool that Weir calls Pulse plays this material. Weir told the company Audiokinetic that Pulse is at heart a random file player. Each "instrument" in it is a set of sounds, usually variants of one sound, placed on a canvas with rules for how often it plays and for its pitch, pan and volume. The rules depend on four kinds of soundscape, for planets, space, being wanted and the map, and the game had 24 sets of soundscapes. Pulse writes its soundscape data for Wwise, the game's [[audio middleware|Background/Audio middleware concepts]], and the state and switch system of Wwise drives the ambient sound. Weir says that about 90 percent of what the band made went into the game, and that the only audio synthesized by procedure is the creature voices and background wildlife.[20]

### Rain World

Rain World came out on March 28, 2017. Rain kills its player, who must reach one of the game's waterproof shelters in time and must have eaten enough food to survive the hibernation that follows. The player is both hunter and prey.[21] The game is by the studio Videocult, and the creature that the player controls is called a slugcat. James Primate wrote about 3.5 hours of music for it together with Lydia Primal. Kill Screen reported in 2016 that the sound of the world, such as wind and dripping water, plays most of the time, and that melodic pieces join it in particular places or events. Each level had about ten variations of music for different levels of threat from a nearby enemy, and the music calms when the slugcat gets away.[22]

Jerry Jeriaska of The Ongaku writes that Primate wanted the music to put players inside the creature's mind, with tension that rises as threats increase. Joar Jakobsson built a system that links the music to the enemies' artificial intelligence. Each region has layers of sound that make up an alarming piece, and the game brings in each layer according to how close the danger is. Every creature has its own weights and desires, so a creature that takes no interest in the slugcat builds less threat music.[23] During work on the Downpour expansion, AndrewFM and Connor tried making the threat music change when the slugcat eats a mushroom, but dropped the idea because it would have needed extra layers for every region. The composer Progfox, speaking of the original score by Primate and Primal, said that it is willing to use silence.[23]

## See also

- [[Seeded randomness|Background/Seeded randomness]]
- [[Seeded variety that stays good|Background/Seeded variety that stays good]]
- [[Melody|Background/Melody]]

## References

1. Eno, Brian (July 7, 1996). ["Generative Music"](https://inmotionmagazine.com/eno1.html). *In Motion Magazine*. Retrieved December 19, 2026.
2. Heywood, Brian (June 1996). ["CD Grab: Koan Plus & Generative Music 1"](https://www.soundonsound.com/techniques/cd-grab-koan-plus-generative-music-1). *Sound On Sound*. Retrieved December 15, 2026.
3. Peterson, Ivars (August 23, 2001). ["Mozart's Melody Machine"](https://sciencenews.org/article/mozarts-melody-machine-0). *Science News*. Retrieved December 19, 2026.
4. ["Musical Game Devised by Henry Gilbert"](https://musiclib-exhibits.library.yale.edu/exhibits/beyondpaper/gilbert_musical_game.html). *Gilmore Music Library, Yale University*. Retrieved December 15, 2026.
5. Holland, Simon (June 14, 1996). ["Dice game music"](https://www.timeshighereducation.com/node/97856). *Times Higher Education*. Retrieved December 19, 2026.
6. ["Illiac Suite"](https://distributedmuseum.illinois.edu/exhibit/illiac-suite/). *Distributed Museum, University of Illinois Urbana-Champaign*. Retrieved December 19, 2026.
7. Purdom, Clayton (January 16, 2017). ["Brian Eno's latest isn't an album, it's a process"](https://www.avclub.com/brian-eno-s-latest-isn-t-an-album-it-s-a-process-1798256494). *The A.V. Club*. Retrieved December 19, 2026.
8. ["Generative Music & Eno's GM1 w/ SSEYO Koan (now WOTJA) Software"](https://intermorphic.com/sseyo/koan/generativemusic1/). *Intermorphic*. Retrieved December 19, 2026.
9. Gotrich, Lars (January 3, 2017). ["Stream Brian Eno's Ambient Album 'Reflection'"](https://www.npr.org/sections/allsongs/2017/01/03/508013842/stream-brian-enos-ambient-album-reflection). *NPR*. Retrieved December 19, 2026.
10. Kietzmann, Ludwig (January 16, 2007). ["Eno to generate Spore soundtrack"](https://www.engadget.com/2007-01-16-eno-to-generate-spore-soundtrack.html). *Engadget*. Retrieved December 15, 2026.
11. Jackson, Blair (September 1, 2008). ["SFP: The Magical World of 'Spore'"](https://www.mixonline.com/sfp/sfp-magical-world-spore-369211). *Mix*. Retrieved December 19, 2026.
12. ["Interview with Cyril"](https://www.spore.com/comm/updates/update101508). *Spore*. Electronic Arts. Retrieved December 19, 2026.
13. Burns, Todd L. (August 21, 2015). ["Interview: Minecraft's Soundtrack Composer C418"](https://daily.redbullmusicacademy.com/2015/08/c418-interview). *Red Bull Music Academy Daily*. Retrieved December 15, 2026.
14. Ramsey, Chase (August 11, 2015). ["The quiet importance of the Minecraft soundtrack"](https://www.killscreen.com/quiet-importance-minecraft-soundtrack/). *Kill Screen*. Retrieved December 15, 2026.
15. Pangburn, DJ (June 29, 2015). ["Minecraft's Composer Explains Why the Music Is So Weird"](https://www.vice.com/en/article/minecrafts-composer-explains-why-the-music-is-so-weird). *Vice*. Retrieved December 15, 2026.
16. Muggs, Joe (September 6, 2018). ["C418 on Minecraft and Excursions"](https://daily.bandcamp.com/features/c418-minecraft-excursions-interview). *Bandcamp Daily*. Retrieved December 15, 2026.
17. Seppala, Timothy J. (August 11, 2016). ["Crafting the algorithmic soundtrack of 'No Man's Sky'"](https://www.engadget.com/2016-08-11-no-mans-sky-soundtrack-65daysofstatic-interview.html). *Engadget*. Retrieved December 15, 2026.
18. Hilliard, Kyle (May 30, 2016). ["65daysofstatic On Creating No Man's Sky's Generative Soundtrack"](https://gameinformer.com/b/features/archive/2016/05/30/65daysofstatic-on-creating-no-man-39-s-sky-generative-soundtrack). *Game Informer*. Retrieved December 15, 2026.
19. Laing, Rob (August 9, 2016). ["How 65daysofstatic built the soundtrack to No Man's Sky's infinite universe"](https://www.musicradar.com/news/guitars/how-65daysofstatic-built-the-soundtrack-to-no-mans-skys-infinite-universe-641184). *MusicRadar*. Retrieved December 15, 2026.
20. Mongeau, Anne-Sophie. ["Behind the Sound of 'No Man's Sky': A Q&A with Paul Weir on Procedural Audio"](https://www.audiokinetic.com/en/blog/behind-the-sound-of-no-mans-sky-a-qa-with-paul-weir-on-procedural-audio). *Audiokinetic*. Retrieved December 19, 2026.
21. Concepcion, Miguel (March 31, 2017). ["Rain World Review"](https://www.gamespot.com/reviews/rain-world-review/1900-6416648/). *GameSpot*. Retrieved December 19, 2026.
22. Mccarthy, Caty (April 28, 2016). ["The threat music and animal sounds of Rain World"](https://killscreen.com/the-threat-music-and-animal-sounds-of-rain-world). *Kill Screen*. Retrieved December 19, 2026.
23. Jeriaska, Jerry (June 4, 2023). ["Rain World Audio Design Stories: Maze Runner to Downpour"](https://www.theongaku.com/posts/rain-world-audio-design-stories-maze-runner-to-downpour). *The Ongaku*. Retrieved December 19, 2026.
