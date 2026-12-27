# Launching a character

---

**Launching a character** means throwing the player's figure through the air so that it lands in a chosen place, for example with a jump pad, a cannon or a blast of air. The figure follows a ballistic arc, the curve of a thrown stone, and the game has to find the starting velocity that makes this arc end at the target.

The arithmetic is short, and it has more than one answer, so games choose by a second rule, such as a fixed height for the arc or a fixed speed at the start. The player's own steering can spoil the arc, and *Psychonauts 2* switches it off for a moment during jumps that are aimed at a target.

**Contents**

- 1 The arc
- 2 Finding the launch velocity
  - 2.1 Aiming at the top of the arc
  - 2.2 Choosing the height
  - 2.3 Choosing the speed
- 3 Impossible and blocked arcs
- 4 Steering in the air
- 5 Real human cannonballs
- 6 See also
- 7 References

## The arc

Without air resistance, the sideways motion and the up-and-down motion of a thrown body do not affect each other. The sideways speed stays the same, while gravity changes the vertical speed evenly.[1]

The height of the arc depends only on the vertical part of the starting velocity: `h = v^2 / (2 * g)`, where `h` is the height above the start, `v` is the upward speed at the start and `g` is the strength of gravity. On flat ground, two different angles that add up to 90 degrees reach the same distance, one with a low arc and one with a high arc. The textbook formulas for flight time and distance hold only when the start and the landing are at the same height.[1]

## Finding the launch velocity

### Aiming at the top of the arc

*Quake III Arena*, whose source code id Software published, places a target point at the highest point of the leap and not at the landing. The code takes the height from the pad to that point and works out the time that a body needs to fall from it. The sideways speed is the distance divided by this time, and the upward speed is the time multiplied by gravity. The place where the player lands is not part of the calculation.[2]

### Choosing the height

The free shooter *Xonotic* aims at the landing itself. The designer gives a target and a height for the arc, and the height is measured from the higher of the two ends. The code first finds the upward speed for that height, then the time at which the body passes the height of the target, and then the sideways speed that covers the distance in this time.[3]

A quadratic equation has two solutions, which are the moments when the body passes that height on the way up and on the way down. For a target above the pad, a negative height in *Xonotic* selects the first of them and gives a nearly straight path, which suits a target on a ceiling. For a target below the pad, a negative height sends the player downward from the start.[3]

### Choosing the speed

The Unreal Engine has a function that starts from a fixed launch speed and looks for the angle. When there are two solutions, a setting chooses between the high arc and the low one.[4]

*Fortnite* leaves the aim to the builder of a map. Its launcher device has settings for the angle and the speed, which are 38 degrees and 50 meters per second (112 mph) in the standard version unless they are changed. With the setting for low gravity, players move more slowly during the launch, so that they can go on fighting.[5]

## Impossible and blocked arcs

With a fixed speed, a target can be out of reach. The Unreal function then reports that it has failed, or on request returns the velocity that comes nearest to the target. It can also test the arc for obstacles, with a sphere as thick as the thrown body.[4]

Chris Stark of Robot Entertainment treated such cases in a talk in 2017, with examples from the *Orcs Must Die!* games. The summary of the talk names ceilings, targets that are too near or too far, and situations with no solution at all.[6]

## Steering in the air

Players of *Psychonauts 2* can steer the hero in the air, because its team wanted them to be able to land exactly where they meant to. When a jump is aimed at a target, as from one pole to the next, the game works out a simple arc to it and switches this steering off for a short time. The game has about 80 sets of jump settings, some of them for enemies, and one is for a bounce on a trampoline.[7]

The ordinary jump from the ground does not follow a single arc. It is split into four phases that are tuned separately: a launch under strong gravity, two phases of floating under weak gravity, and a quick fall.[7]

## Real human cannonballs

Circus crews fire a weighted dummy before each show and adjust the cannon and the net until both are right. They take wind, body weight, humidity and temperature into account. In one accident the test dummy had soaked up water and was heavier than usual. The cannon then threw the performer, Elvin Bale, past the airbags, and he was left paralyzed in both legs.[8]

Performers try to land in the rear third of the net. It takes up their forward motion but also throws them back, so someone who lands too short can bounce onto the ground. *HowStuffWorks* gives the longest flight as 59 meters (193 ft), by David Smith Jr. in 2011.[8]

## See also

- [[Tunneling and CCD|Background/Tunneling and CCD]]
- [[Fixed timesteps|Background/Fixed timesteps]]
- [[Platformer controllers|Background/Platformer controllers]]
- [[Obstacle courses in games|Background/Obstacle courses in games]]
- [[Character controllers|Background/Character controllers]]
- [[Momentum in player movement|Background/Momentum in player movement]]

## References

1. ["4.3 Projectile Motion"](https://openstax.org/books/university-physics-volume-1/pages/4-3-projectile-motion). *University Physics Volume 1*. OpenStax. Retrieved December 26, 2026.
2. id Software. ["g_trigger.c"](https://github.com/id-Software/Quake-III-Arena/blob/master/code/game/g_trigger.c). *Quake III Arena source code*. GitHub. Retrieved December 26, 2026.
3. ["jumppads.qc source file"](https://xonotic.org/doxygen/qcsrc/jumppads_8qc_source.html). *Xonotic QuakeC documentation*. Retrieved December 26, 2026.
4. ["Suggest Projectile Velocity"](https://dev.epicgames.com/documentation/en-us/unreal-engine/BlueprintAPI/Game/SuggestProjectileVelocity). *Unreal Engine documentation*. Epic Games. Retrieved December 26, 2026.
5. ["Using D-Launcher Devices in Fortnite Creative"](https://dev.epicgames.com/documentation/fortnite/using-dlauncher-devices-in-fortnite-creative). *Fortnite documentation*. Epic Games. Retrieved December 26, 2026.
6. Stark, Chris (2017). ["Math for Game Programmers: Predictable Projectiles"](https://gdcvault.com/play/1024368/Math-for-Game-Programmers-Predictable). *GDC Vault*. Retrieved December 26, 2026.
7. Kelly-Sneed, Devin (April 23, 2024). ["Behind the Code: Designing Raz's Jump"](https://www.doublefine.com/news/devin-article-raz-jump). *Double Fine Productions*. Retrieved December 26, 2026.
8. ["How a Human Cannonball Works"](https://entertainment.howstuffworks.com/arts/circus-arts/human-cannonball.htm). *HowStuffWorks*. Retrieved December 26, 2026.
