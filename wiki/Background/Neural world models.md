# Neural world models

---

A **neural world model** is a neural network that makes a world as it is visited. Some draw the next video frame from the last frames and the buttons that the player presses, with no map, no rules and no 3D models behind the picture. Others make the data of a world, such as a height map, piece by piece as the player moves. Both take over work that noise functions and game engines did before.

The two kinds differ in what a game needs most. Frame models such as Genie 3 can make many kinds of places from a sentence, but hold them together only for a few minutes. Data models such as Terrain Diffusion aim to keep the properties of classic noise: the same seed gives the same land, any place can be asked for in any order, and the result is an ordinary map. Much of the work described here is in preprints and company reports.

**Contents**

- 1 Models that draw frames
- 2 What frame models lack
- 3 Models that make terrain
- 4 Requirements of a game
- 5 Cost and repeatability
- 6 See also
- 7 References

## Models that draw frames

GameNGen, by Dani Valevski and others, plays the game Doom with a network alone. A program first learned to play the real game, and its sessions became training data. A second network then learned to draw the next frame from past frames and key presses. It reached 20 frames per second on one of Google's special processors, and people who watched short clips could tell them from the real game only slightly more often than by chance.[1]

Genie 3, announced by Google DeepMind in August 2025, makes a world from a sentence that a user can walk through at 24 frames per second and a resolution of 720 lines. The company says that a world holds together for a few minutes, and that things out of sight are remembered for about one minute. It names limits: few kinds of action, trouble with several independent characters, real places that are not reproduced exactly, and text that is often unreadable unless the text was in the request.[2]

## What frame models lack

Tong Wang and others compared 200 papers on world models with what an ordinary simulator offers, in a manuscript of July 2026. Of 163 papers that present a system, six offer a way to ask, while it runs, for the state of a thing or for its physical values. Whether a door that was opened a thousand steps ago is still open is a hard question for a model that remembers only through its recent pictures. The authors found little comparable evidence on control by a seed, on running twice with the same result, or on how much repeated runs differ.[3]

## Models that make terrain

Alexander Goslin presented Terrain Diffusion in a preprint of December 2025 and at the graphics conference SIGGRAPH in 2026. The model learned from data of the whole Earth: land heights with a point every 90 meters (300 ft), ocean depths and climate. Diffusion models normally make one picture of a fixed size. Goslin's method covers an endless plane with overlapping windows, blends them, and works out only the windows that a requested region needs.[4]

By the paper's account, the result has the three properties for which games use [[noise|Background/Noise for terrain and placement]]. It depends on the seed and the place alone and not on the order of requests, any place can be reached without making what lies between, and there is no edge. On a graphics card for home computers, an RTX 3090 Ti, it made land nine times faster than a satellite in orbit would pass over it.[4] A version for Minecraft is public under the MIT license. It needs about 1.5 gigabytes of graphics memory and a download of about 2.5 gigabytes, and rules written by hand turn the height and climate into the game's landscapes. The project page warns that the version for a processor alone is slow except on Apple computers.[5]

[[Machine learning for game levels|Background/Machine learning for game levels]] describes models that make blocks and tiles.

## Requirements of a game

A generated world in a game is asked for more than looks. A door that was opened should stay open, and a tester should be able to repeat a fault. Wang and others note that ordinary simulators commonly offer random seeds and modes that repeat exactly. They name a sparse supply of information about the state of the world and limited repeatability among three recurring gaps of world models.[3] Terrain Diffusion makes the output depend on the seed and the place, as classic noise does.[4]

## Cost and repeatability

Frame models run a network for every frame. GameNGen used one of Google's special processors for its 20 frames per second.[1] A terrain model runs once for each new piece of land. Terrain Diffusion took about two thirds of a second for a further tile of 46 by 46 kilometers (29 by 29 mi) on the graphics card named above.[4]

The paper on Terrain Diffusion states that a seed always gives the same land.[4] In general the arithmetic of graphics processors can differ in the last digits ([[Floating-point determinism|Background/Floating-point determinism]]). The makers of PyTorch, a common library for neural networks, do not guarantee the same results across versions or platforms, or between processor and graphics card, even with the same seed.[6]

## See also

- [[Procedural generation|Background/Procedural generation]]
- [[Terrain erosion|Background/Terrain erosion]]
- [[Layered world generation|Background/Layered world generation]]
- [[Generated worlds for training machines|Background/Generated worlds for training machines]]

## References

1. Valevski, D.; Leviathan, Y.; Arar, M.; et al. (2025). ["Diffusion Models Are Real-Time Game Engines"](https://iclr.cc/virtual/2025/poster/29770). *ICLR 2025*.
2. Parker-Holder, Jack; Fruchter, Shlomi (August 5, 2025). ["Genie 3: A new frontier for world models"](https://deepmind.google/blog/genie-3-a-new-frontier-for-world-models/). *Google DeepMind*. Retrieved December 27, 2026.
3. Wang, T.; Deng, H.; Yang, M.; et al. (2026). ["From Generation to Simulation: How Far Are World Models from Being True Simulators?"](https://arxiv.org/pdf/2608.23070). Preprint. Retrieved December 27, 2026.
4. Goslin, Alexander (2026). ["InfiniteDiffusion: Bridging Learned Fidelity and Procedural Utility for Open-World Terrain Generation"](https://arxiv.org/pdf/2512.08309). *SIGGRAPH Conference Papers '26*. doi:10.1145/3799902.3811080. Author's version, read also in its form of January 2026. Retrieved December 27, 2026.
5. ["terrain-diffusion-mc"](https://github.com/xandergos/terrain-diffusion-mc). *GitHub*. Retrieved December 27, 2026.
6. ["Reproducibility"](https://docs.pytorch.org/docs/2.15/notes/randomness.html). *PyTorch 2.15 documentation*. May 14, 2026. Retrieved December 27, 2026.
