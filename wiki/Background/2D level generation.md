# 2D level generation

---

**2D level generation** is the procedural generation of the maps of two-dimensional games, such as the side-view levels of platformers and the top-down rooms of dungeon games. Common methods build a level from hand-made pieces placed by rules, as Spelunky does with its room templates, or from a model of what the player will do, as rhythm-based platformer generators do. Joris Dormans' mission and space grammars split a level into two structures: the order of tasks that the player must complete, and the physical layout that holds them.

Every method needs a way to keep levels fair, which in research usually means that the level can be finished at all. Generators enforce this with constraints taken from the player's movement, such as the longest gap that a jump can clear, or by choosing from many generated candidates with scoring functions.

**Contents**

- 1 Templates and chunks
  - 1.1 Spelunky
- 2 Rhythm-based generation
- 3 Missions and spaces
- 4 Playability and fairness
- 5 See also
- 6 References

## Templates and chunks

A constructive generator builds a level in one pass from rules and pieces, without testing many candidates. A chapter of the textbook Procedural Content Generation in Games, written by Noor Shaker, Antonios Liapis, Julian Togelius, Ricardo Lopes and Rafael Bidarra, describes several such methods for dungeons and platform levels.[1] One is the Probabilistic Multi-pass Generator by Ben Weber for Infinite Mario Bros. It makes six passes from left to right over the level, which is stored as a two-dimensional array of elements. The passes add terrain heights and gaps, background hills, fixed enemies such as pipes and cannons, moving enemies, floating blocks and coins, and their choices come from 14 kinds of events with weights set by hand.[1]

### Spelunky

The platformer Spelunky divides each level into a grid of four by four rooms, sixteen in all, with one room for the entrance and one for the exit and openings between neighboring rooms.[1] Some rooms are not connected to the rest, and the player can reach them only by blasting through walls with bombs, which are limited.[1] The layout of each room comes from a set of templates. A room has 80 tiles in eight rows of ten, and each tile of a template is marked as empty, wall, ladder or a slot for a random obstacle.[1]

The generator works in three phases. The first lays out the rooms from templates and fixes the entrance and exit; the second places obstacles, which are usually blocks of five by three tiles such as spikes or arrow traps; and the third places monsters in suitable spaces.[1] Some choices are limited by probability rules. A giant spider, for example, has a 20 percent chance to appear, and the chance drops to zero once one has appeared, so a level never has two.[1]

## Rhythm-based generation

Gillian Smith, Mike Treanor, Jim Whitehead and Michael Mateas of the University of California, Santa Cruz, presented a rhythm-based generator for 2D platformers in 2009. They defined rhythm as the timing that the player feels in their hands while playing, and aimed at games of dexterity such as Super Mario World and Sonic the Hedgehog, not at exploration games such as Spelunky.[2]

Their generator has two layers. The first creates a rhythm: a sequence of moves and jumps with start and end times, in which the length of a jump is how long the button is held and so sets the height of the jump. The designer chooses the beat (regular, random or swing), the length (5, 10, 15 or 20 seconds) and the density.[2] The second layer turns the rhythm into geometry with a grammar, which maps waiting and moving to terrain such as slopes, gaps, springs, enemies, crushers and moving platforms.[2] Each rhythm becomes a short section called a rhythm group, and a level is a row of rhythm groups joined by small platforms where the player can rest. Because rhythm and geometry are separate, different geometry can share the same feel.[2]

The generator makes about 1,000 candidate levels and scores them with two critics. The line distance critic measures how far the platforms lie from a path that the designer draws, and the component style critic uses a chi-squared test to check whether the frequencies of the parts match the frequencies that the designer asked for. A weighted average of the two scores picks the best level, and the authors note that the two critics often disagree.[2]

## Missions and spaces

Joris Dormans of the Amsterdam University of Applied Sciences presented a way to generate levels for action-adventure games in 2010. He argued that such a level has two structures. The space is the geometric layout, which can be reduced to a network of rooms and the connections between them. The mission is the order of tasks that the player must complete to finish the level, drawn as a directed graph.[3] The two are related but separate: one mission can fit many spaces, and a linear mission can sit in a non-linear space, while a non-linear mission in a linear space forces the player to backtrack a great deal.[3]

Dormans generated missions with graph grammars, which rewrite nodes and edges instead of strings, and spaces with shape grammars, which rewrite walls, open space and connections.[3] To join them, each rule of the space grammar is tied to a symbol of the mission grammar, so the mission becomes a list of building instructions. The generator takes the next mission symbol, picks a matching rule by weight, chooses a place by a fitness value and records which mission symbol each part came from.[3] A tight coupling in the mission, such as a key and the lock that it opens, forces the key to be placed behind the obstacles that come before that lock. One rule of his example grammar nests these structures: an obstacle becomes a key, an obstacle, a lock and another obstacle.[3] Dormans used the Forest Temple of The Legend of Zelda: Twilight Princess as his example, and noted that the results depend on grammars written by experts with a clear view of the finished game.[3]

## Playability and fairness

In generators for Infinite Mario Bros, playability means a path from the start to the end, and constraints ensure it: a gap is never wider than the player can jump, and a pipe is never taller than the player can pass.[1] Smith and her colleagues build the same kind of limit into a physics model of the player. It holds the character's size and speed, the heights and air times of short, medium and long jumps, and the slopes that the character can climb, and both layers of the generator use it.[2] Final passes tie platforms to a common ground level, so that the player does not fall by accident, and put coins on long flat platforms and at the tops of jumps over gaps.[2]

Dungeon methods have their own ways to stay connected. Binary space partitioning places rooms that cannot overlap and joins sibling rooms with corridors, so the whole dungeon is connected, and a cave made by cellular automata drills a tunnel wherever two neighboring areas are not joined.[1] Generators that dig with simulated agents can leave dead ends or large empty areas, and their parameters are hard to predict without trial and error.[1]

## See also

- [[Wave function collapse|Background/Wave function collapse]]
- [[Platformer controllers|Background/Platformer controllers]]
- [[Seeded randomness|Background/Seeded randomness]]
- [[Pathfinding and steering|Background/Pathfinding and steering]]
- [[Generated puzzles|Background/Generated puzzles]]
- [[Machine learning for game levels|Background/Machine learning for game levels]]

## References

1. Shaker, N.; Liapis, A.; Togelius, J.; et al. (2016). ["Constructive generation methods for dungeons and levels"](https://doi.org/10.1007/978-3-319-42716-4_3). *Procedural Content Generation in Games*. Springer. pp. 31–55. doi:10.1007/978-3-319-42716-4_3.
2. Smith, G.; Treanor, M.; Whitehead, J.; et al. (2009). ["Rhythm-Based Level Generation for 2D Platformers"](https://expressiveintelligence.github.io/papers/smith-fdg-09.pdf). *Proceedings of the 4th International Conference on Foundations of Digital Games (FDG '09)*. Retrieved December 15, 2026.
3. Dormans, Joris (2010). ["Adventures in Level Design: Generating Missions and Spaces for Action Adventure Games"](https://www.pcgworkshop.com/archive/dormans2010adventures.pdf). *Proceedings of the 2010 Workshop on Procedural Content Generation in Games (PCGames 2010)*. Retrieved December 15, 2026.
