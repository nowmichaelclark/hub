# Integrated GPU speed

**Integrated GPU speed** is the work that cut the game's GPU time from 75 to 80 ms (12 fps) to about 12 ms on an Intel UHD GPU, which is the class of the speed target of 60 fps at 1080p (decision R5). These are the numbers of the first demo, before the water, the caves and the rock forms. They come from S-139 and were measured on Mikey's playtest laptop on 2026-11-15: Intel UHD Graphics (CML GT2, 1050 MHz, on mains power), started with `--gpu-index 0`, a 1920 × 1023 window, the Mobile renderer and Vulkan.

## Results

| View | GPU time for each frame |
|---|---|
| Before (build 13829a4, start view of seed 1) | 75 to 80 ms |
| After, same view | 12.0 ms |
| After, Benchmark (seeds 1, 7, 42) | 12.3 ms average, 70 fps |
| After, Draw distance test (300, 800, 3000 m, [[smog|Broken Friends/Smog and the smoke edge]]) | 11.0, 12.6, 13.1, 12.5 ms |
| After, the NVIDIA GTX 1650 of the same laptop | 1.2 ms |
| After, with ground scatter (S-108), Benchmark | 13.4, 12.5, 12.1 ms (seeds 1, 7, 42), 63 to 71 fps |

With scatter, seed 1 had hitches (worst frame 45.8 ms, 1% low 29 fps) and seeds 7 and 42 had none. The cause was not known; the first scatter chunks or the first compile of the scatter shaders are the suspects [unverified], and S-141 looks at it.

The screen of this laptop runs at 144 Hz. With vsync, a frame over 13.9 ms waits until 20.8 ms, so the 1% low of the Benchmark is about 49 fps. On a 60 Hz screen, 12 ms gives 60 fps.

## With water and caves

Later the same day, with the first water, falls and caves (build 2e2d5f8), the same GPU gave these times (`plan/play-notes.md`). A single run has a noise of about 0.5 ms.

| View | GPU time for each frame |
|---|---|
| Lakes and rivers, seeds 1, 7 and 42 | 16.8 to 19.8 ms |
| The same views with the water off | 15.4 to 18.0 ms |
| Outside a cave mouth | 16.5 to 18.0 ms |
| In a tunnel, terrain and sun shadows hidden | 12.9 to 14.0 ms |
| In a chamber of 100 to 140 m, terrain and sun shadows hidden | 11.4 to 12.0 ms |
| In the same chamber, with both drawn | 16.4 to 17.6 ms |

With the water on, all six lake and river views missed the 16.6 ms of a 60 Hz screen, and four of the six missed it with the water off. The cause is still open (row S-183). Since then the falls, the rivers, the caves, the rock forms and the shadows of the hills were made again, and as of December 25, 2026 nothing has been measured on this GPU after them (row S-258).

## Where the time went

These are the savings of each cut, measured one after the other, so the order changes their size.

| Part | Cost | Cut |
|---|---|---|
| Default Terrain3D shader (fragment) | about 25 ms | A light terrain shader |
| Sun [[shadow map|Background/Shadow maps]] of 4096 pixels | about 5 to 12 ms | 2048 pixels |
| Sky light map, redrawn every 0.5 s | about 3 ms | Set sky and sun values only when they change |
| Ambient light and reflections from the sky map | about 2.6 ms | One flat ambient color, no reflections |
| Soft shadow filter | about 0.9 ms | Hard shadows |

The remaining 12 ms is the terrain itself (about 6 ms: vertex work, the shadows it casts, light and fog for each pixel), the sun shadows (about 4.6 ms in total), the fog (0.9 ms), and the sky, bear, obstacles, dust, smoke and overlay (0.5 to 1.3 ms each). With no terrain and no smoke the frame takes about 5.6 ms.

## Cuts that did not help

- A smaller Terrain3D `mesh_size` (32 or 24 instead of 48) pushes the rings past the smog distance (1024 m instead of 768 m). The extra far ground costs more than the saved triangles.
- Vertex lighting on the terrain saved less than 0.3 ms.
- One shadow cascade at 50 m saved nothing measurable.
- A terrain that casts no shadows saves about 1 to 2.7 ms. It stayed on, because cliffs then shade the ground near the bear. Since December 2026 the terrain itself casts no shadow. A simple copy of the ground with cells of 4 m throws the near shadows, and a map that is made with the zone holds the large shadows of the hills (`ground_shade.rs`, `sun_map.rs`).

## How to measure

1. Start the game on the Intel GPU with `--gpu-index 0`.
2. Godot's `--gpu-profile` prints the GPU time of each render pass. On this GPU the pass names were not always right: "Setup Sky" showed 21 ms, yet removing the sky saved 3 ms.
3. To find a part's cost, turn it off and compare `RenderingServer.viewport_get_measured_render_time_gpu`, averaged over at least 4 s and started 30 s after launch so that the shader pipelines are ready.
4. Start a new process for each setting. A change while the game runs, such as a new shadow map size, can leave the renderer slower for a long time, so results depend on the order. Godot 4.4 and later draw with a general shader until a special pipeline compiles; this is a probable cause, not a checked one [unverified].
5. Check the result with the Benchmark and the Draw distance test (`-- --bf-test=benchmark`).

## Next steps

Keep the full frame under about 14 ms. If more time is needed, the next cuts are a terrain with no shadows (about 2 ms), a shadow map of 1024 pixels (about 1.3 ms) and no fog (0.9 ms). Each changes the look, so Mikey decides. The Vivobook test (S-137) shows whether a newer Intel GPU has the same costs; `session.json` now holds a `look` object with the shader, shadow and ambient settings of each run.

The freezes seen on the same laptop are a different problem: see [[Desktop freezes|Broken Friends/Desktop freezes]].

## Related pages

- [[Measuring small speed changes|Background/Measuring small speed changes]]
- [[Profiling Godot on a laptop GPU|Background/Profiling Godot on a laptop GPU]]
- [[Integrated laptop GPUs|Background/Integrated laptop GPUs]]
- [[Godot's Mobile renderer and draw calls|Background/Godot's Mobile renderer and draw calls]]
- [[Depth testing and overdraw|Background/Depth testing and overdraw]]
- [[Shader compilation stutter|Background/Shader compilation stutter]]
- [[Water rendering|Broken Friends/Water rendering]]
