# Cave shapes in code

The caves of Broken Friends are **a list of simple shapes that are joined into one field, and meshed only near the camera**. This page describes how the field is put together, how the mesh is made from it, and where the two can differ, from the code of December 25, 2026 (commit 624ba12). The plan and the first build are on [[Caves|Broken Friends/Caves]]. Methods from other games and from research are on [[Procedural caves|Background/Procedural caves]].

## From graph to shapes

`caves/build.rs` makes the graph: a mouth on a hillside, a hall, a chain of chambers down to the bottom, then lobes, side tunnels, loops, sinkholes and more mouths. The graph becomes a list of shapes in `caves/field.rs`:

| Shape | Used for |
|---|---|
| Flattened ball with a flat floor | chambers, lobes, alcoves |
| Capsule with two radii | tunnels, shafts, columns, spikes |
| Upright cylinder | mesas, towers, terraces |
| Flat slab with round edges | bridges and arches |
| Gyroid network | sponge rooms in wild zones |
| Terraces along height lines | rimstone rooms |

The gyroid is explained in [[Gyroids|Background/Gyroids]]. Bridges are chains of slabs, because chains of capsules looked like round logs.

## The order of joining

The value is negative in cave air and positive in rock. The order matters, and each stage has a reason.

1. **Air.** All rooms and tunnels join with a smooth minimum, so a tunnel opens into a room with a round edge ([[Smooth blending of distance fields|Background/Smooth blending of distance fields]]).
2. **Limits.** The result is kept between -12 m and 6 m. The lower limit lets a rock form end in the middle of a huge room with no step in the field.
3. **Rock.** The rock forms join each other with a hard maximum, and then the air with a smooth maximum. A pillar grows out of the floor and the roof with a round foot.
4. **Carved air.** Some clear air is cut again after the rock, for example the space above the rimstone steps.
5. **Crystals and rimstone.** They have flat faces that 1 m voxels would destroy. They get an exact mesh of their own, and the field only holds simple stand-ins.

The ground joins last: `air_value` is the smooth maximum of the open air and the cave air. The blend of 1.8 m wears the lip of a mouth round. A sharp lip made teeth in the mesh.

## The reach rule

A shape counts at a point only if its plain distance there is less than its reach. The rule depends on the point and on nothing else. A single query, a chunk of 34³ samples and a slow loop over all shapes therefore give the same bits, and two chunks agree on the samples that they share. This is what keeps the chunk borders closed ([[Cracks and seams in generated meshes|Background/Cracks and seams in generated meshes]]).

The bumps of the walls make the field steeper than a true distance. The code that casts rays assumes a slope of up to 4 (`RAY_LIPSCHITZ`) and takes shorter steps.

## From field to mesh

A chunk is 32 m wide with voxels of 1 m. [[Surface nets|Background/Surface nets]] mesh the air value.

One repair comes first. If the four corners of a voxel face are air, rock, air and rock in turn, two sheets of wall would touch along one edge. `split_saddles` turns the air corner that is nearest to the surface into rock, so no wall opens. A change can make a new saddle beside it, so the pass repeats. The function reads three extra rings of samples around the chunk, so neighboring chunks make the same repair. The audit found up to 540 such edges on one seed before, and none on 12 seeds afterward.

The water in caves is cut by the same field. At each point of a fine grid, the field gives the distance to the rock at the height of the water, and marching squares cut the surface a little inside the rock (`cave_shore.rs`).

## Open ways

On December 23, 2026 the audit found closed tunnels in 33 of 50 plain zones and 33 of 50 seeded ones. Rock forms and sponge rooms of a cave had filled tunnels that pass through them. The forms did keep clear of the straight line of each tunnel, but the tunnels are bent by noise afterward, and a tunnel of another system can cross the room.

`free_the_ways` now runs after the bends and removes a form that stands in a tunnel, and a sponge room gets a lane for each tunnel. The rule `cave_way_closed` finds none today. The lesson is general: a check for free space belongs after the last step that moves anything.

## Where the field and the mesh differ

One place is open (row S-259): on plain seed 12, the head of the bear was in rock according to the field but not according to the mesh. The camera goes by the mesh, and the probe goes by the field. The code allows several causes, and the page lists them as places to look, not as findings:

- **Resolution.** Anything thinner than a voxel of 1 m can be in the field and missing from the mesh. The mesh is also flat within a voxel where the field bends.
- **Different sets of shapes.** `cave_value` holds every shape. The chunk mesh uses `wall_value`, which leaves out crystals and rimstone, because these have their own mesh. The far mesh leaves out thin rock forms.
- **Repairs.** `split_saddles` changes samples of the mesh and not the field. It only adds rock, so it cannot remove rock that the field has.
- **Two smooth steps.** `in_cave` compares the point with the ground and the cave value on their own. The mesh uses the smooth join of both near a mouth.

A test that asks whether the bear is in rock should read the same source as the collision, or allow an error of about one voxel.

## Related pages

- [[Cave mouths|Broken Friends/Cave mouths]]
- [[Cave light|Broken Friends/Cave light]]
- [[How a zone is made|Broken Friends/How a zone is made]]
- [[Faults in generated zones|Broken Friends/Faults in generated zones]]
- [[Caves in nature|Background/Caves in nature]]

## Sources

The game repo `nowmichaelclark/brokenfriends` at commit 624ba12: `caves/build.rs`, `caves/field.rs`, `caves/forms.rs`, `cave_mesh.rs`, `cave_shore.rs` and `audit/mod.rs` in `rust/worldgen/src/`; `game/systems/caves.md` and `game/systems/cave-rooms.md`; rows S-259 and S-262 in `plan/rows.md`.
