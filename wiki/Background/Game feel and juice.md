# Game feel and juice

---

**Game feel** is the sensation of controlling something in a game: how it responds to the player's input and how that response looks, sounds and feels. **Juice** is the extra feedback that game developers add to make actions more satisfying, such as objects that stretch and bounce, screen shake, particles and sound. The designer Steve Swink broke game feel into six parts, and the talks "Juice It or Lose It" by Martin Jonasson and Petri Purho and "The Art of Screenshake" by Jan Willem Nijman of Vlambeer showed how much small touches can change a plain game. Other developers have warned that too much juice can waste time and distract from the game.

**Contents**

- 1 Game feel
- 2 Juice
- 3 Screen shake and hit-stop
- 4 Easing, particles and trails
- 5 Criticism and restraint
- 6 See also
- 7 References

## Game feel

Steve Swink of Flashbang Studios called game feel an overlooked part of how people interact with computers, in a feature that Game Developer published in 2007 under the title "Game Feel: The Secret Ingredient".[1] He divided it into six parts: input, response, context, polish, metaphor and rules.[1] Using Super Mario 64 as his main example, he argued that the character's movements mean little without objects in the world to use them on, and that the spacing of those objects is itself a design choice. Objects that are packed tightly can feel clumsy and oppressive, while objects that are far apart can make the game feel trivial.[1]

Swink recommended building a test space in which to tune the feel of the controls before work on the rest of the game begins.[1] He described polish as the sensory cues that make an object convincing, and suggested that designers list these cues and rank them by importance, with a "squishy" object as an example.[1]

## Juice

At GDC Europe in 2012, Martin Jonasson and Petri Purho gave the talk "Juice It or Lose It" at the Independent Games Summit.[2] The session promised "neat little tricks you can apply to any game to make it more satisfying to play", shown by making a plain game more exciting on stage.[2] They started with a simple clone of Breakout and made it livelier step by step with tweening, stretching and squeezing.[3] Jonasson described juicy things as things that "wobble, squirt, bounce around, and make little cute noises", and called juice a phrase for anything that makes a game more satisfying to interact with. In his words, "it's about maximum output for minimum input."[3]

Purho argued that a juicy game is more fun to interact with and feels more professional, and that crude graphics matter less than interactivity: "It doesn't matter if the graphics are crappy, but if it lacks that interactivity, it feels off."[3]

## Screen shake and hit-stop

Jan Willem Nijman, a co-founder of Vlambeer, gave the talk "The Art of Screenshake" at the Control Conference in Amsterdam, as part of the INDIGO Classes series.[4] He began with a dull side-scrolling shooter and showed 30 small changes, each of which made it better.[4] Two of them were shaking the screen slightly in the direction opposite to the player's gunfire, and giving enemies a 33% chance to explode harmlessly when they die.[4]

Hit-stop, or block stop when the attack is blocked, is a brief pause of both characters when an attack connects. A Street Fighter V lesson on Capcom's Fighters Network site describes it as purely visual, there to make the player feel the impact and weight of an attack, and gives an example game in which light, medium and heavy attacks cause 8, 12 and 16 frames of it.[5] The lesson says that hit-stop is usually set for the whole system of a game rather than for each move, which keeps the feel of control and the tempo of play.[5] Developers outside fighting games tune it by hand too. PC Gamer reported in 2024 that Max Matzenbacher, the senior combat designer of Obsidian's Avowed, set the hit-stop of each weapon differently, and that he called hit-stop "ubiquitous" in Street Fighter.[6]

## Easing, particles and trails

Nathan Lovato, writing on Game Developer in 2015, described easing as the change of speed that gives motion a sense of inertia. He advised that elements that appear on screen, especially parts of the interface, should ease out, so that they slow down as they reach their final position.[7] For abrupt movement he recommended exponential easing, and for softer movement the simpler quadratic easing.[7] Dust when a character lands or runs and sparkles or stars on a collision add a sense of impact.[7]

Trails stress the arc of a fast object such as a sword's slash, but Lovato warned that they also slow the motion down, as an animator's smear frames do, and can weaken the impact, so a sword's trail should vanish when it hits.[7] Some juice is cheap to run. In a 3D engine such as Unity, vertex colors give three channels for masks that are lightweight and easy to paint, for example to make only the exposed parts of foliage sway in the wind.[7]

## Criticism and restraint

Lovato himself warned that "used in excess, juicing techniques will both waste your time and annoy your users."[7] At the Independent Games Summit of GDC Europe in 2014, Folmer Kelly, a developer of Sets and Settings, gave the talk "Don't Juice It or Lose It" as a reply to Jonasson and Purho.[8] He agreed that polish makes a game feel more alive, but argued that it can cost the player some immersion, and that developers had given visual flair so much attention that the context around it got too little.[8]

## See also

- [[Particles on a budget|Background/Particles on a budget]]
- [[Plush squish and secondary motion|Background/Plush squish and secondary motion]]
- [[Platformer controllers|Background/Platformer controllers]]
- [[Gamepad-first controls|Background/Gamepad-first controls]]
- [[Playtesting|Background/Playtesting]]
- [[Springs and smoothing|Background/Springs and smoothing]]
- [[Tuning games from feedback|Background/Tuning games from feedback]]
- [[Motion sickness in games|Background/Motion sickness in games]]
- [[Responsiveness of game controls|Background/Responsiveness of game controls]]

## References

1. Alexander, Leigh (November 23, 2007). ["Feature: 'Game Feel - The Secret Ingredient'"](https://www.gamedeveloper.com/game-platforms/feature-game-feel---the-secret-ingredient-). *Game Developer*. Retrieved December 15, 2026.
2. Jonasson, Martin; Purho, Petri (2012). ["Juice It or Lose It"](https://gdcvault.com/play/1016487/Juice-It-or-Lose). *GDC Vault*. Game Developers Conference. Retrieved December 15, 2026.
3. ["Video: Is your game 'juicy' enough?"](https://gamedeveloper.com/design/video-is-your-game-juicy-enough-). *Game Developer*. August 23, 2013. Retrieved December 15, 2026.
4. Wawro, Alex (January 2, 2014). ["Vlambeer co-founder shares advice on building better action games"](https://gamedeveloper.com/design/vlambeer-co-founder-shares-advice-on-building-better-action-games). *Game Developer*. Retrieved December 15, 2026.
5. ["SF Seminar, Hour 11: The Basics of Attacking: Damage Part II"](https://game.capcom.com/cfn/sfv/column/131545?lang=en). *Capcom Fighters Network*. Capcom. Retrieved December 15, 2026.
6. Fenlon, Wes (November 22, 2024). ["If you've been worried about Avowed not looking punchy enough, Obsidian's combat designer has a hitstop animation 'superpower' that might reassure you"](https://www.pcgamer.com/games/rpg/if-youve-been-worried-about-avowed-not-looking-punchy-enough-obsidians-combat-designer-has-a-hitstop-animation-superpower-that-might-reassure-you). *PC Gamer*. Retrieved December 15, 2026.
7. Lovato, Nathan (April 1, 2015). ["Squeezing more juice out of your game design!"](https://gamedeveloper.com/design/squeezing-more-juice-out-of-your-game-design-). *Game Developer*. Retrieved December 15, 2026.
8. ["Video: Indies, resist the urge to 'juice it or lose it'"](https://gamedeveloper.com/design/video-indies-resist-the-urge-to-juice-it-or-lose-it-). *Game Developer*. October 17, 2014. Retrieved December 15, 2026.
