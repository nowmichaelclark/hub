# Third-person character movement

---

In video games, **third-person character movement** is the set of rules and animations that turns the player's input into the motion of a character who is seen from outside. It has two parts that have to agree: a simple body that moves through the world, and a visible figure that appears to do the moving. Games differ in which of the two leads.

In *Super Mario 64* (1996) code moves the body, and the many poses follow. *Shadow of the Colossus* and *Uncharted* start from animation made by hand and add physics, inverse kinematics and layers on top. *Horizon Zero Dawn* mixes both, while *Overgrowth*, *Grow Home* and *Gibbon: Beyond the Trees* compute most of the motion while the game runs. Their developers describe the same conflict again and again, between a body that answers at once and a body that moves believably.

**Contents**

- 1 Building the feel first
- 2 Code that leads
  - 2.1 Super Mario 64
  - 2.2 Overgrowth
- 3 Animation that leads
  - 3.1 Shadow of the Colossus
  - 3.2 Uncharted
- 4 Mixed systems
  - 4.1 Horizon Zero Dawn
  - 4.2 Death Stranding
- 5 Bodies computed in play
  - 5.1 Grow Home
  - 5.2 Gibbon
- 6 Levels that fit the body
- 7 See also
- 8 References

## Building the feel first

The team of *Super Mario 64* began with a room of plain blocks in which Mario and Luigi could run, climb slopes and jump. The aim was to get the feeling of the 3D stick right before there was a game around it. Shigeru Miyamoto listed two goals of that time: to move the two brothers with the stick, and to change the view with a button.[1] Matt Gerardi of *The A.V. Club* called the tuning of these controls the first large hurdle of the project.[2]

At a show in November, some players said that the controls felt wobbly and slippery. The team then tightened the springs of the movement, in Miyamoto's words.[1] Eleven years after the game came out, he said that it had been fun just to move Mario around, and that he had felt at one point that it did not have to be a game at all.[3]

## Code that leads

### Super Mario 64

The team tried motion capture and in the end made all motion by hand. It built a skeleton for Mario in which the hips are the main joint and set the direction of the body. The start of a run, the lean forward and the lean into a turn were all built from that point. Yoshiaki Koizumi made the animation data and Yasunari Nishida programmed it. The game has 193 patterns of animation, and nearly 250 with those that were thrown out.[1]

Nishida said that the physics were not real ones, because a game that follows the true laws too closely is not much fun. Mario needed other calculations for each kind of motion and each kind of jump. His long jump is faster than his run, which Miyamoto called a lie that players do not notice in 3D.[1]

### Overgrowth

*Overgrowth* (2017), by Wolfire Games, is a fighting game about a rabbit who runs and leaps very fast. David Rosen of Wolfire explained in 2014 how few key frames its animation needs, because code can take over the repeated work.[4] Wolfire published the source code in 2022.[5]

The scripts show how the parts fit together. The character is a sphere that runs at 8 meters per second (18 mph). A position in a small space of blended poses is chosen from its speed, from how low it crouches and from how near a threat is. The body tilts with its speed and with its acceleration. A hard hit turns the character into a ragdoll, which can wake by itself when it is nearly still, or roll out earlier when the player presses a button and the ground under it is flat enough.[6]

Tom Hatfield of *PC Gamer* wrote of the joy of sailing through the air, but found the platforming far weaker than the fights, since the rabbit often grabbed another surface than the ledge he aimed for.[7]

## Animation that leads

### Shadow of the Colossus

The walk of each giant in *Shadow of the Colossus* (2005) starts from animation made by hand. The game computes where each foot has to stand and adjusts the legs with inverse kinematics, for the hero and his horse as well. Motion from physics and from the player's input is then added on top as extra data for the bones, a step that the team called motion addition.[8]

A hero who hangs from a shaking giant is not animated at all in the usual way. He swings as a chain of pendulums from the hand to the body and on to the foot, and his arm can stretch like a spring. For the collision with the giant he is a simple ball.[8]

### Uncharted

Christian Gyrling described the characters of *Uncharted: Drake's Fortune* (2007) as a stack of layers. Each layer handles one action, such as walking, breathing or the face, and has states with rules for the change from one to the next. Aiming and looking are small additions on top of the base motion. The team preferred them to inverse kinematics, which made the skin look odd or the body look stiff.[9] [[Skeletal animation|Background/Skeletal animation]] explains these terms.

## Mixed systems

### Horizon Zero Dawn

Paul van Grinsven of Guerrilla named the goal for the heroine of *Horizon Zero Dawn* (2017) as fluid and responsive. She runs at up to 6 meters per second (13 mph), jumps 1.5 meters (5 ft) high and walks on slopes of up to 50 degrees. A set of probes finds a smoothed slope of the ground, so that small bumps do not shake her.[10]

For her feet, the animation decides when a foot comes down, and the code decides where. When she jumps, the game predicts the path and corrects it slightly toward a good landing, with care that the player still feels in control. When she steps over something, the motion is stretched to fit its size. On a climb, places marked in the level draw her to them, and each hand and foot is then guided alone. Van Grinsven named the trade between snappy and realistic motion, and the very complex networks of animations, among the problems of the project.[10]

### Death Stranding

The *Death Stranding* games make walking itself hard, as [[Traversal in games|Background/Traversal in games]] describes. For the second game (2025), lead level designer Hiroaki Yoshiike said that fights need controls that answer at once, while the cargo on the hero's back has to sway in a believable way. Bringing the two together was difficult, and the team went back and forth many times.[11]

## Bodies computed in play

### Grow Home

The robot BUD in *Grow Home* (2015) has no fixed set of motions. The game computes the steps and the limbs from rules of physics and the player's input. Senior programmer Andy Buck said that one changed value, such as the length of a step, shows at once how the walk looks, which turns hours or days of work into seconds.[12]

The method has a price. A report in *Game Developer* called it a messy way to let a player cross a space. The player has to learn how the body moves, and not which button does what.[12]

### Gibbon

The apes of *Gibbon: Beyond the Trees* (2022) swing through the trees on a motion that is planned ahead. Eddy Boxerman described a model that begins with only two points, a hand and the center of mass. The result is mapped to five points, then to fourteen, and last to the bones that are drawn. For each swing the program tries many speeds and angles and scores them. It prefers a grip with the arm at a right angle to the motion, because any other angle loses speed in a jerk. The player does not steer each grip.[13]

## Levels that fit the body

In 2D, the developers of Mario had known to the pixel how far he can jump. In 3D, players found it too hard to judge a jump, so the levels were changed until a jump that was nearly right would work. The change came late, and Miyamoto recalled that the staff booed.[1][14]

A body with freer motion turns the problem around. Buck said that his team had to stop building puzzles with one answer, because the robot could reach every place in the world.[12] In *Death Stranding 2*, the designers offer several ways to each goal, a short one through enemies and a longer one that meets the dangers of nature, and the short one often leads over ground where it is hard to keep one's balance.[15]

## See also

- [[Momentum in player movement|Background/Momentum in player movement]]
- [[Responsiveness of game controls|Background/Responsiveness of game controls]]
- [[Swinging and grappling in games|Background/Swinging and grappling in games]]
- [[Procedural animation|Background/Procedural animation]]
- [[Character controllers|Background/Character controllers]]

## References

1. ["Super Mario 64 – 1996 Developer Interviews"](https://shmuplations.com/mario64/). *shmuplations*. Translated from two Japanese strategy guides of 1996. Retrieved December 27, 2026.
2. Gerardi, Matt (September 23, 2016). ["How and why Super Mario 64 changed gaming culture"](https://avclub.com/how-and-why-super-mario-64-changed-gaming-culture-1798252181). *The A.V. Club*. Retrieved December 27, 2026.
3. ["Iwata Asks: Super Mario Galaxy, Volume 4, 2. It's Fun Just Playing Around"](https://www.nintendo.com/en-gb/Iwata-Asks/Iwata-Asks-Super-Mario-Galaxy/Volume-4-Shigeru-Miyamoto/2-It-s-Fun-Just-Playing-Around/2-It-s-Fun-Just-Playing-Around-220674.html). *Nintendo*. Retrieved December 27, 2026.
4. ["Video: An indie approach to procedural animation"](https://gamedeveloper.com/design/video-an-indie-approach-to-procedural-animation). *Game Developer*. May 5, 2014. Retrieved December 27, 2026.
5. Obedkov, Evgeny (April 22, 2022). ["Wolfire turns Overgrowth into open source game, making it free for modding and changing"](https://gameworldobserver.com/2022/04/22/wolfire-turns-overgrowth-into-open-source-game-making-it-free-for-modding-and-changing). *Game World Observer*. Retrieved December 27, 2026.
6. Wolfire Games (2022). ["aschar.as"](https://github.com/WolfireGames/overgrowth/blob/main/Data/Scripts/aschar.as). *Overgrowth source code*. GitHub. Retrieved December 27, 2026.
7. Hatfield, Tom (October 16, 2017). ["Overgrowth review"](https://pcgamer.com/overgrowth-review). *PC Gamer*. Retrieved December 27, 2026.
8. ["The Making of 'Shadow of the Colossus'"](https://lukasz.dk/files/making_of_sotc.pdf). Translated from *Impress Watch*, December 7, 2005. Retrieved December 27, 2026.
9. Gyrling, Christian. ["Creating a Character in Uncharted: Drake's Fortune"](https://www.slideshare.net/slideshow/creating-a-character-in-uncharted-drakes-fortune/6925737). *Naughty Dog, slides*. Retrieved December 27, 2026.
10. van Grinsven, Paul (2017). ["Player Traversal Mechanics in the Vast World of Horizon Zero Dawn"](https://www.slideshare.net/slideshow/player-traversal-mechanics-in-the-vast-world-of-horizon-zero-dawn/72897525). *Guerrilla, slides from GDC 2017*. Retrieved December 27, 2026.
11. ["Kojima Productions developers answer the secrets of Death Stranding 2" (in Japanese)](https://game.watch.impress.co.jp/docs/interview/2011364.html). *GAME Watch*. May 8, 2025. Retrieved December 27, 2026.
12. ["Surrendering control without letting go: Procedural character movement"](https://gamedeveloper.com/design/surrendering-control-without-letting-go-procedural-character-movement). *Game Developer*. May 13, 2016. Retrieved December 27, 2026.
13. Boxerman, Eddy (March 18, 2022). ["Deep Dive: Physics-based animation in Gibbon: Beyond the Trees"](https://www.gamedeveloper.com/programming/deep-dive-physics-based-animation-in-i-gibbon-beyond-the-trees-i-). *Game Developer*. Retrieved December 27, 2026.
14. Wawro, Alex (September 21, 2016). ["How Nintendo devs grappled with making the first 3D Mario game"](https://gamedeveloper.com/design/how-nintendo-devs-grappled-with-making-the-first-3d-i-mario-i-game). *Game Developer*. Retrieved December 27, 2026.
15. ["Why Death Stranding 2 added long delivery routes" (in Japanese)](https://www.gamespark.jp/article/2026/12/25/176524.html). *Game\*Spark*. December 25, 2026. Retrieved December 27, 2026.
