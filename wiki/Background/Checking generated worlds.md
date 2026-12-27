# Checking generated worlds

---

In game development, **checking generated worlds** means testing the output of a procedural generator with a program instead of by eye. Rules that every world must keep can be written as tests and run over many seeds, the starting numbers of the generator.

Several kinds of check exist. Property tests look for broken rules in random cases. Measures taken from nature compare a generated landscape with a real one or with the flow of water. Stored results show whether the output has changed since an earlier run. Statistics over many worlds show what a generator makes often and what it leaves out. Players controlled by a program find places where a character gets stuck or falls through the ground.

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

QuickCheck is a tool for the Haskell language that Koen Claessen and John Hughes presented in 2000. The programmer writes a property that must hold for every input, and the tool tries it on 100 random inputs, a number that can be changed.[1] The authors wrote, with reference to an earlier survey, that random testing holds up surprisingly well against systematic methods. They added that it works best when the test inputs are spread in the same way as the real data.[1]

## Measures taken from nature

Generators that imitate nature can be measured against it. Axel Paris and others compared their generated cave networks with 34 surveyed real caves. The measures described the shape of the networks, such as the average length of the shortest paths and the spread of the directions of its passages.[2]

Charline Grenier and others tested terrains by how well water drains from them. A program cuts through every barrier that stops the water, and the amount of rock that it has to remove is the score.[3] Fractal noise scored 7.4 on one of their terrains, an erosion simulation 2, and their own method 2.1. On the two others their method lay between the simulation and the noise. A lower score means that less rock stood in the way of the water.[3]

## Stored results

A second kind of test compares the output with a copy from an earlier run. The documentation of Insta, a library for Rust, calls the copies snapshots and recommends them where the reference values are very large or change often.[4] When a test fails, the new value is written beside the old one, and the developer looks at the difference and accepts or rejects it.[4]

A test can also compare a hash, a single number computed from many values. Erin Catto's physics engine Box2D is tested in this way. A scene runs until every body has come to rest, and the number of steps and a hash of the positions and rotations of all bodies must match the expected values. Catto tests the engine on x64 and ARM processors with three compilers.[5] The property that is tested, equal results on different computers, is described in [[Floating-point determinism|Background/Floating-point determinism]].

## Statistics over many worlds

Gillian Smith and Jim Whitehead proposed in 2010 to score each result of a generator on a few measures and to plot many results together. Their own plots used 10,000 levels of a two-dimensional platform game. The plots show peaks, which are kinds of content that the generator makes often, and holes that it leaves empty.[6] The method is described in [[Seeded variety that stays good|Background/Seeded variety that stays good]].

## Automatic players

Cong Lu, Raluca Georgescu and Johan Verwey described a method for large three-dimensional maps based on Go-Explore, an algorithm that saves places across the map and explores further from promising ones.[7] It is aimed at reachability faults, and the authors give a player who falls through the floor or is stuck in a wall as examples of faults that reach finished games. They state that it can cover a world of 1.5 by 1.5 kilometers (0.9 by 0.9 mi) within ten hours on one machine.[7]

## Rejecting a world

A check can also run inside the generator. Tarn Adams, the creator of Dwarf Fortress, described how the game rejects some of its own worlds. It first adjusts heights that miss the settings, and it rejects the world and tries again if the terrain cannot be repaired. It also rejects a world whose biomes miss the ranges in the settings.[8] A last check makes sure that the world still agrees with the settings.[8]

## See also

- [[Automated testing of 3D games|Background/Automated testing of 3D games]]
- [[Property-based testing|Background/Property-based testing]]
- [[Layered world generation|Background/Layered world generation]]
- [[Deterministic replays|Background/Deterministic replays]]
- [[Seeded randomness|Background/Seeded randomness]]
- [[Parallel work in Git|Background/Parallel work in Git]]
- [[River network laws|Background/River network laws]]
- [[Persistent homology|Background/Persistent homology]]
- [[Measuring variety|Background/Measuring variety]]
- [[Paths and trails on terrain|Background/Paths and trails on terrain]]
- [[Measuring terrain realism|Background/Measuring terrain realism]]

## References

1. Claessen, Koen; Hughes, John (2000). ["QuickCheck: A Lightweight Tool for Random Testing of Haskell Programs"](https://www.cs.tufts.edu/comp/150FP/archive/john-hughes/quick.pdf). *ICFP '00*. Montreal: ACM.
2. Paris, A.; Guérin, E.; Peytavie, A.; et al. (2021). ["Synthesizing Geologically Coherent Cave Networks"](https://diglib.eg.org/handle/10.1111/cgf14420). *Computer Graphics Forum*. 40 (7): 277–287. doi:10.1111/cgf.14420.
3. Grenier, C.; Guérin, É.; Galin, É.; et al. (2024). ["Real-time Terrain Enhancement with Controlled Procedural Patterns"](https://diglib.eg.org/bitstream/handle/10.1111/cgf14992/v43i1_05_cgf14992.pdf). *Computer Graphics Forum*. 43 (1): e14992. doi:10.1111/cgf.14992.
4. ["insta 1.47.2"](https://docs.rs/crate/insta/1.47.2/source/src/lib.rs). *Docs.rs*. Retrieved December 26, 2026.
5. Catto, Erin (August 27, 2024). ["Determinism"](https://box2d.org/posts/2024/08/determinism/). *Box2D*. Retrieved December 26, 2026.
6. Smith, G.; Whitehead, J. (2010). ["Analyzing the Expressive Range of a Level Generator"](https://www.pcgworkshop.com/archive/smith2010analyzing.pdf). *Proceedings of the 2010 Workshop on Procedural Content Generation in Games (PCGames 2010)*.
7. Lu, Cong; Georgescu, Raluca; Verwey, Johan. ["Go-Explore Complex 3D Game Environments for Automated Reachability Testing"](https://microsoft.com/en-us/research/?p=936006). *IEEE Transactions on Games*: 1–6. Microsoft Research. Retrieved December 26, 2026.
8. Harris, John (June 3, 2019). ["Q&A: Dissecting the development of Dwarf Fortress with creator Tarn Adams"](https://www.gamedeveloper.com/design/q-a-dissecting-the-development-of-i-dwarf-fortress-i-with-creator-tarn-adams). *Game Developer*. Retrieved December 26, 2026.

*Categories: Software testing | Procedural generation | Game development*
