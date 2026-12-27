# Seeded variety that stays good

---

**Seeded variety that stays good** is the design problem, in procedural generation, of turning a random seed into planets, creatures or items that differ from each other in ways that a player notices and that still look right and work. Pure randomness gives mostly broken or ugly results, so generators limit their choices with rules, start from shapes that artists made, and give each option a weight that sets how often it appears. No Man's Sky builds its creatures from artists' templates and its planets from rules about stars and water, and the Borderlands games choose loot from pools whose rarer tiers are rarer by fixed odds.

Researchers measure whether the variety means anything by the expressive range of a generator: the spread of its output over measures that a player would feel, such as how hard or how linear a level is. Developers report that past a certain size the count of possible results stops mattering, and that variety comes instead from differences that change how the result plays.

**Contents**

- 1 Rules instead of randomness
- 2 Templates and parts
- 3 Weights and rarity
- 4 Measuring variety
- 5 See also
- 6 References

## Rules instead of randomness

Hello Games first tried fully random generation for the planets of No Man's Sky. According to a 2014 report by Simon Parkin in MIT Technology Review, only about 1 percent of the results looked natural, and some could not be played.[1] The team then added simple rules. One makes moisture likely at certain distances from a sun, and that choice then decides the rivers, lakes, erosion and weather; the color of the water and the look of the sky follow from the liquid, and the light depends on the type of star.[1] Sean Murray of Hello Games described the change as a move from a state in which everything was random and messy to one that was procedural and emergent, and said the results were still chaotic in the mathematical sense.[1]

Every player gets the same universe. Murray told Kotaku in 2014 that the planets are not stored on the disc or in the cloud, and that the content is always generated in the same way.[2] A grammar describes how the game builds a ship, from a core structure through a middle section to wings, with symmetry.[2]

## Templates and parts

The creatures of No Man's Sky start from templates that artists make. Art director Grant Duncan told Game Informer that the team modeled creatures on Earth animals, whose skeletons are fairly similar across species, and Hello Games calls these base shapes blueprints.[3] One shark-like template could give animals with different fins, colors and textures.[3] Murray described the same idea to Kotaku: the engine takes a skeleton and builds muscle and other variation on top of it, so that one cat model made by an artist can become a lion, a tiger or a panther.[2] An animation system adjusts the motion to the creature's size, so a large animal gets a heavier gait from a shared animation instead of a rig made by hand for each species.[3]

Duncan also described tags that tie a creature's look to its behavior, so that a creature that looks aggressive is likely to be hostile. The rule can be broken on purpose, and a creature that looks soft and fluffy can be very aggressive.[3] In 2016 a programmer who studied the game's files reported that its models are built by combining many parts, each with a set chance to appear, and that textures and color palettes are combined in a similar way, guided by description files. Two creatures with the same geometry can end up with completely different colors, marks and shapes.[4]

## Weights and rarity

A weighted choice gives each option a number of chances in proportion to how often it should appear. Paul Hellquist, creative and design director of Borderlands 2, compared it to a raffle in which the weights are tickets.[5] When an enemy in that game drops an item, the type of item is chosen from weights that total 207: weapons 100, shields 45, grenade mods 30, class mods 22 and relics 10.[5] Rarity follows fixed odds. A common item has an 89.92 percent chance, an uncommon one 8.99 percent, a rare one 0.89 percent, a very rare one 0.09 percent and a legendary item 0.009 percent, about one in 10,000.[5] Each manufacturer of a weapon type has an equal weight, each roll is independent of the ones before it, and the game has no lucky or unlucky streaks.[5]

Rules also decide when options become possible. A pool can require a minimum game stage, so weapons do not drop before level 2, and the types of weapon arrive in turn, with rocket launchers last at game stage 10. Hellquist wrote that this pacing gives players time to understand each new type.[5]

The count of possible results grows quickly when parts combine. The first Borderlands had about 17.75 million generated guns, and Borderlands 3 advertised about one billion.[6] Jimmy Barnett, lead 3D weapons artist, said that the team reached a point where the size of the number did not matter, because no player could ever see them all, so it worked on depth and variety instead.[6] Each manufacturer has its own way of handling, such as the time to aim and the recoil, and rarer guns get more parts, which is where most of the visible variety comes from.[6]

## Measuring variety

Gillian Smith and Jim Whitehead of the University of California, Santa Cruz, proposed in 2010 that a generator be judged by its expressive range, the range of styles and variety that it can produce, rather than by how many results it makes or how fast, since many nearly identical levels add little.[7] For their platformer generator Launchpad, they scored each level on linearity, how far its platforms stray from a straight line, and leniency, how forgiving its parts are, and plotted 10,000 levels as a two-dimensional histogram. Peaks show the content that the generator makes most often, and empty regions show what it never makes.[7]

The plots showed biases that the authors said they would not otherwise have noticed. The generator leaned toward linear levels, and they traced the lean to a rule, added late, that made repeating a part more likely.[7] Changing the parameters moved the spread: the choice of geometry changed leniency the most, and filtering levels by one of the two scoring functions left mostly highly linear levels.[7]

## See also

- [[Seeded randomness|Background/Seeded randomness]]
- [[Wave function collapse|Background/Wave function collapse]]
- [[2D level generation|Background/2D level generation]]
- [[Gaits for a body with missing limbs|Background/Gaits for a body with missing limbs]]
- [[Procedural plants|Background/Procedural plants]]
- [[Layered world generation|Background/Layered world generation]]
- [[Checking generated worlds|Background/Checking generated worlds]]
- [[Curiosity and exploration in games|Background/Curiosity and exploration in games]]
- [[Measuring generated music|Background/Measuring generated music]]
- [[Measuring variety|Background/Measuring variety]]

## References

1. Parkin, Simon (July 22, 2014). ["No Man's Sky: A Vast Game Crafted by Algorithms"](https://www.technologyreview.com/2014/07/22/12940/no-mans-sky-a-vast-game-crafted-by-algorithms/). *MIT Technology Review*. Retrieved December 15, 2026.
2. Amini, Tina (June 18, 2014). ["How A Seemingly Impossible Game Is Possible"](https://kotaku.com/how-a-seemingly-impossible-game-is-possible-1592820595). *Kotaku*. Retrieved December 15, 2026.
3. Cork, Jeff (December 24, 2014). ["A Look At No Man's Sky's Creature Features"](https://www.gameinformer.com/b/features/archive/2014/12/24/a-look-at-no-mans-skys-creature-features.aspx). *Game Informer*. Retrieved December 15, 2026.
4. McAloon, Alissa (October 17, 2016). ["What the code of No Man's Sky says about procedural generation"](https://www.gamedeveloper.com/programming/what-the-code-of-i-no-man-s-sky-i-says-about-procedural-generation). *Game Developer*. Retrieved December 15, 2026.
5. Hellquist, Paul. ["Inside the Box: The Borderlands 2 Loot System"](https://www.gearboxsoftware.com/?p=10260). *Gearbox Software*. Retrieved December 15, 2026.
6. Burke, Chris (August 25, 2022). ["Does Borderlands 3 have too many guns? 'We definitely reached a threshold where it doesn't matter how big the number is'"](https://www.gamesradar.com/does-borderlands-3-have-too-many-guns-we-definitely-reached-a-threshold-where-it-doesnt-matter-how-big-the-number-is). *GamesRadar+*. Retrieved December 15, 2026.
7. Smith, G.; Whitehead, J. (2010). ["Analyzing the Expressive Range of a Level Generator"](https://www.pcgworkshop.com/archive/smith2010analyzing.pdf). *Proceedings of the 2010 Workshop on Procedural Content Generation in Games (PCGames 2010)*. Retrieved December 15, 2026.
