# Faults in generated zones

**Faults in generated zones** of Broken Friends fall into a few families that come back in each new system. This page lists them with the cause, the cure that worked and the audit rule that guards it, so that a session can recognize one early. It is written from the code and the plan of December 25, 2026 (commit 624ba12). The open faults of the day are in row S-262 of `plan/rows.md`, and that file is the live list.

## The world audit

The audit (`rust/worldgen/src/audit/`) makes a zone as the game does, builds the water, cave and rock meshes with the game's own code, and measures them without a graphics processor. Each rule gives the number of faults and the worst place.

Every rule has two numbers. The **limit** says what a fault is, and each fault over it goes into the report. The **gate** is the most that a run lets pass, set at 1.25 times the worst seed on the day that it was measured. A known fault is therefore listed without failing the test, and a new or growing one fails it. When a fix makes a number smaller, the same commit lowers the gate. The seeds 1, 7 and 42 run with every test, and seeds 1 to 50 run each night. The method in general is on [[Checking generated worlds|Background/Checking generated worlds]].

## Two sources for one thing

This is the largest family. Two parts of the code each work out the same edge, level or place, and they disagree a little.

| Fault | The two sources | The cure |
|---|---|---|
| Water that hangs beside a river | bed width and ground height | one channel shapes both |
| A fall with a pool that does not fit | river cells, bed cuts and curtain | one course for all three |
| Water that shows where the bear finds none | the drawn mesh and the water data | `Water::at` reads the drawn triangles |
| Sky at the edge of a cave mouth | terrain hole and cave mesh | one curve cuts both, and the cave mesh goes on under the terrain |
| The bear in rock that is not drawn | cave field and cave mesh | open on one place (S-259) |

The cure is always the same in kind. One of the two becomes the source and the other reads it.

## Teeth and stairs

A slanted line on a grid is high on one sample and low on the next. The result looks like a saw or a comb. It appeared in at least seven places:

- **River edges** made from cells. The shore became a contour of a smooth field.
- **Steep riverbeds** cut as flat discs. Each cell now cuts a sloped capsule along the line to the next one.
- **The rim of a high pool,** a thin wall with a sharp crest that crossed the 1 m grid at an angle, with teeth of more than 1 m. `round_rims` gives the crest a radius of 3 m.
- **Banks behind a shore,** where the wall copied the steps of the first dry row. `soft_banks` lets the bank rise in a smooth curve.
- **Rock ledges** steeper than one sample can hold. The code limits the slope of a face.
- **The lip of a cave mouth.** The ground and the cave air join over 1.8 m.
- **The foot of rock forms,** where a rounded foot was one row of triangles. The walls now go straight in, and the color is blended instead.

The rule behind all of them: a shape needs a width of at least two or three samples in every direction, or it must be drawn another way, as its own mesh or as color.

## Touching and torn sheets

Surface nets give one vertex to each voxel. Two sheets that pass through one voxel share it and touch along an edge, which gives four triangles on one edge and flickering light. `split_saddles` changes one corner before meshing (rule `cave_double_face`). An edge with only one triangle is a hole (rule for open edges). The theory is in [[Cracks and seams in generated meshes|Background/Cracks and seams in generated meshes]].

## Water that breaks its own rules

Levels can fail even when the shapes agree:

- **Water over a low bank.** The banks are raised as part of the channel, not repaired later.
- **A leak through a gap.** The drainage runs on 2 m cells and misses a narrow gap. A small window around each lake is filled again on the 1 m grid.
- **Ground that changed later.** A stream bed or a pit cuts the shore. `Water::settle` runs when the ground is final.
- **A river mouth in a lake.** A river dug its bed as if no lake was there. `shallow_arms` corrects the lake floor.
- **Two waters of different color.** The colors mix by the distance through the water from the line where they meet. A circle around the last river sample gave a square edge.

## Blocked and floating things

- **Closed tunnels** came from rock forms that were checked before the tunnels were bent. The check now runs last (`cave_way_closed`).
- **Loose pieces** come from noise that cuts a neck. The mesh code finds the connected parts and removes those that do not reach the ground.
- **Props under or over the ground** came from terrain changes. `drop_bad_fit` leaves out a rock whose top is under the ground.

## Seams in light and color

Two surfaces can meet exactly and still show a line. At a cave mouth, the cave mesh takes the normal and the color of the terrain along the line. At the foot of a rock form, the rock part of the color falls to zero. The large shadows of the hills come from one map (`sun_map.rs`), which starts a little before the shadow of the renderer ends and covers its jagged edge. The code walks over the map once, away from the sun, and keeps the height of the shadow line. The general method is on [[Horizon maps and sky visibility|Background/Horizon maps and sky visibility]].

## Changes that move everything

A repair of the ground can move a river, a cave or a boulder field in another place, and bring a new fault there. [[How a zone is made|Broken Friends/How a zone is made]] describes the order of the steps and how the caves were made steady. After a change of the ground, look at the audit of 50 seeds and not only at the place that was repaired.

## Finding the cause

These habits come from the comments in the code and from the rows of the plan:

1. Name the seed, the recipe (plain or seeded) and the place, as in "plain seed 6 at (-158, -181)".
2. Ask which part is the source of the wrong edge, and which other part also computes it.
3. Fix the source. Do not hide the edge, unless a skirt under another surface is the design.
4. Add or tighten an audit rule that finds the fault without a picture.
5. Run 50 plain and 50 seeded zones, and lower the gate.

## Related pages

- [[Rivers and falls as one shape|Broken Friends/Rivers and falls as one shape]]
- [[Cave shapes in code|Broken Friends/Cave shapes in code]]
- [[Rock forms|Broken Friends/Rock forms]]
- [[Playtest recorder and autoplay|Broken Friends/Playtest recorder and autoplay]]
- [[Marching squares and marching cubes|Background/Marching squares and marching cubes]]

## Sources

The game repo `nowmichaelclark/brokenfriends` at commit 624ba12: `audit/mod.rs`, `audit/water.rs`, `audit/caves.rs`, `channel.rs`, `highlands.rs`, `fall_site.rs`, `crags.rs`, `cave_mesh.rs`, `caves/mouths.rs`, `caves/field.rs`, `rivers.rs`, `water_mesh.rs`, `sun_map.rs`, `scatter.rs` and `rocks/mod.rs` in `rust/worldgen/src/`; `game/systems/water.md`, `game/systems/caves.md` and `game/systems/rocks.md`; `plan/variety.md`; rows S-259 and S-262 in `plan/rows.md`.
