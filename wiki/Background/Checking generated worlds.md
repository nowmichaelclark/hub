# Checking generated worlds

---

In game development, **checking generated worlds** means testing the output of a procedural generator with a program instead of by eye. A generator can make more worlds than anyone can visit, and a fault may show in only one seed of a hundred. Rules that every world must keep are therefore written as tests and run over many seeds.

Four kinds of check cover different faults. Property tests look for broken rules in random cases. Stored results show that a change moved something that it was not meant to move. Statistics over many worlds show whether they are varied enough. Players controlled by a program find places where a character gets stuck or falls through the ground.

**Contents**

- 1 Properties over random cases
- 2 Rules for a world
- 3 Limits and known faults
- 4 Stored results
- 5 Statistics over many worlds
- 6 Automatic players
- 7 Rejecting and repairing
- 8 See also
- 9 References

## Properties over random cases

QuickCheck, a tool for the Haskell language that Koen Claessen and John Hughes presented in 2000, made this style of testing well known. The programmer writes a property that must hold for every input, and the tool tries it on 100 random inputs by default.[1] The authors found that random testing competes surprisingly well with systematic methods.[1] They warn that the inputs matter. Random tests work best when they are spread in the same way as the real data.[1]

A world generator suits the method, because the seed is the whole input. A fault that appears for one seed can be repeated at will, and the seed is a complete report of it.

## Rules for a world

Useful rules are about the finished data and need no picture. Typical ones follow from the definition of the thing:

- A river never rises downstream, and a lake is level.
- The ground beside a body of water is not lower than its surface.
- Every edge of a closed mesh belongs to exactly two triangles.
- No separate part of a rock floats without touching the ground.
- A way that the plan calls open is open in the final shape.

The rules compare two sources that should agree. The strongest ones build the meshes with the same code as the game and test those, since a fault often lies between correct data and the surface that is drawn from it. Such faults are described in [[Cracks and seams in generated meshes|Background/Cracks and seams in generated meshes]].

A rule can also guard against its own mistakes. A count of the things that it looked at shows whether a run that found no fault looked at anything.

## Limits and known faults

A generator that already has faults cannot pass a strict test, and a test that always fails is soon ignored. One solution separates the limit of a rule from the gate of the test. The limit says what a fault is, and every fault over it goes into a report. The gate is the number of faults that the current version is known to have, with a small margin. The test fails only when a change makes things worse. Each repair then lowers the gate, so that the number cannot rise again.

## Stored results

A second kind of test compares the output with a copy from an earlier run. The documentation of Insta, a library for Rust, calls the copies snapshots and recommends them where the reference values are very large or change often.[2] When a test fails, the new value is written beside the old one, and the developer looks at the difference and accepts or rejects it.[2]

For a world, the stored value is usually a hash, one number computed from all the heights, positions and sizes. It tells that something changed but not what. A separate number for each part of the world, such as terrain, water and caves, narrows it down. The method needs a generator that gives the same bits on each run and each computer (see [[Floating-point determinism|Background/Floating-point determinism]]). The stored number must be changed on purpose whenever the world is meant to change, so it records a decision and does not judge the quality.

## Statistics over many worlds

Rules cannot show that all worlds look alike. Gillian Smith and Jim Whitehead proposed in 2010 to score each result of a generator on a few measures and to plot thousands of results, which shows what it makes often and what it never makes.[3] The method is described in [[Seeded variety that stays good|Background/Seeded variety that stays good]]. For terrain, the measures can be relief, the area of water, the number of caves or the height of the tallest fall.

The same table finds rare extremes. A list of the worst seed for each rule tells a developer where to look, which costs less than looking at random worlds.

## Automatic players

Some faults appear only when a body moves through the world. Cong Lu, Raluca Georgescu and Johan Verwey of Microsoft Research described a method for large three-dimensional maps based on Go-Explore, an algorithm that stores the places it has reached and continues from promising ones.[4] It covered a world of 1.5 by 1.5 kilometers (0.9 by 0.9 mi) in ten hours on one machine. It finds faults such as a player who falls through the floor or is stuck in a wall.[4]

A simpler player follows a planned route, for example from a cave mouth to the largest chamber, and reports where it stops making progress. A failure can mean a fault in the world or a weakness of the program that plays, and a person has to tell the two apart.

## Rejecting and repairing

A check can also run inside the generator. Dwarf Fortress rejects a world at two points, when its terrain cannot be repaired and when its biomes miss the ranges in the settings, and then tries again.[5] Rejection is simple, but its cost is hard to predict, and a rule that fails often makes loading slow. Repair changes the faulty part and keeps the rest. Building the required thing first, such as the main path of a level, avoids both.

## See also

- [[Automated testing of 3D games|Background/Automated testing of 3D games]]
- [[Layered world generation|Background/Layered world generation]]
- [[Deterministic replays|Background/Deterministic replays]]
- [[Seeded randomness|Background/Seeded randomness]]

## References

1. Claessen, Koen; Hughes, John (2000). ["QuickCheck: A Lightweight Tool for Random Testing of Haskell Programs"](https://www.cs.tufts.edu/comp/150FP/archive/john-hughes/quick.pdf). *ICFP '00*. Montreal: ACM.
2. ["insta 1.47.2"](https://docs.rs/crate/insta/1.47.2/source/src/lib.rs). *Docs.rs*. Retrieved December 26, 2026.
3. Smith, G.; Whitehead, J. (2010). ["Analyzing the Expressive Range of a Level Generator"](https://www.pcgworkshop.com/archive/smith2010analyzing.pdf). *Proceedings of the 2010 Workshop on Procedural Content Generation in Games (PCGames 2010)*.
4. Lu, Cong; Georgescu, Raluca; Verwey, Johan. ["Go-Explore Complex 3D Game Environments for Automated Reachability Testing"](https://microsoft.com/en-us/research/?p=936006). *IEEE Transactions on Games*. Microsoft Research.
5. Harris, John (June 3, 2019). ["Q&A: Dissecting the development of Dwarf Fortress with creator Tarn Adams"](https://www.gamedeveloper.com/design/q-a-dissecting-the-development-of-i-dwarf-fortress-i-with-creator-tarn-adams). *Game Developer*. Retrieved December 26, 2026.

*Categories: Software testing | Procedural generation | Game development*
