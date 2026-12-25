# Checking generated worlds

---

In game development, **checking generated worlds** means testing the output of a procedural generator with a program instead of by eye. A generator can make more worlds than anyone can visit, and a fault may show in only one seed of a hundred. Rules that every world must keep are therefore written as tests and run over many seeds.

Four kinds of check cover different faults. Property tests look for broken rules in random cases. Stored results show that a change moved something that it was not meant to move. Statistics over many worlds show whether they are varied enough. Players controlled by a program find places where a character gets stuck or falls through the ground.

**Contents**

- 1 Properties over random cases
- 2 Measures taken from nature
- 3 Stored results
- 4 Statistics over many worlds
- 5 Automatic players
- 6 Rejecting a world
- 7 See also
- 8 References

## Properties over random cases

QuickCheck, a tool for the Haskell language that Koen Claessen and John Hughes presented in 2000, made this style of testing well known. The programmer writes a property that must hold for every input, and the tool tries it on 100 random inputs by default.[1] The authors found that random testing competes surprisingly well with systematic methods.[1] They warn that the inputs matter. Random tests work best when they are spread in the same way as the real data.[1]

## Measures taken from nature

Generators that imitate nature can be measured against it. Axel Paris and others compared their generated cave networks with 34 surveyed real caves. The measures described the shape of the network, such as the average length of the shortest paths and the spread of the directions of its passages.[2]

Charline Grenier and others tested terrains by how well water drains from them. A program cuts through every barrier that stops the water, and the amount of rock that it has to remove is the score.[3] Fractal noise scored 7.4 on one of their terrains, and an erosion simulation 2.[3] The same number can be computed for any seed without a picture.

## Stored results

A second kind of test compares the output with a copy from an earlier run. The documentation of Insta, a library for Rust, calls the copies snapshots and recommends them where the reference values are very large or change often.[4] When a test fails, the new value is written beside the old one, and the developer looks at the difference and accepts or rejects it.[4]

Where the output is large, a hash can stand for it, a single number computed from all of the values. Erin Catto's physics engine Box2D is tested in this way. Its automatic tests run a scene on several platforms and compare the number of steps until everything rests and a hash of all positions with the expected values.[5] Such a test needs a program that gives the same bits on each run and each computer (see [[Floating-point determinism|Background/Floating-point determinism]]).

## Statistics over many worlds

Gillian Smith and Jim Whitehead proposed in 2010 to score each result of a generator on a few measures and to plot thousands of results, which shows what it makes often and what it never makes.[6] The method is described in [[Seeded variety that stays good|Background/Seeded variety that stays good]].

## Automatic players

Cong Lu, Raluca Georgescu and Johan Verwey of Microsoft Research described a method for large three-dimensional maps based on Go-Explore, an algorithm that stores the places it has reached and continues from promising ones.[7] It covered a world of 1.5 by 1.5 kilometers (0.9 by 0.9 mi) in ten hours on one machine. It finds faults such as a player who falls through the floor or is stuck in a wall.[7]

## Rejecting a world

A check can also run inside the generator. Dwarf Fortress rejects a world at two points, when its terrain cannot be repaired and when its biomes miss the ranges in the settings, and then tries again.[8] A last check confirms that the finished world has not drifted too far from the settings of the player.[8]

## See also

- [[Automated testing of 3D games|Background/Automated testing of 3D games]]
- [[Layered world generation|Background/Layered world generation]]
- [[Deterministic replays|Background/Deterministic replays]]
- [[Seeded randomness|Background/Seeded randomness]]

## References

1. Claessen, Koen; Hughes, John (2000). ["QuickCheck: A Lightweight Tool for Random Testing of Haskell Programs"](https://www.cs.tufts.edu/comp/150FP/archive/john-hughes/quick.pdf). *ICFP '00*. Montreal: ACM.
2. Paris, A.; Guérin, E.; Peytavie, A.; et al. (2021). ["Synthesizing Geologically Coherent Cave Networks"](https://diglib.eg.org/handle/10.1111/cgf14420). *Computer Graphics Forum*. 40 (7): 277–287. doi:10.1111/cgf.14420.
3. Grenier, C.; Guérin, É.; Galin, É.; et al. (2024). ["Real-time Terrain Enhancement with Controlled Procedural Patterns"](https://diglib.eg.org/bitstream/handle/10.1111/cgf14992/v43i1_05_cgf14992.pdf). *Computer Graphics Forum*. 43 (1): e14992. doi:10.1111/cgf.14992.
4. ["insta 1.47.2"](https://docs.rs/crate/insta/1.47.2/source/src/lib.rs). *Docs.rs*. Retrieved December 26, 2026.
5. Catto, Erin (August 27, 2024). ["Determinism"](https://box2d.org/posts/2024/08/determinism/). *Box2D*. Retrieved December 26, 2026.
6. Smith, G.; Whitehead, J. (2010). ["Analyzing the Expressive Range of a Level Generator"](https://www.pcgworkshop.com/archive/smith2010analyzing.pdf). *Proceedings of the 2010 Workshop on Procedural Content Generation in Games (PCGames 2010)*.
7. Lu, Cong; Georgescu, Raluca; Verwey, Johan. ["Go-Explore Complex 3D Game Environments for Automated Reachability Testing"](https://microsoft.com/en-us/research/?p=936006). *IEEE Transactions on Games*. Microsoft Research.
8. Harris, John (June 3, 2019). ["Q&A: Dissecting the development of Dwarf Fortress with creator Tarn Adams"](https://www.gamedeveloper.com/design/q-a-dissecting-the-development-of-i-dwarf-fortress-i-with-creator-tarn-adams). *Game Developer*. Retrieved December 26, 2026.

*Categories: Software testing | Procedural generation | Game development*
