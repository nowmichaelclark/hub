# Erosion-like noise

---

In procedural generation, **erosion-like noise** is a function that adds gullies and ridges to a terrain without simulating water. It lays stripes along the direction in which water would run, and repeats this at smaller and smaller scales, so that small gullies branch off large ones. Because the height of any point can be computed alone, the method works in separate blocks and on a graphics processor.

The approach stands between ordinary fractal noise, whose detail ignores the slope, and erosion simulation, which moves water and soil step by step over a whole map. It gives the look of eroded ground but does not promise a working river network. A third way, published in 2024, solves an erosion law directly for a chosen amount of time.

**Contents**

- 1 Why plain noise is not enough
- 2 Stripes along the slope
- 3 The filter of Rune Skovbo Johansen
  - 3.1 Steps
  - 3.2 Peaks, valleys and limits
- 4 Pattern control in research
- 5 Solving an erosion law directly
- 6 Choosing a method
- 7 See also
- 8 References

## Why plain noise is not enough

[[Fractal noise|Background/Noise for terrain and placement]] adds copies of the same noise at rising frequency and falling height. Charline Grenier and others describe the added detail as the same in every direction, so its patterns do not align with the slope.[1] Real slopes are cut by gullies that run downhill and join. Erosion simulation produces them, but the same authors judge its cost too high for real-time use.[1] The simulation methods are described in [[Terrain erosion|Background/Terrain erosion]].

## Stripes along the slope

The common idea is to use a directional noise: a pattern of parallel stripes whose direction can be set at each point. The negative gradient of the height gives the direction in which water would flow, and the stripes are laid along it.[2] Each stripe raises a ridge and lowers a gully beside it. The new height has a new slope, so the next, finer set of stripes turns away from the first, and the gullies branch.[2]

A direction that changes from point to point would tear the stripes apart. The plane is therefore divided into cells, each with a fixed pivot of its own, and neighboring cells are blended. The blend works because a mix of sine waves of the same length is again a sine wave.[2]

## The filter of Rune Skovbo Johansen

The game developer Rune Skovbo Johansen released a filter of this kind in March 2026 under the Mozilla Public License 2.0.[2] He credits a shader by Clay John of 2018, which was made to avoid simulation for endless terrain, and a version of it by Felix Westin of 2023.[2] *80 Level* reported on the filter in April 2026 and described its result as branching gullies and ridges.[3]

### Steps

The input is any height function with its slope. For each octave, the filter computes the stripes along the current slope, adds them to the height, and updates the slope from the stripes. An optional step evens out the strength of the stripes, so that all gullies are equally deep, and another uses only the sign of the slope of a stripe, which keeps small gullies from curling at their ends.[2] Further controls set how sharp the ridges and the creases are.[2] The directional noise was also released on its own, under the name Phacelle noise.[2]

### Peaks, valleys and limits

Stripes have no meaning where the ground is flat, on a summit or a valley floor. Earlier versions made the stripes wider there, which gave bulges in the valleys at full strength. Johansen's version fades the stripes toward a target height, high at peaks and low in valleys, and repeats the fading for the ridges and creases of each octave.[2]

He names several limits. A target that depends on altitude is not reliable, since one valley can lie higher than another peak. The exact slope of the result is not very accurate. The lines of drainage sometimes stop partway down a slope, so the method is not suited to hydrological simulation.[2] A generator that needs rivers must therefore still compute the flow of water on the finished ground.

## Pattern control in research

Grenier, Eric Guérin, Eric Galin and Basile Sauvage published a related method in 2024.[1] It is built on phasor noise, a noise made of waves with a controlled direction, and turns the pattern with the slope of the smoothed terrain. A second level with narrower ravines, at about three times the frequency, is nested into the first.[1]

They measured how well water can leave the result by how much rock must be removed to drain it. On one test terrain the score was 7.4 for fractal noise, 2 for an erosion simulation and 2.1 for their method.[1] A hundred evaluations took 4 milliseconds on a graphics card of 2014, against 3 milliseconds for fractal noise with six octaves.[1] The authors state that the method cannot make one river network for a whole map, and that it draws unwanted straight patterns on nearly flat land.[1]

## Solving an erosion law directly

Petros Tzathas, Boris Gailleton, Philippe Steer and Guillaume Cordonnier took another path in 2024.[4] The stream power law describes how fast a river cuts down from its slope and the area that drains into it. They derived a solution of this law for any starting terrain, so that time becomes a number to choose rather than a count of simulation steps.[4] Steep slopes near the ridges are limited to a critical angle, which stands for landslides.[4]

The drainage still has to be found by repetition, which they speed up by working from a coarse map to a fine one. A map of 512 by 512 points took about 1.8 seconds, against 55.5 seconds for a simulation, and one of 2,048 by 2,048 points took about 34 seconds.[4] The main limit is that valleys can jump to another place when the chosen time changes.[4]

## Choosing a method

The three families differ in what they need to know. Erosion-like noise reads only the point itself, so it suits endless worlds and detail near the viewer. A direct solution needs the whole map but few steps, and it gives connected valleys. A simulation needs the whole map and many steps, and it also moves the eroded material, which builds fans and flat valley floors. The first two can be combined with [[flow accumulation|Background/Flow accumulation]] afterward to place rivers.

## See also

- [[Procedural rivers and lakes|Background/Procedural rivers and lakes]]
- [[Layered world generation|Background/Layered world generation]]
- [[Terrain texturing by slope and height|Background/Terrain texturing by slope and height]]

## References

1. Grenier, C.; Guérin, É.; Galin, É.; et al. (2024). ["Real-time Terrain Enhancement with Controlled Procedural Patterns"](https://diglib.eg.org/bitstream/handle/10.1111/cgf14992/v43i1_05_cgf14992.pdf). *Computer Graphics Forum*. 43 (1): e14992. doi:10.1111/cgf.14992.
2. Johansen, Rune Skovbo (March 2026). ["Fast and Gorgeous Erosion Filter"](https://blog.runevision.com/2026/03/). *runevision*. Retrieved December 26, 2026.
3. Rutherford, Amber (April 1, 2026). ["Fast Terrain Erosion Filter That Emulates Erosion Without Simulation"](https://80.lv/articles/fast-terrain-erosion-filter-that-emulates-erosion-without-simulation). *80 Level*. Retrieved December 26, 2026.
4. Tzathas, P.; Gailleton, B.; Steer, P.; et al. (2024). ["Physically-based Analytical Erosion for fast Terrain Generation"](https://diglib7.eg.org/bitstream/handle/10.1111/cgf15033/v43i2_31_15033.pdf). *Computer Graphics Forum*. 43 (2): e15033. doi:10.1111/cgf.15033.

*Categories: Procedural generation | Terrain algorithms | Noise*
