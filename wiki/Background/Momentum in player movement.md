# Momentum in player movement

---

In video games, **momentum in player movement** means that the speed a character already has carries over into the next moment, so that slopes, jumps and well-timed moves can build it up. It is a choice of the designer. A character can just as well take its speed from the stick alone, and then a hill or a jump changes nothing.

Some of the best-known systems grew out of accidents. Players of *Quake* found that jumping at an angle beat the speed limit, and players of *Tribes* learned to slide down hills without friction. The makers kept both. Other games built momentum in from the start, with a separate rule for how each kind of ground speeds up, slows down or lets go of the player.

**Contents**

- 1 Speed limits and friction
- 2 Speed in the air
  - 2.1 Strafe jumping
  - 2.2 Limits in later games
- 3 Slopes
  - 3.1 Slopes that change nothing
  - 3.2 Slopes in Super Mario 64
  - 3.3 Slopes in Overgrowth
  - 3.4 Skiing in Tribes
- 4 Chains of moves
- 5 Losing control on purpose
- 6 See also
- 7 References

## Speed limits and friction

A character who walks on the ground usually feels two rules in each step. Friction takes away a part of its speed, and an acceleration adds speed in the direction of the input, up to a limit. In the Source engine of Valve, whose code for movement is public, the usual friction is 4 and the usual acceleration is 10, with a top speed of 320 units per second.[1][2] Friction acts as if the character moved at 100 units per second or more, so that a slow character comes to a full stop and does not creep.[1]

The original *Quake* (1996) doubles the friction when the ground ahead falls away, so that the player does not slip over an edge by accident.[3]

Yoann Pignole advised in 2014 that half a second to stop from full speed is nearly always too long. He also suggested a stronger acceleration when the player pushes against the motion, so that a turn does not feel slow.[4]

## Speed in the air

### Strafe jumping

In the air there is no friction. *Quake* lets the player steer there with a small limit: input can add speed only until the speed in that direction is 30 units per second.[3] The limit looks only at the part of the motion that goes in the direction of the input. A player who pushes sideways to the flight always has almost no speed in that direction, so a little more is added each time, and the total can grow.[3]

Players found that a jump with the right turn of the mouse makes them faster and faster. id Software treated it as a bug and chose to leave it in.[5] A study from Carnegie Mellon's ETC Press says of the related technique in *Quake III Arena* (1999) that it reaches up to twice the normal speed. The community of players chose to keep the fault, and later designers took it over as a mechanic of its own.[6] The mod Challenge ProMode Arena added more control in the air, and offshoots such as Defrag turned jumping into an art of its own.[5]

### Limits in later games

The Source engine has the same rule for the air, also with an acceleration of 10.[1][2] *Team Fortress 2* puts a limit on repeated jumps: a player who jumps at more than 1.2 times the top speed is slowed to that speed.[7]

*Titanfall* (2014) inherited steering in the air from the Source engine. Its players use it together with jumps and slides to reach the highest speeds.[8]

## Slopes

### Slopes that change nothing

In the Source engine a player keeps the horizontal speed on a slope and is held on the ground on the way down. Ground counts as floor when it is no steeper than about 45 degrees.[1] A hill then costs no time and gives none.

### Slopes in Super Mario 64

Volunteers have turned the program of *Super Mario 64* (1996) back into readable code, which shows its rules. Mario runs at up to 32 units a frame and gains about 1 unit a frame at the start, so he needs more than a second to reach full speed. Each kind of ground has its own class. On ordinary ground he slides when it is steeper than 38 degrees, on slippery ground from 20 degrees and on very slippery ground from 10 degrees. In a slide his speed can reach 100 units a frame, and the ground takes 2 to 8 percent of it in each frame, less when the player pushes along with the slide.[9][10]

His speed also goes into his jumps: a normal jump starts faster by a quarter of the speed of the run.[10]

### Slopes in Overgrowth

*Overgrowth* (2017) changes the top speed with the slope: the more the path climbs, the lower it gets, and it rises on the way down. The rabbit runs at 8 meters per second (18 mph) on the flat and never at more than 12 (27 mph). When it is faster than the ground allows, the limit sinks by only 2 percent a frame, so that speed from a hill lasts for a while on the flat. Computer-controlled characters feel the slopes less than the player does.[11]

### Skiing in Tribes

David Moore, a programmer at Dynamix, found a fault in the physics of the shooter that became *Starsiege: Tribes* (1998). A player who tapped the jump key on the way down a hill slid along it and gained speed. Scott Youngblood, who worked on the design and was a skier himself, told the team not to fix it, because it would change how he makes maps. The maps then grew around open hills.[12] Richard Cobbett of *PC Gamer* remembered it as the great secret of the game, with which a team could reach the enemy base before it was ready. Later games of the series built skiing in and taught it.[13]

## Chains of moves

In *Titanfall*, a run along a wall makes the player faster, a jump off the wall adds more, and a slide gives a short push at its start. In a chain they reach 30 miles per hour (48 km/h), more than twice the speed of a sprint. The boost was added for a reason: when running on walls worked but gave no gain, people who tried the game stayed on the ground.[8]

*Super Mario 64* rewards timing in the same way. The second and third jump in a row start faster than the first, and the long jump multiplies the speed of the run by 1.5, up to a limit.[10] Hirokazu Yasuhara, who designed levels for *Sonic the Hedgehog* (1991), recalled that the first engine scrolled very fast, but that simply running fast did not make a good game. The team had to find a game that suited the speed.[14]

## Losing control on purpose

*Team Fortress 2* has a state called lost footing. A player in it can move faster than the normal top speed on the ground, and friction falls to a tenth, until the speed drops below 50 units per second.[7] In *Overgrowth* a rabbit that hits something hard becomes a ragdoll and keeps its motion. When the player asks for it and the ground is flat enough, it rolls out of the fall, and otherwise it flips.[11]

## See also

- [[Third-person character movement|Background/Third-person character movement]]
- [[Swinging and grappling in games|Background/Swinging and grappling in games]]
- [[Platformer controllers|Background/Platformer controllers]]
- [[Launching a character|Background/Launching a character]]
- [[Getting up after a fall|Background/Getting up after a fall]]

## References

1. Valve. ["gamemovement.cpp"](https://github.com/ValveSoftware/source-sdk-2013/blob/master/src/game/shared/gamemovement.cpp). *Source SDK 2013*. GitHub. Retrieved December 27, 2026.
2. Valve. ["movevars_shared.cpp"](https://github.com/ValveSoftware/source-sdk-2013/blob/master/src/game/shared/movevars_shared.cpp). *Source SDK 2013*. GitHub. Retrieved December 27, 2026.
3. id Software. ["sv_user.c"](https://github.com/id-Software/Quake/blob/master/WinQuake/sv_user.c). *Quake source code*. GitHub. Retrieved December 27, 2026.
4. Pignole, Yoann (January 3, 2014). ["Platformer controls: how to avoid limpness and rigidity feelings"](https://gamedeveloper.com/design/platformer-controls-how-to-avoid-limpness-and-rigidity-feelings). *Game Developer*. Retrieved December 27, 2026.
5. Petitte, Omri (August 31, 2017). ["The origins of Quake Champions' jumping styles"](https://www.pcgamer.com/quake-champions-movement-guide). *PC Gamer*. Retrieved December 27, 2026.
6. ["What is Strafe Jumping?"](https://press.etc.cmu.edu/node/2899). *ETC Press, Carnegie Mellon University*. Retrieved December 27, 2026.
7. Valve. ["tf_gamemovement.cpp"](https://github.com/ValveSoftware/source-sdk-2013/blob/master/src/game/shared/tf/tf_gamemovement.cpp). *Source SDK 2013*. GitHub. Retrieved December 27, 2026.
8. Wiltshire, Alex (March 9, 2017). ["Designer Interview: Getting Titanfall's controls just right"](https://www.gamedeveloper.com/design/designer-interview-getting-i-titanfall-i-s-controls-just-right). *Game Developer*. Retrieved December 27, 2026.
9. ["mario_actions_moving.c"](https://github.com/n64decomp/sm64/blob/master/src/game/mario_actions_moving.c). *Super Mario 64 decompilation*. GitHub. Retrieved December 27, 2026.
10. ["mario.c"](https://github.com/n64decomp/sm64/blob/master/src/game/mario.c). *Super Mario 64 decompilation*. GitHub. Retrieved December 27, 2026.
11. Wolfire Games (2022). ["aschar.as"](https://github.com/WolfireGames/overgrowth/blob/main/Data/Scripts/aschar.as). *Overgrowth source code*. GitHub. Retrieved December 27, 2026.
12. Lane, Rick (April 30, 2024). ["The history of Tribes, the fastest shooter in the west"](https://store.epicgames.com/news/the-history-of-tribes-the-fastest-shooter-in-the-west). *Epic Games Store*. Retrieved December 27, 2026.
13. Cobbett, Richard (September 9, 2018). ["Great moments in PC gaming: Learning to ski in Tribes"](https://www.pcgamer.com/great-moments-in-pc-gaming-learning-to-ski-in-tribes). *PC Gamer*. Retrieved December 27, 2026.
14. Sheffield, Brandon (August 25, 2008). ["Game Design Psychology: The Full Hirokazu Yasuhara Interview"](https://www.gamedeveloper.com/design/game-design-psychology-the-full-hirokazu-yasuhara-interview). *Game Developer*. Retrieved December 27, 2026.
