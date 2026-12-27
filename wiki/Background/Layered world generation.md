# Layered world generation

---

In procedural generation, **layered world generation** builds a world in a fixed order of stages, where each stage reads the finished results of the stages before it. In Dwarf Fortress, for example, elevation comes before rivers, and in Minecraft caves come before trees. The order decides what can depend on what.

In worlds made in chunks, the method answers two needs. Neighboring parts must fit each other, and the same part must always give the same result, whatever part is generated first. How far a layer must look beyond its own chunk follows from how far a change in its input can reach.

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

One kind of generator is a function of position. It works locally and has no context from its surroundings. Rune Skovbo Johansen, who wrote the LayerProcGen framework, notes that such a function cannot tell whether a cave reaches the surface or whether the top of a cliff can be reached.[1]

The alternative in his framework is contextual generation, in which each chunk is given enough context from lower layers. It requires two properties at once. The same chunk must always give the same result, in whatever order the chunks are made, and the results of neighboring chunks must join without a seam.[2]

## Order in known games

### Dwarf Fortress

Tarn Adams described the world generation of Dwarf Fortress in interviews of 2008 and 2019. Elevation, rainfall, temperature, drainage, volcanism and wildness are first filled in as fractal fields.[3] Biomes follow from the fields, so that heavy rain with poor drainage gives a swamp.[4] Temporary rivers then run from the bases of the mountains and dig into the ground where they find no lower place, and the real rivers are run after them.[4] Rain shadows, the names of regions, animals and history come after that.[3]

The order includes checks. A world can be rejected early if it cannot be fixed, and the program then tries again. The biomes are tested for rejection once the vegetation is set, before the rivers, and a final check compares the world with the settings.[3]

### Minecraft

The documentation of NeoForge, a platform for Minecraft modifications, lists twelve stages through which each chunk passes.[5] After an empty first stage, they run from the start points of structures through biomes, the noise that places stone and water and opens some of the caves, the surface materials, the carvers that cut more caves, and the features such as trees, to light and the first creatures.[5]

Each stage names the stage that its neighbors must have reached. The placement of features may write into the surrounding three by three chunks, so those must have finished their caves first. Carvers from as far as eight chunks away can reach a chunk, but each chunk cuts only its own ground and must not rely on the terrain of the others.[5] References to structures look at an area of 17 by 17 chunks.[5]

## Layers in chunks

In LayerProcGen a world is a set of layers, and each layer is divided into chunks. The chunks of one layer can be far larger than those of another.[1] A layer declares which other layers it reads, and with how much padding around its own chunk. The chunks that it needs are made first.[6] The connections may run only one way and may not form a loop.[6]

The strict separation of input and output is what makes the result the same in any order.[6] Processes that need context, such as moving points away from each other, filtering a map or finding a path across chunks, become possible in this way.[2]

## Effect distance

How much padding a layer needs follows from the effect distance, which is how far away a change in the input can still change the output.[7] A blur over five by five pixels reads two pixels in each direction. Repeating a process adds its distance again each time, so two such blurs need four.[7] If the padding is too small, the result is still the same on each run, but the chunks no longer fit together, because data was missing.[7]

Sometimes a distance is chosen and enforced instead of calculated. The documentation gives the search for a path as an example, which can be limited to a corridor between the two ends.[7]

## Planning from the top

Layers can work at different levels of abstraction, and a layer with large chunks can plan across a wide area.[1] In the game The Cluster, a region layer plans the main paths of each region between its village, its shrines and the gates to its neighbors. A maze layer takes its connections and special places from that plan. The plan also tells it which way each road sign must point.[1]

## See also

- [[Checking generated worlds|Background/Checking generated worlds]]
- [[Seeded variety that stays good|Background/Seeded variety that stays good]]
- [[Seeded randomness|Background/Seeded randomness]]
- [[Flow accumulation|Background/Flow accumulation]]
- [[Generation in any order|Background/Generation in any order]]

## References

1. Johansen, Rune Skovbo. ["Planning at Scale"](https://runevision.github.io/LayerProcGen/md_PlanningAtScale.html). *LayerProcGen documentation*. Retrieved December 26, 2026.
2. Johansen, Rune Skovbo. ["Contextual Generation"](https://runevision.github.io/LayerProcGen/md_ContextualGeneration.html). *LayerProcGen documentation*. Retrieved December 26, 2026.
3. Harris, John (June 3, 2019). ["Q&A: Dissecting the development of Dwarf Fortress with creator Tarn Adams"](https://www.gamedeveloper.com/design/q-a-dissecting-the-development-of-i-dwarf-fortress-i-with-creator-tarn-adams). *Game Developer*. Retrieved December 26, 2026.
4. Harris, John (February 27, 2008). ["Interview: The Making Of Dwarf Fortress"](https://gamedeveloper.com/design/interview-the-making-of-dwarf-fortress). *Game Developer*. Retrieved December 26, 2026.
5. ["Chunk Generation"](https://docs.neoforged.net/docs/worldgen/chunkgeneration). *NeoForged documentation*. Retrieved December 26, 2026.
6. Johansen, Rune Skovbo. ["Layer Dependencies"](https://runevision.github.io/LayerProcGen/md_LayerDependencies.html). *LayerProcGen documentation*. Retrieved December 26, 2026.
7. Johansen, Rune Skovbo. ["Effect Distance"](https://runevision.github.io/LayerProcGen/md_EffectDistance.html). *LayerProcGen documentation*. Retrieved December 26, 2026.

*Categories: Procedural generation | Game development | Software design*
