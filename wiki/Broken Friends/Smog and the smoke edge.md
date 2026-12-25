# Smog and the smoke edge

**Smog and the smoke edge** are the two parts of the game's air: a thick brown haze over the whole zone, and a moving wall of dark smoke at the zone's edge that kills a bear that stays in it. This page covers the research of 2026-11-14 (R7, R14, R15), the first build of the wall (S-115) and what changed by December 25, 2026.

## No volumetric fog

Godot's Mobile renderer has no volumetric fog, so the look is built from cheaper parts:

1. Environment depth fog in a warm brown.
2. Height smog from our own shader, from world Y. Godot 4 has one fog color only (godot-proposals #5625), so colored height smog needs a shader.
3. The smoke edge: a large curved ribbon mesh along the zone edge with an unshaded, alpha-blended shader, two or three octaves of moving world-space noise and a soft depth fade.
4. A few dozen billboard fog cards with a proximity fade near the base of the wall. The Godot docs on volumetric fog give this recipe for renderers without it.
5. Dust particles near the bear.

## The detail budget

Mikey said the game does not go for a PS1 look (R15). The PS1 level of detail is only a budget. Vertex snapping, affine warping and dithering are not added as style. The cheap tools are:

- `render_mode vertex_lighting` and simple lighting where they look good enough;
- small textures (32 to 128 px) made in Rust from [[seeded|Background/Seeded randomness]] noise;
- one shared shader for many objects, so Godot can batch them;
- few transparent layers that cover the screen, because on integrated graphics overdraw costs more than vertices ([[Integrated GPU speed|Broken Friends/Integrated GPU speed]]).

## The wall (S-115)

- **Shape.** For each of four fields (front radius, height, band width, density) a sum of five waves goes around the circle. Each wave has a whole number of lobes (2, 3, 5, 8, 13), a phase from the seed and a speed, so the wall closes with no seam. The code is in `bf-worldgen` (`smoke.rs`).
- **Speed.** Each wave moves the front at 0.35 m/s at most. A test over 30 seeds gives a mean under 0.5 m/s and a top speed under 1.4 m/s, a walk. The first version used a wave period of 120 s, and the front moved at up to 10 m/s, which no bear can outrun.
- **Rule.** A timer counts the seconds in the smoke. At 12 s, or at a depth of 45 m, the bear dies. Outside, the timer runs down twice as fast. A bear above the top of the wall is not in the smoke (`smoke_dose.rs` in `bf-game`).
- **Look.** Two vertical sheets (front and back of the band) and 96 billboard cards between them: 3 draw calls. The shape goes to the GPU as a 256 × 2 float texture, 20 times a second, and the vertex shader moves the sheets and cards. Rust and the GPU use the same numbers.
- **Fog.** Inside the smoke the environment fog gets darker and thicker, following the danger, so the screen shows that death is near.

## What changed since the first build

- **The view ends in the smog.** The game stops drawing where the fog hides 99 percent of a thing, 767 m at the usual density (`view_distance.rs`). The camera, the rings of the terrain and the props all take this distance. Only the smoke wall shows from farther away.
- **Height fog.** The low smog uses the height fog of Godot's environment, with the same color as the distance fog, and not a shader of its own.
- **Other air in other worlds.** In a seeded zone, the haze, the sky and the smoke wall take their color from the palette of the world, and the density goes from 0.8 to 1.8 times the usual one ([[Zone recipe|Broken Friends/Zone recipe]]).
- **Draw order.** The wall draws after all water, because the lakes behind it once showed as white lines through the smoke ([[Depth testing and overdraw|Background/Depth testing and overdraw]]).
- **Shadows of the hills.** They come from a map that is made with the zone, because the sun does not move ([[Horizon maps and sky visibility|Background/Horizon maps and sky visibility]]).

## Cost and what is not checked

The wall is overdraw. The worst case is the bear inside the band with cards close to the camera, so the cards fade out near the camera. The texture write is 4 KB every 50 ms, about 0.1 ms of CPU. The `card_count` and `card_size_m` values on `SmokeEdge` are the first things to cut, and `show_wall` turns drawing off. The cloud session that built the wall had no GPU and rendered with the Compatibility renderer. Later pictures come from the Mobile renderer. As of December 25, 2026, the cost of the wall on Mikey's laptop is not measured.

## Related pages

- [[Fog and aerial perspective|Background/Fog and aerial perspective]]

## Sources

| Source | Use | License |
|---|---|---|
| [Godot docs, volumetric fog](https://docs.godotengine.org/en/stable/tutorials/3d/volumetric_fog.html) | Not available on Mobile; the fake-fog recipe with quads | Docs |
| [godot-proposals #5625](https://github.com/godotengine/godot-proposals/issues/5625) | One fog color in Godot 4 | Discussion |
| [godotshaders, Smoke or fog](https://godotshaders.com/shader/smoke-or-fog/) | fbm noise smoke, 2 to 4 octaves | CC0 |
| [godot-psx-style-demo](https://menacingmecha.itch.io/godot-psx-style-demo) | Simple lighting and vertex colors, only if Mikey wants that look | MIT |

No outside code was copied for the wall.

## See also

- [[Failure and respawning in games|Background/Failure and respawning in games]]
- [[Boundaries of game worlds|Background/Boundaries of game worlds]]
- [[Particles on a budget|Background/Particles on a budget]]
- [[Shadow maps|Background/Shadow maps]]
