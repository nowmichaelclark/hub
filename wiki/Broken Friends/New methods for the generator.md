# New methods for the generator

**New methods for the generator** collects ideas from new research in procedural generation that could serve Broken Friends, with a first test where one was possible. It holds what a general page cannot say: whether an idea fits a zone of 2,048 m, the seed rules and an ordinary laptop. The tests were small programs outside the game, run on December 27, 2026 on one thread of a cloud computer. Nothing here is in the game. The methods themselves, with their sources, are on the background pages that each section links.

## Mountains that rivers made

**The idea.** The erosion filter in `erosion_filter.rs` draws gullies along the slope, but they do not form one river system, so the drainage step has to dig and fill afterward. A stream power solver works the other way around. It lets the ground rise and lets the water that really collects at each cell wear it down. Valleys then branch, each valley leads out, and slopes flatten downstream. The method is on [[Landscape evolution solvers|Background/Landscape evolution solvers]].

**Why it fits.** `flow` in `drainage.rs` already gives the three things that the solver needs: the receiver of each cell, the drained area and the order of the cells. The update itself is one line for each cell:

```text
k    = K*dt * (A^0.45 + hill * A^-0.6) / d
z[c] = (z[c] + U*dt + k * z[r]) / (1 + k)
z[c] = at most z[r] + 0.8 * d        (the steepest slope)
```

**The test.** A program of about 100 lines started from soft noise on 64 by 64 cells, ran 24 steps there, doubled the grid, and went on to 1,024 by 1,024 cells of 2 m, which is the grid of the drainage step. The two finest grids got eight steps each.

| Grid | Cell | Steps | Time |
|---|---|---|---|
| 64 | 32 m | 24 | 0.02 s |
| 128 | 16 m | 24 | 0.1 s |
| 256 | 8 m | 24 | 0.4 s |
| 512 | 4 m | 8 | 0.7 s |
| 1,024 | 2 m | 8 | 3.3 s |

The whole run took 4.6 s and gave a range 237 m high that looks like worn mountains. Nearly all the time goes to the drainage (about 0.3 s for each step at the finest grid), and not to the solver. Stopping at 4 m and leaving the last level to the present noise would cost 1.3 s.

![A generated range seen from above, lit from the side: branching valleys and sharp ridges](eroded-range.jpg)

**The numbers.** Measured against [[River network laws|Background/River network laws]], the result had a Hack exponent of 0.51 and an area exponent of 0.52. A second run with no hillslope part, on 512 cells and 60 steps, gave 0.56 and 0.46, close to real rivers, and a slope-area exponent of -0.45, which is the value that was put in. Plain layered noise had 0.24 and 0.81.

**What went wrong first.**

- Without the hillslope part, every cell becomes a channel and the ground looks like crumpled foil. The factor `hill` sets the width of the smallest valleys, and it is the knob that varies most between worlds.
- Water that crosses a flat, filled hollow runs dead straight along a diagonal. Two cheap cures worked: a fixed random weight for each pair of cells when the receiver is chosen, and a filled surface that rises by a random few centimeters.
- With no coarse levels, 60 steps on the full grid still left lakes and untouched noise in the middle.

**Before it goes into the game.** `A^0.45` needs a function of `detmath`, not `powf`. The edge of the zone is the outlet at height 0 in the test, so the ground falls to all four sides, and a real use needs a rule for the edge, such as fixed heights from the present noise. Lakes have no place in a solved landscape, because each hollow is cut open, so they have to be put back on purpose by the uplift map or by holes.

**What to measure.** The time for a zone on the laptop, the world audit over 30 seeds, the share of the ground that the bear can walk on, and Mikey's eye on three values of `hill`.

## Related pages

- [[How a zone is made|Broken Friends/How a zone is made]]
- [[Findings for the game's sessions|Broken Friends/Findings for the game's sessions]]
- [[What to read for each job|Broken Friends/What to read for each job]]

## Sources

The tests of December 27, 2026, described above; `rust/worldgen/src/drainage.rs`, `rust/worldgen/src/erosion_filter.rs` and `rust/worldgen/src/highlands.rs` in the game repo `nowmichaelclark/brokenfriends` at commit 4dfe215.
