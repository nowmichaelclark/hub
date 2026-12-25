# Fairness in physics games

---

**Fairness in physics games** is the problem of making games built on chaotic physics, such as QWOP, Happy Wheels, Getting Over It, Fall Guys and Totally Accurate Battle Simulator, feel fair or at least fun when the simulation produces results that players cannot fully predict. These games often make failure part of the joke, so that a fall or a crash is funny instead of only frustrating. Others keep the player's control exact and put the difficulty in mastering it, or limit how much chaos a level allows. Repeatable physics, in which the same input gives the same result, is a further tool, but game engines guarantee it only under narrow conditions.

**Contents**

- 1 Failure as comedy
- 2 Exact controls and real losses
- 3 Chaos among many players
- 4 Silly armies
- 5 Repeatable physics
- 6 See also
- 7 References

## Failure as comedy

In QWOP, a browser game that Bennett Foddy made in 2008, the player controls a sprinter's thighs and calves separately with the Q, W, O and P keys.[1] Steven Strom of PC Gamer wrote that the game showed that a game could have bad controls on purpose, and that it was followed by a generation of "failure games" such as Surgeon Simulator and Foddy's own Getting Over It.[1] Foddy told The A.V. Club that he first wanted to make a serious running game, but that after a couple of hours "it seemed better to follow the slapstick of it than try to get it under control and make it a real thing."[2] After each failed run, the game shows the distance with the words "Everyone is a winner".[2]

Jim Bonacci, the creator of Happy Wheels, told Vice in 2010 that he took his inspiration from side-scrolling ragdoll physics games, but disliked those in which the rider would fall off and bounce around harmlessly.[3] Because players spend much of the game dying, he wanted to show each death in as much detail as the rest of the game, and he said that players who do not see the humor in it may not enjoy it.[3] He also said that he feels let down when a game does not do what he expects after he acts.[3]

## Exact controls and real losses

Getting Over It with Bennett Foddy takes the opposite approach to QWOP. The player climbs a mountain as a man in a cauldron who moves only by pushing and pulling with a hammer.[4] Foddy told the game scholar Jesper Juul that both games may look easier than they are, but that in QWOP the player presses a button hoping for one thing and something unexpected happens, while in Getting Over It "the character is doing exactly what you're asking him to do at all times."[5]

The mountain is one continuous world, so a fall can send the player back down through ground that they already climbed.[4] Foddy told Game Developer that this loss matters more than a restart, and that the risk of having to climb again adds a sense of importance to a game that otherwise has no story or characters to give it stakes.[4] In a Google Design interview he said that he wanted to explore frustration, which he thought might be "richer and more interesting than people have given it credit for".[6]

## Chaos among many players

Fall Guys: Ultimate Knockout puts dozens of clumsy characters on obstacle courses at once. Joe Walsh, its lead designer at Mediatonic, told GamesRadar+ that it was important for the environment to feel physical, and that "the joy of Fall Guys comes from not knowing what you're gonna be doing next."[7] Senior level designer Megan Ralph said that playtests with 100 players were too chaotic, so the team capped a round at 60.[7] Players cannot kill each other, although they can push someone into an obstacle and cause them to be knocked out.[7]

## Silly armies

In Totally Accurate Battle Simulator, made by Landfall Games, the player places units instead of controlling them, and their behavior comes from several systems working together.[8] The units are active ragdolls: their walk comes from torque on the legs that follows animation curves, and a balance script adds force to the legs and feet to keep them under the body.[8] Petter Henriksson of Landfall told Game Developer that because the game is not serious, the studio does not have to balance its weapons carefully and can add many of them, and the team treats the units' clumsy movement as part of the game's charm.[8]

## Repeatable physics

A physics game feels fairer when the same action gives the same result. Unity's support article on its 2D physics says that the Box2D engine it uses has no random elements, but that results across machines are unreliable because compilers and processors handle floating-point math differently.[9] It states that the only true way to get a deterministic simulation is to reload the same scene on the same machine.[9] Unity advises running the physics step from the game's own code at a fixed time step, because otherwise its timing is tied to the frame rate and can vary between runs, and notes that the order in which objects were added also changes the results.[9]

## See also

- [[Active ragdolls|Background/Active ragdolls]]
- [[Floating-point determinism|Background/Floating-point determinism]]
- [[Seeded randomness|Background/Seeded randomness]]
- [[Game feel and juice|Background/Game feel and juice]]
- [[Telegraphing hazards|Background/Telegraphing hazards]]
- [[Failure and respawning in games|Background/Failure and respawning in games]]
- [[Getting up after a fall|Background/Getting up after a fall]]
- [[Obstacle courses in games|Background/Obstacle courses in games]]
- [[Difficulty and flow in games|Background/Difficulty and flow in games]]

## References

1. Strom, Steven (April 25, 2018). ["QWOP was proof that games can be slapstick comedy"](https://www.pcgamer.com/uk/qwop-was-proof-that-games-can-be-slapstick-comedy). *PC Gamer*. Retrieved December 15, 2026.
2. Purdom, Clayton (May 30, 2018). ["QWOP turned failure into comedy and found viral immortality"](https://www.avclub.com/qwop-turned-failure-into-comedy-and-found-viral-immorta-1826394272). *The A.V. Club*. Retrieved December 15, 2026.
3. Holmes, Kevin (October 28, 2010). ["Severed Limbs and Slam-Dunked Toddlers: An Interview With The Creator of 'Happy Wheels'"](https://www.vice.com/en/article/severed-limbs-and-slam-dunked-toddlers-an-interview-with-the-creator-of-happy-wheels). *Vice*. Retrieved December 15, 2026.
4. Wiltshire, Alex (January 5, 2018). ["Designer Interview: The aesthetics of frustration in Getting Over It"](https://gamedeveloper.com/design/designer-interview-the-aesthetics-of-frustration-in-i-getting-over-it-i-). *Game Developer*. Retrieved December 15, 2026.
5. Juul, Jesper (March 22, 2018). ["Interview with Bennett Foddy"](https://jesperjuul.net/handmadepixels/interviews/foddy.html). *Handmade Pixels*. Retrieved December 15, 2026.
6. Spradlin, Liam. ["Design Notes, Episode 7: Game designer Bennett Foddy on 'Getting Over It' and the expressive power of frustration"](https://design.google/library/bennett-foddy-getting-over-it-interview). *Google Design*. Retrieved December 15, 2026.
7. Avard, Alex (August 4, 2020). ["Royale rumble: How Mediatonic created 'the perfect blend of chaos and skill' in Fall Guys: Ultimate Knockout"](https://www.gamesradar.com/fall-guys-interview). *GamesRadar+*. Retrieved December 15, 2026.
8. Yarwood, Jack (October 15, 2018). ["How Landfall Games finds the fun in physics engines"](https://gamedeveloper.com/design/how-landfall-games-finds-the-fun-in-physics-engines). *Game Developer*. Retrieved December 15, 2026.
9. ["Is 2D physics in Unity deterministic?"](https://support.unity.com/hc/en-us/articles/360015178512-Determinism-with-2D-Physics). *Unity Support*. Unity Technologies. Retrieved December 15, 2026.
