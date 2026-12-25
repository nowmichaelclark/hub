# World simulations

**World simulations** are a planned layer of Broken Friends that would let parts of the world change while the game runs: sand that slides, rock that falls, water, lava and goo that flow, and weather that drifts. As of December 2026 none of it is built. The world generator makes each zone once from its seed, and the water, waterfalls and smoke move only along paths that the generator set ([[Water bodies|Broken Friends/Water bodies]], [[Smog and the smoke edge|Broken Friends/Smog and the smoke edge]]). This page keeps the method that the research run of November 14, 2026 proposed for later, so that the row that builds it starts from it.

## One grid near the bear

The plan uses one framework in Rust for every kind of simulation. A grid of cells covers a window of about 128 to 256 m around the bear, split into chunks of 32 × 32 or 64 × 64 cells. Each chunk has an "active" flag and a dirty rectangle, the box of cells that changed, so only active cells update and a quiet world costs almost nothing.

The chunks update on worker threads with the `rayon` crate in a four-color checkerboard pattern: in each pass, the threads work only on chunks of one color, so two threads never write into the same area. This is the method that Petri Purho described for the falling-sand game Noita in his GDC 2019 talk.

The simulation would run 10 to 20 times each second, not every frame, which fits the game's [[fixed timesteps|Background/Fixed timesteps]].

## Layers of each cell

Each cell would hold several layers: rock, loose material such as sand and scree, water, goo or lava, temperature and wind. Each kind of change reads and writes some of them:

- **Avalanches and slumping.** Loose material moves to the lowest neighbor when the slope is steeper than its talus angle, the steepest angle at which a pile of it stays put. This is the usual model of thermal erosion.
- **Water, waterfalls, lava and goo.** These flow by the "virtual pipes" model of Mei, Decaudin and Hu (2007): each cell has pipes to its neighbors, and the height difference sets how much flows through each pipe. A viscosity for each material makes goo and lava slower than water, and lava cools into rock.
- **Blowing sand.** A coarse wind field moves loose material.
- **Tumbling rocks.** A few Jolt rigid bodies, removed once they stop, rather than a cell layer ([[Cheap physics in a large 3D world|Background/Cheap physics in a large 3D world]]).
- **Weather.** A very coarse field, for example of 16 m cells, of temperature, humidity and smog, moved by the wind.

## Back to the terrain

When a height in the grid changes by more than about 2 cm, the game would write it back into Terrain3D's height map. The plan batches the edits and asks Terrain3D to update its maps once for each simulation step, not once for each cell. Terrain3D's default collision already exists only near the camera, which is the fastest mode for a ground that changes ([[How the game is built|Broken Friends/How the game is built]]). It is built again by itself only when the bear comes into another square of 16 m, so a change needs a call that forces it. The smallest piece that goes to the graphics card is a whole region, about 1 MB for each map in the game. [[Changing terrain while a game runs|Background/Changing terrain while a game runs]] has the calls and their sources. Water, lava and goo would be drawn as the game's own mesh layer, as the lakes and rivers are now ([[Water rendering|Broken Friends/Water rendering]]), not inside Terrain3D.

## Open questions

The research gives no measured cost for any of this, and nothing has been tried in the game. Two links with the rest of the game are open. Caves that change while the game runs, by digging or collapse, would need a stored form of the cave field such as run-length columns ([[Caves|Broken Friends/Caves]]). And the seed must still make the same world, so a simulation that the player can start would need its own rules for what is saved and what is made again from the seed.

## Sources

The game repo `nowmichaelclark/brokenfriends`: the research note on dynamic world simulations of November 14, 2026, which this page replaced in December 2026, and `plan/inbox.md`.

The research note cites these outside sources. Each license must be checked again before any code is copied.

- Petri Purho, "Exploring the Tech and Design of Noita", GDC 2019, for chunks, dirty rectangles and checkerboard threads.
- [TanTanDev/3d_celluar_automata](https://github.com/TanTanDev/3d_celluar_automata), MIT or Apache-2.0, 3D cellular automata in Rust with threads.
- Xing Mei, Philippe Decaudin and Bao-Gang Hu, "Fast Hydraulic Erosion Simulation and Visualization on GPU", 2007, the virtual pipes model.
- [bshishov/UnityTerrainErosionGPU](https://github.com/bshishov/UnityTerrainErosionGPU), whose README gives the formulas for water, hydraulic and thermal erosion. Its license was not confirmed, so only the maths may be used.
- Terrain3D documentation, [Terrain3DData and collision](https://terrain3d.readthedocs.io/), for edits while the game runs.

## See also

- [[Water bodies|Broken Friends/Water bodies]]
- [[Waterfalls|Broken Friends/Waterfalls]]
- [[Caves|Broken Friends/Caves]]
- [[Flow accumulation|Background/Flow accumulation]]
- [[Cheap physics in a large 3D world|Background/Cheap physics in a large 3D world]]
