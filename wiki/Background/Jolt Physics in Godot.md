# Jolt Physics in Godot

---

**Jolt Physics in Godot** is the built-in link between the Godot game engine and Jolt, an open-source 3D physics engine by Jorrit Rouwe. Godot 4.4 added it as an alternative to the older Godot Physics engine, and it has been the default for new 3D projects since Godot 4.6. Games use the same nodes and server calls with either engine, but the results, the settings and the limits differ. Jolt has its own group of project settings for contacts, solver steps, queries and memory.

Some of the surprises come from places where the two engines read the same data in different ways. Jolt ignores some joint properties, rounds the corners of shapes instead of growing them, and reports ray-cast faces only on request. Terrain and cave meshes have rules of their own: a height map can hold holes, but a grid that is not square is turned into a slower triangle mesh. Jolt also works with fixed limits on bodies, pairs and contacts, and contacts past a limit are dropped with one warning in the log.

**Contents**

- 1 History
- 2 Differences from Godot Physics
  - 2.1 Joints
  - 2.2 Collision margins
  - 2.3 Contacts and queries
- 3 Terrain and mesh shapes
  - 3.1 Height maps
  - 3.2 Triangle meshes
  - 3.3 Ghost collisions
- 4 Character movement
- 5 Limits and warnings
- 6 Threads
- 7 Debugging
- 8 See also
- 9 References

## History

Rouwe began Jolt in 2014 as a spare-time project. It later replaced another engine at Guerrilla Games, where game code on many threads had to wait for one lock around the physics world. Rouwe reported that in *Horizon Forbidden West* the change cut the memory that physics used while the game ran by 25 percent, and that the total time of the physics update fell by 30 percent although it ran at a higher rate.[1]

Jolt first came to Godot as an extension. Godot 4.4 built it into the engine, and the extension went into maintenance mode.[2] Phoronix reported in January 2026 that Godot 4.6 uses Jolt by default, after the experimental option in 4.4.[3] The class reference limits this to projects that are created in 4.6 or later. The setting `physics/3d/physics_engine` still has a value called DEFAULT, and in 4.7.1 that value means Godot Physics, so a project that should run on Jolt has to name it.[4] A change of engine takes effect after the editor restarts.[2]

## Differences from Godot Physics

### Joints

The joint nodes of Godot do not match Jolt's own joints exactly, so several properties have no effect. On a hinge these are `bias`, `softness` and `relaxation`. On a cone twist joint they are the same three, and on a generic six-degrees-of-freedom joint the softness, restitution, damping and `erp` of the limits. Godot prints a warning when one of them is set to anything but its default.[2] [[Ragdoll joints and solver stability|Background/Ragdoll joints and solver stability]] covers how joints fail and what keeps them stable.

A joint with only one body is fixed to the world. Godot Physics always treats the given body as `node_a`, while Jolt treats it as `node_b`, which changes the frame in which the joint limits are measured. A project setting, `joints/world_node`, switches between the two.[2]

### Collision margins

Every 3D shape in Godot has a `margin`. Godot Physics does not use it. Jolt first shrinks a convex shape by the margin and then grows it again by the same amount, which rounds the corners but does not make the shape larger. The setting `collision_margin_fraction`, 0.08 by default, is multiplied by the shortest side of the shape, and the shape's own margin is the upper bound.[2][4] The rounding can give odd collision normals in shape queries. A smaller fraction reduces this, but a margin that is too small also causes bad results.[2]

### Contacts and queries

When two bodies overlap, Godot Physics pushes them apart like a spring, which can overshoot. Jolt corrects only the position and not the speed, so it cannot overshoot but may need more time.[2] By default, one step corrects 20 percent of the error, and an overlap of up to 0.02 meters (0.8 in) is allowed.[4]

Some results are missing until a setting asks for them. A ray cast returns -1 as the index of the face that it hit, and `enable_ray_cast_face_index` turns the index on, at a cost of about 25 percent more memory for triangle meshes. A rigid body that is frozen in kinematic mode does not report contacts with static or other kinematic bodies, and `generate_all_kinematic_contacts` turns them on, at a cost in processor time and memory. The impulse of a contact is only an estimate made ahead of time, and it is accurate only when the two bodies touch nothing else.[2]

## Terrain and mesh shapes

### Height maps

`HeightMapShape3D` stores a grid of heights with one unit between the points, centered on its node. It is faster to test than a triangle mesh but much slower than a simple shape such as a box. A point whose height is NaN, the floating-point value for "not a number", makes a hole in both physics engines, and the class reference suggests such holes as places to insert the meshes of caves and overhangs.[5]

The source code of the Jolt module in Godot 4.7.1 shows three details that the reference leaves out. First, a grid becomes Jolt's own height field only when its width and depth are equal and at least four points. Any other grid is built as a triangle mesh. Second, the triangle builder skips every triangle that touches a NaN point, so one missing point opens up to six triangles around it. Third, the module mirrors the height field along one axis so that each square is split along the same diagonal as in Godot Physics.[6] In Jolt, a body with a height field must be static.[7]

### Triangle meshes

`ConcavePolygonShape3D` holds a plain list of triangles. It is hollow even when the triangles close a volume, it is the slowest shape to test, and the class reference intends it for level geometry on static bodies.[8] Jolt's documentation gives the reason that bodies get stuck in such shapes: a mesh has no clear inside or outside, so it counts as touched only while a triangle crosses the other object, and an object inside the mesh does not know which way is out.[7] By default, triangles collide only on their front side, and `backface_collision` turns on the other side.[8]

Convex shapes are solid, so they also detect an object that is fully inside them. A moving body with hollows can be built from several convex shapes, at a cost in performance.[9] In Jolt, a moving mesh ignores other meshes and height fields.[7]

### Ghost collisions

A ghost collision happens when a body slides over a flat surface made of several triangles or boxes, sinks in slightly, and catches on an edge between them. It then stops or jumps up.[7] Jolt has two defenses. The first marks an edge as inactive when the angle between its two triangles is small, and uses the normal of the triangle instead of the normal of the edge. The second, enhanced internal edge removal, checks the edges at run time from the contact points.[2]

Godot's defaults differ from Jolt's. By default, Jolt treats edges of more than five degrees as active,[7] while Godot sets the threshold to 0.873 radians, which is 50 degrees. In Godot, enhanced edge removal is on for the simulation and for character movement, but off for shape queries such as `cast_motion` and `intersect_shape`. Where it is on, it replaces the angle rule.[4]

Neither method helps at an edge between two separate bodies.[2] Jolt's documentation adds that edges must be shared to be found, so boxes of different size or triangles that meet in a T shape can still catch a body.[7] The troubleshooting page of Godot suggests one combined collider for each group of touching tiles.[10]

## Character movement

Jolt has character classes of its own, with stair stepping and ground sticking,[7] but Godot's `CharacterBody3D` does not call them. In the 4.7.1 source, each motion query runs in three parts. It first pushes the body out of anything that it overlaps. Then it looks for the part of the motion that is free, with a binary search of 4 to 16 steps that aims for a precision of about one millimeter. Last, it collects up to 32 contacts at the place where the motion was blocked.[11]

By default, the push-out runs four times at most, and each pass removes 40 percent of the overlap.[4] When only one contact is involved, 60 percent stays after each pass, so four passes remove about 87 percent. The overlap is measured with the body's safe margin included. The distance of the push is part of the reported travel, so a body that starts inside rock is moved even when it did not ask to move. The search for free motion skips every shape of the moving body that is not convex.[11] [[Character controllers|Background/Character controllers]] explains the method in general.

Motion queries are refused while the physics world is being stepped. Godot then prints the error that `body_test_motion` "must not be called while the physics space is being stepped".[11]

## Limits and warnings

Jolt reserves a fixed amount of memory in advance for the temporary data of a physics step.[2] The settings under `physics/jolt_physics_3d/limits` hold its size and several other limits.[4]

*Some default limits of Jolt in Godot 4.7.1.[4][13]*

| Setting | Default | What happens past the limit |
|---|---|---|
| max_bodies | 10,240 | An error; what follows is undefined |
| max_body_pairs | 65,536 | A warning; some collisions are ignored |
| max_contact_constraints | 20,480 | A warning; some collisions are ignored |
| temporary_memory_buffer_size | 32 MiB | A warning; slower memory is used instead |
| world_boundary_shape_size | 2,000 m | No collision outside the box |

When a pair or contact limit is passed, collisions are ignored at random and bodies pass through each other.[4] Each of these warnings contains the words "exceeded capacity" and is printed only once, however often the limit is passed.[12] The warning for the temporary memory has the same words. No collision is lost there, because the module then takes the memory from the slower general allocator.[13]

Another warning says that the "job system exceeded the maximum number of jobs". A job is one piece of a physics step that a worker thread can run. Jolt's constant for the maximum is 2,048 jobs.[14] The code that prints the warning then waits until finished jobs are free again and goes on, so the step takes longer but no job is dropped. The message calls this a case that should not happen and asks for a report.[15]

## Threads

The Jolt module can run the simulation on a thread of its own, through the setting `physics/3d/run_on_separate_thread`. The documentation calls this experimental because it has had little testing.[2] With the setting on, errors and warnings from the physics server can no longer name the node that caused them, and they show `<unknown>` instead.[4]

Jolt's own guide asks programs to add many bodies in batches, because bodies added one at a time give an inefficient tree for the broad phase, the first rough search for bodies that are close to each other.[7] Godot does this by itself: new bodies wait in two lists, one for awake and one for sleeping bodies, and the module adds each list as one batch at the next physics step or at the next query, whichever comes first.[12] Rouwe's talk says that adding objects to the older engine often caused stalls of 5 to 10 milliseconds. With Jolt, the part of the tree for new bodies was first built on the loading thread.[1] [[Cheap physics in a large 3D world|Background/Cheap physics in a large 3D world]] covers the cost of building shapes.

## Debugging

The source code of a debug build has a function, `dump_debug_snapshot`, that saves a whole physics world to a binary file with the date in its name.[12] The file uses Jolt's own binary format, and Jolt warns that this kind of data is very likely to change between versions of the library. The same build of Jolt gives the same results when the calls that change the world come in the same order.[7] [[Deterministic replays|Background/Deterministic replays]] describes how games use this to repeat a fault.

## See also

- [[Tunneling and CCD|Background/Tunneling and CCD]]
- [[Ragdolls and dismemberment in 3D|Background/Ragdolls and dismemberment in 3D]]
- [[Godot's servers from Rust|Background/Godot's servers from Rust]]
- [[Surface nets|Background/Surface nets]]
- [[Height queries on terrain|Background/Height queries on terrain]]

## References

1. Rouwe, Jorrit (2022). ["Architecting Jolt Physics for Horizon Forbidden West"](https://jrouwe.nl/architectingjolt/ArchitectingJoltPhysics_Rouwe_Jorrit_Notes.pdf). Slides with speaker notes from a talk at GDC 2022. Retrieved December 25, 2026.
2. ["Using Jolt Physics"](https://docs.godotengine.org/en/stable/tutorials/physics/using_jolt_physics.html). *Godot Engine documentation*. Read from its source in the godot-docs repository, branch 4.7. Retrieved December 25, 2026.
3. Larabel, Michael (January 26, 2026). ["Godot 4.6 Ships Many Improvements For This Leading Open-Source Game Engine"](https://phoronix.com/news/godot-4.6-released). *Phoronix*. Retrieved December 25, 2026.
4. ["ProjectSettings.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/ProjectSettings.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
5. ["HeightMapShape3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/HeightMapShape3D.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
6. ["jolt_height_map_shape_3d.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/modules/jolt_physics/shapes/jolt_height_map_shape_3d.cpp). *Godot Engine source code* (4.7.1). Retrieved December 25, 2026.
7. ["Architecture of Jolt Physics"](https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md). *Jolt Physics documentation*. Retrieved December 25, 2026.
8. ["ConcavePolygonShape3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/ConcavePolygonShape3D.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
9. ["ConvexPolygonShape3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/ConvexPolygonShape3D.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
10. ["Troubleshooting physics issues"](https://docs.godotengine.org/en/stable/tutorials/physics/troubleshooting_physics_issues.html). *Godot Engine documentation*. Read from its source in the godot-docs repository, branch 4.7. Retrieved December 25, 2026.
11. ["jolt_physics_direct_space_state_3d.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/modules/jolt_physics/spaces/jolt_physics_direct_space_state_3d.cpp). *Godot Engine source code* (4.7.1). Retrieved December 25, 2026.
12. ["jolt_space_3d.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/modules/jolt_physics/spaces/jolt_space_3d.cpp). *Godot Engine source code* (4.7.1). Retrieved December 25, 2026.
13. ["jolt_temp_allocator.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/modules/jolt_physics/spaces/jolt_temp_allocator.cpp). *Godot Engine source code* (4.7.1). Retrieved December 26, 2026.
14. ["PhysicsSettings.h"](https://github.com/jrouwe/JoltPhysics/blob/master/Jolt/Physics/PhysicsSettings.h). *Jolt Physics source code*. Retrieved December 25, 2026.
15. ["jolt_job_system.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/modules/jolt_physics/spaces/jolt_job_system.cpp). *Godot Engine source code* (4.7.1). Retrieved December 25, 2026.

*Categories: Physics engines | Game engines | Collision detection*
