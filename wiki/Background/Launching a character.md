# Launching a character

---

**Launching a character** means throwing the player's figure through the air so that it lands in a chosen place, for example with a jump pad, a cannon or a blast of air. The figure follows a ballistic arc, the curve of a thrown stone, and the game has to find the starting velocity that makes this arc end at the target.

The arithmetic is short, and it has more than one answer, so games choose by a second rule, such as a fixed height for the arc or a fixed speed at the start. The result holds only if nothing else pushes the figure on the way, which is why some games switch off steering in the air for a moment.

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

*Quake III Arena*, whose source code id Software published, places a target point at the highest point of the leap and not at the landing. The code takes the height from the pad to that point and works out the time that a body needs to fall from it. The sideways speed is the distance divided by this time, and the upward speed is the time multiplied by gravity.[2] The player then falls down the other half of the arc, and the level designer moves the point until the landing is right.

### Choosing the height

The free shooter *Xonotic* aims at the landing itself. The designer gives a target and a height for the arc, and the height is measured from the higher of the two ends. The code first finds the upward speed for that height, then the time at which the body passes the height of the target, and then the sideways speed that covers the distance in this time.[3]

A quadratic equation has two solutions, which are the moments when the body passes that height on the way up and on the way down. A negative height in *Xonotic* selects the first of them and gives a nearly straight path, which suits a target on a ceiling.[3]

### Choosing the speed

The Unreal Engine has a function that starts from a fixed launch speed and looks for the angle. When there are two solutions, a setting chooses between the high arc and the low one.[4]

*Fortnite* leaves the aim to the builder of a map. Its launcher has an angle, 38 degrees unless it is changed, and a speed of 50 meters per second (112 mph). Low gravity during the flight can be switched on, so that players can still fight in the air.[5]

## Impossible and blocked arcs

With a fixed speed, a target can be out of reach. The Unreal function then reports that it has failed, or on request returns the velocity that comes nearest to the target. It can also test the arc for obstacles, with a sphere as thick as the thrown body.[4]

Chris Stark of Robot Entertainment treated such cases in a talk about the *Orcs Must Die!* games in 2017. He listed arcs that hit a ceiling, targets that are too near or too far, and situations with no solution at all.[6]

## Steering in the air

Players of *Psychonauts 2* can steer the hero in the air, which its team saw as essential for landing exactly. When a jump is aimed at a target, as from one pole to the next, the game switches this steering off for a short time. The game has about 80 kinds of jump, among them a bounce on a trampoline.[7]

Its jumps do not follow a single arc. Each is split into four phases with their own gravity: a fast launch, two phases of floating near the top, and a sharp fall.[7] The simple formulas above do not hold for a character whose gravity changes in flight.

## Real human cannonballs

Circus crews fire a weighted dummy before each show and move the net until it lands well. Wind, body weight and even humidity change the flight. In one accident the dummy had soaked up water and was too heavy. The performer, Elvin Bale, was lighter, flew past the airbags and was left paralyzed in both legs.[8]

Performers aim for the back third of the net, which takes up the forward motion and throws them back toward the middle. The record flight of David Smith Jr. is given as 59 meters (193 ft).[8]

## See also

- [[Tunneling and CCD|Background/Tunneling and CCD]]
- [[Fixed timesteps|Background/Fixed timesteps]]
- [[Platformer controllers|Background/Platformer controllers]]
- [[Obstacle courses in games|Background/Obstacle courses in games]]
- [[Character controllers|Background/Character controllers]]

## References

1. ["4.3 Projectile Motion"](https://openstax.org/books/university-physics-volume-1/pages/4-3-projectile-motion). *University Physics Volume 1*. OpenStax. Retrieved December 26, 2026.
2. id Software. ["g_trigger.c"](https://github.com/id-Software/Quake-III-Arena/blob/master/code/game/g_trigger.c). *Quake III Arena source code*. GitHub. Retrieved December 26, 2026.
3. ["jumppads.qc source file"](https://xonotic.org/doxygen/qcsrc/jumppads_8qc_source.html). *Xonotic QuakeC documentation*. Retrieved December 26, 2026.
4. ["Suggest Projectile Velocity"](https://dev.epicgames.com/documentation/en-us/unreal-engine/BlueprintAPI/Game/SuggestProjectileVelocity). *Unreal Engine documentation*. Epic Games. Retrieved December 26, 2026.
5. ["Using D-Launcher Devices in Fortnite Creative"](https://dev.epicgames.com/documentation/fortnite/using-dlauncher-devices-in-fortnite-creative). *Fortnite documentation*. Epic Games. Retrieved December 26, 2026.
6. Stark, Chris (2017). ["Math for Game Programmers: Predictable Projectiles"](https://gdcvault.com/play/1024368/Math-for-Game-Programmers-Predictable). *GDC Vault*. Retrieved December 26, 2026.
7. Kelly-Sneed, Devin (April 23, 2024). ["Behind the Code: Designing Raz's Jump"](https://www.doublefine.com/news/devin-article-raz-jump). *Double Fine Productions*. Retrieved December 26, 2026.
8. ["How a Human Cannonball Works"](https://entertainment.howstuffworks.com/arts/circus-arts/human-cannonball.htm). *HowStuffWorks*. Retrieved December 26, 2026.
