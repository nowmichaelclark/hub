# Layered world generation

---

In procedural generation, **layered world generation** builds a world in a fixed order of stages, where each stage reads the finished results of the stages before it. Height comes before rivers, rivers before plants, and light comes last. The order decides what can depend on what.

The method answers two needs. Things must fit each other, for example a cave entrance that opens above a stream, and the same seed must always give the same world, whatever part is generated first. Dwarf Fortress, Minecraft and frameworks for endless worlds all publish or document such an order.

**Contents**

- 1 Local rules and context
- 2 Order in known games
  - 2.1 Dwarf Fortress
  - 2.2 Minecraft
- 3 Layers in chunks
- 4 Effect distance
- 5 Planning from the top
- 6 See also
- 7 References

## Local rules and context

The simplest generator is a function of position. It needs no order and no memory, and any part of the world can be made alone. Its limit is that it knows nothing of its surroundings. Rune Skovbo Johansen, who wrote the LayerProcGen framework, notes that such a function cannot tell whether a cave reaches the surface or whether the top of a cliff can be reached.[1]

He calls the alternative contextual generation, in which neighboring areas affect each other.[2] It must keep two properties. The same chunk must always give the same result, in whatever order the chunks are made, and the results of neighboring chunks must join without a seam.[2]

## Order in known games

### Dwarf Fortress

Tarn Adams described the world generation of Dwarf Fortress in interviews of 2008 and 2019. Elevation, rainfall, temperature, drainage, volcanism and wildness are first filled in as fractal fields.[3] Biomes are not placed. They follow from the fields, so that heavy rain with poor drainage gives a swamp.[4] Temporary rivers then run down from the mountains and carve channels where they find no way to the sea, and the real rivers follow the best channels.[4] Rain shadows, vegetation, names, animals and history come after that.[3]

The order includes checks. A world can be rejected early if its terrain cannot be repaired, and again if its biomes do not meet the ranges in the settings, and then the program starts over.[3]

### Minecraft

The documentation of NeoForge, a platform for Minecraft modifications, lists twelve stages through which each chunk passes.[5] They run from the start points of structures through biomes, the noise that places stone and water, the surface materials, the carvers that cut caves, and the features such as trees, to light and animals.[5]

Each stage names the stage that its neighbors must have reached. The placement of features may write into the surrounding three by three chunks, so those must have finished their caves first. A carver may start in a neighboring chunk but cuts only its own, and must not rely on the terrain of the others.[5] References to large structures look at an area of 17 by 17 chunks.[5]

## Layers in chunks

LayerProcGen turns this arrangement into a general rule. A world is a set of layers, and each layer is divided into chunks of its own size. A layer declares which other layers it reads, and with how much padding around its own chunk. The chunks that it needs are made first.[6] The connections may run only one way and may not form a loop.[6]

The strict separation of input and output is what makes the result the same in any order.[6] Processes that need context, such as moving points away from each other, filtering a map or finding a path across chunks, become possible in this way.[2]

## Effect distance

How much padding a layer needs follows from the effect distance, which is how far away a change in the input can still change the output.[7] A blur over five by five pixels reads two pixels in each direction. Repeating a process adds its distance again each time, so two such blurs need four.[7] If the padding is too small, the result may still be the same on each run, but it is wrong near the edge of the chunk.[7]

Sometimes a distance is chosen and enforced instead of calculated. The documentation gives the search for a path as an example, which can be limited to a corridor between the two ends.[7]

## Planning from the top

Layers can have very different scales. A layer whose chunks are far larger than the others can plan first, by placing regions, main roads or landmarks, and finer layers then fill in the detail.[1] In Johansen's game The Cluster, a region layer sets the paths, villages and gates of each region, and a maze layer reads it when it places passages and signs.[1] A distant sign can then point to a place that has not been generated yet.[1]

## See also

- [[Checking generated worlds|Background/Checking generated worlds]]
- [[Seeded variety that stays good|Background/Seeded variety that stays good]]
- [[Seeded randomness|Background/Seeded randomness]]
- [[Flow accumulation|Background/Flow accumulation]]

## References

1. Johansen, Rune Skovbo. ["Planning at Scale"](https://runevision.github.io/LayerProcGen/md_PlanningAtScale.html). *LayerProcGen documentation*. Retrieved December 26, 2026.
2. Johansen, Rune Skovbo. ["Contextual Generation"](https://runevision.github.io/LayerProcGen/md_ContextualGeneration.html). *LayerProcGen documentation*. Retrieved December 26, 2026.
3. Harris, John (June 3, 2019). ["Q&A: Dissecting the development of Dwarf Fortress with creator Tarn Adams"](https://www.gamedeveloper.com/design/q-a-dissecting-the-development-of-i-dwarf-fortress-i-with-creator-tarn-adams). *Game Developer*. Retrieved December 26, 2026.
4. Harris, John (February 27, 2008). ["Interview: The Making Of Dwarf Fortress"](https://gamedeveloper.com/design/interview-the-making-of-dwarf-fortress). *Game Developer*. Retrieved December 26, 2026.
5. ["Chunk Generation"](https://docs.neoforged.net/docs/worldgen/chunkgeneration). *NeoForged documentation*. Retrieved December 26, 2026.
6. Johansen, Rune Skovbo. ["Layer Dependencies"](https://runevision.github.io/LayerProcGen/md_LayerDependencies.html). *LayerProcGen documentation*. Retrieved December 26, 2026.
7. Johansen, Rune Skovbo. ["Effect Distance"](https://runevision.github.io/LayerProcGen/md_EffectDistance.html). *LayerProcGen documentation*. Retrieved December 26, 2026.

*Categories: Procedural generation | Game development | Software design*
