# Platformer controllers

---

A **platformer controller** is the code that turns a player's input into the running and jumping of the character in a platform game. In game design, common features include a jump whose height depends on how long the button is held, different gravity on the way up and the way down, and small grace windows that accept a jump pressed a little too early or a little too late.

The grace windows have names among developers. **Coyote time** lets a character jump for a short moment after running off a ledge, and **jump buffering** remembers a jump pressed just before landing. Maddy Thorson described these and several other forgiving rules in Celeste in 2020, and Double Fine has published the tuning of the jump in Psychonauts 2.

**Contents**

- 1 Variable jump height
- 2 Gravity in phases
- 3 Grace windows
  - 3.1 Coyote time
  - 3.2 Jump buffering
  - 3.3 Corner correction and other help
- 4 Physics-based characters
- 5 See also
- 6 References

## Variable jump height

Many platformers let the player choose between a short hop and a full jump with one button. In Psychonauts 2, the length of time that the jump button is held sets the size of Raz's jump: releasing the button early ends the first two phases of the jump sooner, within minimum lengths, so the jump is smaller.[1] Thorson wrote that in Celeste the top of the jump has half gravity while the button is held.[2]

## Gravity in phases

Devin Kelly-Sneed of Double Fine described Raz's jump in 2024 as four phases with separate tuning. A fast launch under high gravity, with a multiplier of 1.45 on normal gravity, is followed by two "float" phases at a multiplier of 0.26, and a last phase raises gravity to 1.50 times normal for a quick drop before the jump ends.[1] The launch speed is about 1,560 centimeters per second (51 ft/s) for a character about 125 centimeters (4 ft 1 in) tall.[1] The slow float phases give the player time to steer in the air and land where they intend.[1]

## Grace windows

### Coyote time

Coyote time is named after the cartoon character Wile E. Coyote, who keeps running in the air after leaving a cliff.[3] In Celeste the player can still jump for a short time after leaving a ledge.[2] In Psychonauts 2 the window is 0.2 seconds, and for 0.15 seconds of it gravity is only a quarter of normal, so that a late jump starts from about the same height as one made on time.[1] Kelly-Sneed noted that the window can start actions other than a jump.[1]

### Jump buffering

Jump buffering handles the opposite mistake. If the player presses jump shortly before landing and holds the button, Celeste makes the character jump on the exact frame it lands.[2]

### Corner correction and other help

Thorson listed ten such rules for Celeste. When the character's head hits the corner of a block during a jump, the game moves her sideways around it, and a sideways dash that clips a ledge pops her up onto it.[2] A wall jump works from 2 pixels away from the wall, a quarter of a tile at the game's resolution of 320 by 180.[2] A jump from a moving platform adds the platform's momentum, and the boost is still given for a few frames after the platform stops.[2] GameSpot's report on Thorson's list described the same rules as ways in which the game quietly helps players.[3]

## Physics-based characters

Some games move the character with a physics engine instead of setting its position directly. Roel Ezendam of RageSquid explained in 2015 that in Action Henk a jump adds force rather than setting a velocity, so a designer tunes the jump height by adjusting the force.[4] Half of the jump force is applied when the button is pressed and the other half over the next 0.2 seconds, so holding the button gives a higher jump and an early release a short hop.[4] Because a jump adds to the speed that the character already has, the game reduces the jump force when the upward speed is high, using a quadratic falloff, but not fully, so jumps from ramps stay higher.[4] The jump direction is halfway between straight up and the slope of the ground, which gives extra forward speed when jumping off a downhill slope.[4]

## See also

- [[Climbing in games|Background/Climbing in games]]
- [[Character controllers|Background/Character controllers]]
- [[Launching a character|Background/Launching a character]]
- [[Momentum in player movement|Background/Momentum in player movement]]
- [[Responsiveness of game controls|Background/Responsiveness of game controls]]

## References

1. Kelly-Sneed, Devin (April 23, 2024). ["Behind the Code: Designing Raz's Jump"](https://www.doublefine.com/news/devin-article-raz-jump). *Double Fine Productions*. Retrieved December 13, 2026.
2. Thorson, Maddy. ["Celeste & Forgiveness"](https://maddymakesgames.com/articles/celeste_and_forgiveness/). *Maddy Makes Games*. Retrieved December 13, 2026.
3. O'Connor, James (March 15, 2020). ["Celeste Dev Explains How They Made Their Game Feel"](https://www.gamespot.com/articles/celeste-dev-explains-how-they-made-their-game-feel/1100-6474775/). *GameSpot*. Retrieved December 13, 2026.
4. Ezendam, Roel (June 19, 2015). ["Game Design Deep Dive: Action Henk's jump physics"](https://www.gamedeveloper.com/design/game-design-deep-dive-i-action-henk-s-i-jump-physics). *Game Developer*. Retrieved December 13, 2026.
