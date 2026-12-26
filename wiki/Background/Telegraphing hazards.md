# Telegraphing hazards

---

In game design, **telegraphing** is the practice of warning the player shortly before an enemy attack, a trap or another hazard takes effect. The warning gives the player time to see the danger and respond. The word comes from the everyday sense of giving something away in advance, as a boxer does with a punch that is easy to see coming. Designers tie clear warnings to fair difficulty, in which a loss comes from the player's own mistake and not from confusion. The idea runs from action games, where enemies wind up before they strike, to a turn-based strategy game that shows every enemy attack before the player moves.

A related idea in animation is anticipation, by which a character visibly prepares for an action, such as crouching before a jump, and researchers have used it to make a robot's actions easier to read. In fighting games, the frames before an attack can hit are called its startup, and a very short startup leaves no time to react by sight. Designers add sounds, glowing marks, on-screen symbols and controller vibration to the motion. Guidelines on accessibility ask that no essential warning depend on one sense alone. The length of a warning is limited by human reaction time. For a simple visual signal, it is a little over 200 milliseconds in large laboratory samples, and it grows when other information must be taken in. Platformers also build hazards into the level, such as platforms that burn, sink or break. Some games introduce each new hazard first in a safe place, where it can be studied before it becomes deadly.

**Contents**

- 1 Definition
- 2 Anticipation in animation
- 3 Tells and wind-ups
  - 3.1 Startup, active and recovery
  - 3.2 Examples in action games
  - 3.3 Delays and feints
- 4 Cues for more than one sense
- 5 Timing and reaction time
- 6 Hazards in the environment
- 7 Teaching a hazard
- 8 Fairness and readability
- 9 See also
- 10 References

## Definition

Outside games, Merriam-Webster gives one sense of the verb "telegraph" as making something known through signs ahead of time, often without meaning to. Its example is a boxer who loses because his punches are telegraphed.[1] In game design, the sign is given on purpose: Marcin Matuszczyk, the boss fight lead on *Tomb Raider: Legacy of Atlantis* at Flying Wild Hog, told the Digital Dragons conference in Kraków that boss attacks should be telegraphed through signals from the character and made clear with visual and audio cues.[2]

Some games carry telegraphing to its limit. In *Into the Breach*, a turn-based strategy game by Subset Games, the designers made telegraphed attacks a fixed rule of the design: every enemy attack is shown in advance, and attacks have no chance to miss.[3] Matthew Davis of Subset Games told the Game Developers Conference (GDC) in 2019 that the interface was built around this rule, with the target and the type of attack shown for each enemy. He added that a random element placed in this otherwise deterministic design annoyed players.[3]

## Anticipation in animation

Anticipation is the movement by which a character prepares for an action, such as a jump or a punch; before a jump, for example, the character first squats down.[4] Leila Takayama, Doug Dooley and Wendy Ju trace the principle to the Disney studio. In their account, Frank Thomas and Ollie Johnston set out a group of Disney animation principles, among them anticipation and follow-through, and John Lasseter of Pixar later applied these principles to 3D computer animation in an ACM paper, with anticipation as a main way of making actions readable.[5]

In their own study, presented at the Human-Robot Interaction conference in 2011, an animated PR2 robot made a small expressive movement just before each task, such as turning its head toward the way it was about to move.[5] Among 273 viewers, this "forethought" made people more sure of what they thought the robot was doing and made it seem more appealing and approachable, although it did not raise the share of descriptions that matched the robot's actual goal.[5]

## Tells and wind-ups

### Startup, active and recovery

Fighting games give the parts of an attack precise names. Capcom's "SF Seminar" columns for *Street Fighter V* call the time from the start of an attack until it can hit the startup, the time during which the attack has a hitbox (the area that registers a hit) the active frames, and the time after the active frames until the character can move again the recovery.[6] The same column notes that attacks with fast startup are usually hard to beat, so in that genre a fast attack tends to be a strong one.[6]

Jason McDonald, the lead combat designer of *God of War* at Sony Santa Monica, said in a 2012 interview that the moves of enemies and bosses have to be readable so that players can avoid them. He described a trade-off in which quick attacks do little damage but have short recovery, while slow attacks do more damage and leave the attacker open for longer.[7] Speaking of multiplayer, he also said that players' own attacks need enough recovery and a clear enough visual tell for an opponent to read, avoid and counter them.[7]

### Examples in action games

Visual symbols are often added to the animation. In *God of War* (2018), yellow and red rings around enemies showed which response an attack called for. Ted Fishman, lead combat designer at Sucker Punch, said these rings strongly influenced *Ghost of Tsushima*, which uses glints of blue and red to warn of attacks that cannot be blocked or that can be parried.[8] In *Sekiro: Shadows Die Twice*, a flashing red kanji character flags three types of special enemy attack. PC Gamer's guide adds that enemies pause briefly before such an attack, and that a weapon held near the body suggests a thrust while a weapon held out wide suggests a slash.[9]

An effect drawn on the motion can carry the warning as well. Matuszczyk gave the example of a sword trail that shows how far the player must step back to stay out of reach.[2]

### Delays and feints

A tell can be used against the player. In *Elden Ring*, some enemies hold their pose before an attack for longer than usual, as if to tease the player. The news site Automaton describes how the boss Margit keeps his sword raised and follows the player before he brings it down, punishing a careless dodge made in panic.[10] The article notes that players normally use the movements before an attack to time their dodges and blocks.[10]

## Cues for more than one sense

Many warnings combine sight, sound and touch. The Xbox Accessibility Guidelines, published by Microsoft, ask that any visual information needed to understand play also be given through at least one other sense, such as spatial audio or haptic feedback, and that any audio needed for play also have a visual form that shows the type and direction of the sound.[11] They ask that haptics, the vibration of the controller, always be paired with another cue, because some players turn vibration off or use devices without it.[11] Among the examples it lists, *Grounded* shows a red halo that marks damage and its direction, and *Killer Instinct* pans its attack, hit and block sounds in stereo so that blind players can follow both fighters by ear.[11]

The Game Accessibility Guidelines, a set of guidelines written for developers, make the same point from the side of sound: essential information should not be given by sound alone. Their example is a siren that warns of an imminent event, which also needs a visual form such as an icon, an effect or text. The guidelines note that deaf and hard-of-hearing players, players in noisy rooms and players with poor speakers can all miss such a cue, and suggest testing by having a newcomer play with the sound muted.[12]

Designers differ on how a cue should be given. Matuszczyk said that showing a warning in the game world is more immersive than showing it in the user interface.[2] Takahisa Taura, combat lead on *Nier: Automata*, prefers boss attacks that fall in time with the game's music.[13]

## Timing and reaction time

A telegraph must last longer than the time a player needs to notice it and act. In a study of 1,469 people aged 18 to 65, David Woods and colleagues measured a mean simple visual reaction time of 231 milliseconds, or 213 milliseconds after correcting for the delays of their computer hardware.[14] A second experiment with 189 people aged 18 to 82 gave 238 milliseconds, or about 220 milliseconds after correction.[14] Reaction times rose with age by about half a millisecond a year, mainly because older people were slower to start the movement, while the time to detect the signal itself, estimated at about 131 milliseconds, or 120 after correcting for display delays, did not change with age.[14] Other computerized studies listed by the authors report means from 233 milliseconds to nearly 400 milliseconds, and Francis Galton's measurements in 1884 to 1893 gave 181 to 189 milliseconds.[14]

Games measure time in frames. Capcom's "SF Seminar" divides each second of *Street Fighter* into 60 frames of about 0.017 seconds each, and states that a player's reaction alone, even to something as simple as a flash on screen, takes at least ten frames, with more time needed when other information must be processed. The column adds that a move whose startup lasts three frames cannot be answered by sight.[15]

Laboratory tasks also show that expectation shortens reaction. When the wait before a signal varies from trial to trial, responses tend to be slowest after short waits and fastest after long ones, an effect that Philip Schmalbrock and Christian Frings note is usually put down to temporal expectancy. In one such task, they found reaction times of 522 milliseconds after short waits and 503 milliseconds after long ones.[16] In games, such margins can be set very finely: GamesRadar+ reports that the size of the parry window in *Star Wars Jedi: Fallen Order*, a game Jason de Heras worked on, changed during development down to the millisecond.[13]

## Hazards in the environment

Hazards can also be part of the level itself. In a framework for analyzing 2D platformer levels, presented at the ACM SIGGRAPH Sandbox Symposium in 2008, Gillian Smith, Mee Cha and Jim Whitehead define platforms as any objects the avatar can safely walk or run across, and obstacles as any object that can damage the avatar.[17] They note that platforms may be temporary, lasting for a set time or a set number of touches, and that such platforms force quick decisions. In *Sonic the Hedgehog*, platforms catch fire and burn away after Sonic lands on them, and in *Super Mario World* a platform beneath a reward goes down under the water, leaving Mario little time to stand on it.[17] The authors group the components of a level into short rhythm groups and treat the breaks between them as safe places to rest, since long stretches of action without a pause make errors more likely.[17]

The developers' own accounts show the same concerns. In *Shovel Knight: Specter of Torment*, Yacht Club Games made dirt blocks break when Specter Knight jumps off them, which made walkways of dirt more dangerous.[18] In one stage of the first *Shovel Knight*, the cannonballs are evenly spaced, just close enough for the player to bounce from one to the next with the shovel.[19]

## Teaching a hazard

Some designers show a hazard in a safe setting before it can kill. Sean Velasco of Yacht Club Games told the writer David L. Craddock, in a book excerpt published by Kotaku, that new ideas are first presented where players have room to experiment and come to understand the object, the enemy or the situation, after which the challenge rises step by step: one idea is taught, then a second, and then the two are combined.[19] Craddock adds that the game never makes players get past an obstacle that is new to them.[19] Yacht Club wrote of *Specter of Torment* that its play should be taught naturally and built up one step at a time.[18]

## Fairness and readability

Fairness in this sense means that the player can tell what went wrong. Matuszczyk summed it up as making sure that losses come from the player's errors and not from confusion.[2] Directors and combat leads have described hidden limits that serve this aim. Gareth Glover, associate game director of *Assassin's Creed Valhalla*, said the team used light "tricks" to control how many enemies attack the player, where they stand and when they strike, and Hideaki Itsuno, director of *Devil May Cry 5*, named adjustments to attacks from off-screen enemies and to the hit detection of dodges.[13]

Readability can also be traded against other goals. Christian Wohlwend, principal game designer at Naughty Dog, said that the wider camera of *God of War* (2018) gave up some sense of impact but made targets much easier to read and helped players keep track of several enemies.[8] In *Into the Breach*, where every attack is shown, Davis presented the full telegraph as a choice that changed what counts as a threat in the game.[3]

## See also

- [[Fairness in physics games|Background/Fairness in physics games]]
- [[Game feel and juice|Background/Game feel and juice]]
- [[Platformer controllers|Background/Platformer controllers]]
- [[Procedural animation|Background/Procedural animation]]
- [[Teaching without words|Background/Teaching without words]]
- [[Diegetic interfaces|Background/Diegetic interfaces]]
- [[Obstacle courses in games|Background/Obstacle courses in games]]
- [[Quicksand|Background/Quicksand]]
- [[Geysers and hot springs|Background/Geysers and hot springs]]

## References

1. ["Telegraph"](https://www.merriam-webster.com/dictionary/telegraph). *Merriam-Webster Dictionary*. Merriam-Webster. Retrieved December 25, 2026.
2. Bailey, Dustin (May 27, 2026). ["Tomb Raider: Legacy of Atlantis boss fight lead points to Elden Ring as a stellar example of how to make sure they're fair"](https://www.gamesradar.com/games/action-rpg/tomb-raider-legacy-of-atlantis-boss-fight-lead-points-to-elden-ring-as-a-stellar-example-of-how-to-make-sure-theyre-fair/). *GamesRadar+*. Retrieved December 25, 2026.
3. Davis, Matthew (2019). ["Into the Breach Design Postmortem"](https://media.gdcvault.com/gdc2019/presentations/Into%20the%20Breach%20Postmortem%20Final.pdf). *GDC Vault*. Game Developers Conference. Retrieved December 25, 2026.
4. ["Anticipation principle"](https://learn.toonboom.com/modules/animation-principles/topic/anticipation-principle). *Toon Boom Learn*. Toon Boom Animation. Retrieved December 25, 2026.
5. Takayama, L.; Dooley, D.; Ju, W. (2011). ["Expressing Thought: Improving Robot Readability with Animation Principles"](https://doi.org/10.1145/1957656.1957674). *HRI '11*. ACM.
6. ["SF Seminar, Hour 9: The Basics of Attacking: The Basics of Attack Composition"](https://game.capcom.com/cfn/sfv/column/131432?lang=en). *Capcom Fighters Network*. Capcom. Retrieved December 25, 2026.
7. Nutt, Christian (June 11, 2012). ["The Secrets of Brutality: God of War's Combat Design"](https://www.gamedeveloper.com/design/the-secrets-of-brutality-i-god-of-war-i-s-combat-design). *Game Developer*. Retrieved December 25, 2026.
8. Turi, Tim (October 4, 2022). ["Game developers explain what makes God of War (2018)'s combat tick"](https://blog.playstation.com/2022/10/04/game-developers-explain-what-makes-god-of-war-2018s-combat-tick/). *PlayStation Blog*. Sony Interactive Entertainment. Retrieved December 25, 2026.
9. Davenport, James; Messner, Steven; Senior, Tom (March 25, 2019). ["Sekiro combat guide: 17 tips for mastering the blade and minimizing losses"](https://www.pcgamer.com/sekiro-guide/). *PC Gamer*. Retrieved December 25, 2026.
10. Narita, Sayoko (March 16, 2022). ["Elden Ring's delayed attacks pummel players and become a meme"](https://automaton-media.com/en/news/20220316-10577/). *Automaton*. Retrieved December 25, 2026.
11. ["Xbox Accessibility Guideline 103: Additional channels for visual and audio cues"](https://learn.microsoft.com/en-gb/gaming/accessibility/xbox-accessibility-guidelines/103). *Microsoft Learn*. Microsoft. November 13, 2026. Retrieved December 25, 2026.
12. ["Ensure no essential information is conveyed by sounds alone"](https://gameaccessibilityguidelines.com/ensure-no-essential-information-is-conveyed-by-sounds-alone/). *Game Accessibility Guidelines*. Retrieved December 25, 2026.
13. Cryer, Hirun (January 7, 2022). ["Four veteran combat designers on how to make a battle system memorable"](https://www.gamesradar.com/four-veteran-combat-designers-on-how-to-make-a-battle-system-memorable/). *GamesRadar+*. Retrieved December 25, 2026.
14. Woods, D. L.; Wyma, J. M.; Yund, E. W.; et al. (2015). ["Factors influencing the latency of simple reaction time"](https://doi.org/10.3389/fnhum.2015.00131). *Frontiers in Human Neuroscience*. 9: 131. doi:10.3389/fnhum.2015.00131.
15. ["SF Seminar, Hour 1: An overview of in-game time"](https://game.capcom.com/cfn/sfv/column/112424?lang=en). *Capcom Fighters Network*. Capcom. Retrieved December 25, 2026.
16. Schmalbrock, P.; Frings, C. (2022). ["Temporal expectancy modulates stimulus–response integration"](https://doi.org/10.3758/s13414-021-02361-7). *Attention, Perception, & Psychophysics*. 84 (1): 221–230. doi:10.3758/s13414-021-02361-7.
17. Smith, G.; Cha, M.; Whitehead, J. (2008). ["A Framework for Analysis of 2D Platformer Levels"](https://expressiveintelligence.github.io/papers/smith-sandbox-08.pdf). *ACM SIGGRAPH Sandbox Symposium*. Retrieved December 25, 2026.
18. ["Specter of Torment Level Design Deep Dive (1/5)"](https://www.yachtclubgames.com/blog/specter-of-torment-level-design-deep-dive-1-5). *Yacht Club Games*. January 21, 2020. Retrieved December 25, 2026.
19. Craddock, David L. (October 16, 2018). ["How Shovel Knight's Developers Modernized NES Game Design"](https://kotaku.com/how-shovel-knights-developers-modernized-nes-game-desig-1829767941). *Kotaku*. Retrieved December 25, 2026.

*Categories: Game design | Level design | Animation*
