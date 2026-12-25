# Rock forms

**Rock forms** in Broken Friends are the arches, hoodoos, mesas, basalt columns and stranger shapes that stand on the surface of a zone. Each one is a small distance field with its own mesh, and no two are the same. Mikey asked for them on December 20, 2026: rock made from math and not from models, with much variety between worlds. This page describes the code of December 25, 2026 (commit 624ba12). The real landforms are on [[Rock landforms in nature|Background/Rock landforms in nature]], and other methods on [[Procedural rock formations|Background/Procedural rock formations]].

## What a form is

A form is built in four stages (`rocks/sdf.rs`).

1. **Parts.** A few ellipsoids, rounded boxes, cones or rings are joined with a smooth union. Holes are cut with a smooth difference.
2. **Bend.** Noise moves the point before the parts read it, so straight parts become uneven.
3. **Surface.** Noise moves the surface in and out, and soft layers are cut back.
4. **Joints.** Grooves run along the borders of [[Voronoi cells|Background/Voronoi diagrams]], so the rock looks split into blocks.

The weather may cut at most a quarter of the thinnest part of a form. A narrow neck therefore stays whole, and no top is left floating.

There are 25 kinds. Eleven belong to the first set, such as mesa, butte, arch, hoodoos and boulder field. Fourteen came on December 21, 2026, some real, such as basalt columns and yardangs, and some strange, such as a gyroid, a helix and giant ribs. The strange ones stand only in wild worlds.

## One geology for each world

All forms of a zone read one table of layers (`rocks/strata.rs`). The height in the table is the world height plus a tilt and one or two long waves, so a dark band in one form continues in the next. All forms also share one direction for joints and one for the wind.

A mesh with large voxels cannot show a thin layer. The code then reads the average softness over the width of a voxel, which it gets quickly from running sums, and the shader draws the thin layers as color from the same table. This keeps the near mesh, the far mesh and the color in agreement.

## The mesh

Each form has its own grid, which reaches from 2 m under the ground to above its top. After surface nets, every vertex moves along the slope of the field onto the true surface, in two Newton steps of at most 0.6 of a voxel. The voxel steps disappear, and the near and far meshes lie on the same surface.

Basalt columns are not made from voxels. Each column is a closed prism over a Voronoi cell, evened out with Lloyd's method. A hundred columns cost only a few thousand triangles and keep their sharp edges.

A part of a mesh that does not reach under the ground is removed, so no loose piece of noise floats.

## The foot

A first version curved the foot of each form out into the ground. At this voxel size the curve was a single row of steep triangles, with teeth and hard shadows. Now the walls go straight into the ground. The color does the softening: each vertex stores the color of the ground at its place and how much of it is rock, and at the ground line the rock part is near zero.

## Where forms stand

Forms keep away from water, falls, cave mouths, obstacles, the start point, thin cave roofs and each other. They stand inside the circle that the smoke front never enters, so the bear can reach each one. A large kind that finds no place tries again at a smaller size, down to half.

The wildness of the [[recipe|Broken Friends/Zone recipe]] sets the number, from 8 to 16 forms in a plain world to 60 to 100 in an extraordinary one. About four kinds in ten are missing from any world, and one or two kinds are its mark.

## Limits and checks

A zone stays near 290,000 near triangles. When the forms need more, the voxels grow first, and then the last forms are left out. The world audit has twelve rock rules, for example for floating parts, open edges, forms in water and stripes in the shadows at the foot. The stripes remain on a few seeds, where large voxels meet a thin leg.

The speed on the Intel GPU is not measured (row S-258).

## Related pages

- [[Ground scatter|Broken Friends/Ground scatter]]
- [[Climbing|Broken Friends/Climbing]]
- [[Faults in generated zones|Broken Friends/Faults in generated zones]]
- [[Smooth blending of distance fields|Background/Smooth blending of distance fields]]
- [[Gyroids|Background/Gyroids]]

## Sources

The game repo `nowmichaelclark/brokenfriends` at commit 624ba12: the files of `rust/worldgen/src/rocks/`; `game/systems/rocks.md`; row S-258 in `plan/rows.md`.
