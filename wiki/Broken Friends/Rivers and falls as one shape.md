# Rivers and falls as one shape

In Broken Friends, a river or a waterfall is **one smooth curve that the ground, the water level and the mesh all read**. The first version let each part find its own place from the drainage cells, and the parts did not agree. The rewrite of December 21 and 22, 2026 gave every river a channel and every fall a course. This page explains the idea, the numbers and the checks, from the code of December 25, 2026 (commit aeb43d1). The older plan is on [[Water bodies|Broken Friends/Water bodies]] and [[Waterfalls|Broken Friends/Waterfalls]], and published methods are on [[Procedural rivers and lakes|Background/Procedural rivers and lakes]] and [[Procedural waterfalls|Background/Procedural waterfalls]].

## What went wrong before

The drainage works on cells of 2 m, and water moves between them in eight directions. Drawn directly, this gave four faults:

- The river followed a zigzag line, and its sheet had edges like a saw.
- The water ended half a bed width from that line, also where the ground there was lower. The edge then hung in the air.
- Each river cell cut a flat disc into the ground. On a steep bed this made a staircase of 2 m treads. This one was already cured on December 19: each cell now cuts a sloped capsule along the line to the next.
- A fall was made by three separate parts: the bed cuts, the river levels and the curtain mesh. A fall 138 m wide on a river path of 13 m got a tiny pool and a row of water in the air (seed 5).

## The river channel

`channel.rs` turns the cells into nodes of a smooth line. Ten passes move each node half way toward the middle of its two neighbors, but never farther from its cell than 0.45 of the bed width. Where rivers meet they share a node, so the arms always join.

Each node has a level, a half width and a depth. The level only goes down along the river. It starts at the level of the lake that feeds the river and ends at the level of the lake that it enters.

One question then answers everything: how far is a point from the line, in half widths? The code calls this `r`. The shore is the curve where `r` is 1.

- Inside the shore, the ground is pushed below the water, in the shape of a bowl.
- Outside, it is pushed above the water. The bank rises 0.45 m for each meter next to the water, up to at least 0.35 m.
- The bed and the bank have the same slope at the shore. The ground has no kink there, so the water line stays smooth on a grid of 1 m.

The shore is therefore the zero line of level minus ground. The banks hold the water by construction. The fall sites change the ground again, so `fall_site.rs` ends with passes that close and smooth the banks (`seal`, `slope_shores`, `soft_banks`, `round_rims`).

## The water mesh

All water of a zone is one field on the 1 m samples: the level of the water minus the height of the ground. The mesh is the part above zero, cut exactly on the zero line ([[Marching squares and marching cubes|Background/Marching squares and marching cubes]]). A river and its lake share the field, so their joint is meant to have no gap and no step. Small steps are still found (`water_step` in the audit).

The sheet continues 0.35 m into the bank (`skirt_m`), and the ground hides its edge. `Water::at` reads the same triangles as the picture, so the bear swims in the water that the player sees.

## The course of a fall

`fall_site.rs` gives each fall a course: a smooth line from the river above the lip to the river below the pool, with the height of the bed, the height of the water and the half width at each point. Three parts read it. The site shapes the ground, the river mesh leaves out the part that the sheet covers, and the sheet runs along it.

A real lip is not straight, because the middle carries the most water and wears back fastest. The code shifts the distance along the line by an amount that depends on the distance across it. The bed, the water and the rows of the sheet all use the shifted distance, so the lip becomes a horseshoe in all three at once. A random number sets its depth, up to 0.15 of the width. A slide has none.

**The form** comes from the ground and a slow noise that stands for the rock. The slope, the drop, the width, the hardness and the layering choose among plunge, tiered, slide and cascade.

**The width** is chosen first, in five classes from a creek of 1 m to a great fall of up to 160 m. A width that does not fit the ground is reduced in steps.

**The pool** follows the scour formula of Veronese, `1.9 * H^0.225 * q^0.54`. The code uses `H^0.25` and `q^0.5`, because square roots give the same bits on every computer. The result is multiplied by 0.6 and kept between 0.5 m and 4.5 m. A short pool is also at most 0.45 of its length deep. The water in a pool stands at the height of the next sill downstream, so it is always level and full.

## The falling sheet

`waterfall_mesh.rs` lets the water run down the course in small steps, column by column.

- On the rock, the speed comes from the slope and the friction.
- Where the ground drops faster than a thrown stone, the water leaves it and flies. A hard edge gives a free jet and a slope gives a slide, with no rule for either.
- Where it lands, it turns white and makes foam, splash and mist.

Here `q` is the flow for each meter of width. At the lip, the speed is that of critical flow, the cube root of `g * q`, and at least 0.5 m/s. The length after which a free jet breaks up is taken as `6 * q^0.32` meters (Horeni, 1956). The code computes this power with `detmath::pow`, in a function that is named `root3`. The columns carry unequal amounts of water, so thin streams cling to the rock and break up first.

The break-up length sets only the look. The water turns white over about 0.7 of it. The drops begin after a fall of 0.4 of it and are full after 2.6 times it. Castillo and Carrillo, who are cited on the page about procedural waterfalls, write that the formula seems correct only for flows below 0.25 m² per second. The game goes past that. `fall_site.rs` gives a lip of 1 m a flow of about 0.19, a lip of 3 m 0.25, one of 22 m 0.6 and one of 160 m 1.7, and a column can carry up to 1.9 times as much. The lengths of about 4 to 9 m that the wider falls get are therefore outside the range where the formula seems right, and only a picture can judge them. The streams of `joins.rs`, with 0.05, are inside it.

The shader moves its pattern by the travel time of the water, not by the distance. The streaks then stretch as the water speeds up. The time is stored in the mesh, one clock for the whole sheet, so the streaks stay straight across it.

## The checks

The [[world audit|Broken Friends/Faults in generated zones]] builds the meshes with the game's own code and compares them with the ground. Nine rules named `fall_*` look for water in the air, foam on dry ground, gaps, missing sources and ends, tears, rock through the water, holes and water that runs over the head of the bear. The rules for rivers and lakes look for hanging edges, jagged shores, steps and color edges.

Known faults on December 25, 2026 are in row S-262: ragged shore edges, a river 6 to 8 m above its lake, a side stream that ends on the face of another fall, steep cascades with flat blue sides, and a pool that is wider than the fall below it and stands at the cliff edge with no rim.

## Related pages

- [[How a zone is made|Broken Friends/How a zone is made]]
- [[Water rendering|Broken Friends/Water rendering]]
- [[Swimming|Broken Friends/Swimming]]

## Sources

The game repo `nowmichaelclark/brokenfriends` at commit aeb43d1: `channel.rs`, `fall_shape.rs`, `fall_site.rs`, `waterfall_mesh.rs`, `water_mesh.rs`, `highlands.rs`, `audit/falls.rs` and `audit/water.rs` in `rust/worldgen/src/`; `game/systems/water.md`; row S-262 in `plan/rows.md`.
