# Cheap physics in a large 3D world

---

In game physics, **cheap physics in a large 3D world** is the set of methods that keep the cost of rigid body simulation low when a game has thousands of bodies spread over a wide area. Most of the savings come from not doing work at all. Collision layers and masks tell the engine which kinds of objects can never touch, so it skips those pairs. The broad phase uses bounding boxes in a sorted list, a grid or a tree to find the few pairs that might touch. Bodies that have come to rest are put to sleep and leave the solver until something disturbs them.

Shape choice matters as much. Engine documents rank spheres, boxes and capsules as the cheapest shapes and triangle meshes among the most costly, and they keep mesh shapes for static scenery. Terrain can be a height field, a grid of heights, which cannot hold caves or overhangs, so those need a separate mesh. Ragdoll tools often turn off collision between each part and the part it is jointed to. Large open worlds also load physics only near the player. Horizon Forbidden West, for example, keeps a three-by-three grid of tiles at full detail around the player, gives far tiles no collision, and streams bodies in and out as the player moves.

| **Cheap physics in a large 3D world** | |
|---|---|
| Field | Game physics; collision detection |
| Pair filters | Collision layers and masks; Box2D has 64 categories, Godot 32 layers |
| Broad-phase structures | Sweep and prune; box pruning on a grid; bounding volume trees |
| Rest test | Low speed or energy for a set time; whole islands sleep together |
| Cheapest shapes | Sphere; box; capsule |
| Terrain shapes | Height field; triangle mesh for caves and overhangs |
| Ragdoll default | Jointed parent and child parts do not collide |
| Example | Horizon Forbidden West: tiles of 256 by 256 meters; about 20,000 bodies in active areas |

**Contents**

- 1 Where the time goes
- 2 Collision layers and masks
- 3 The broad phase
  - 3.1 Sweep and prune and box pruning
  - 3.2 Bounding volume trees
- 4 Sleeping bodies
- 5 Shapes
  - 5.1 Simple shapes for props
  - 5.2 Terrain and caves
- 6 Ragdoll self-collision
- 7 Simulating near the player
  - 7.1 Streaming in Horizon Forbidden West
  - 7.2 Precision far from the origin
- 8 See also
- 9 References

## Where the time goes

The broad phase, a form of [[spatial partitioning|Background/Spatial partitioning]], makes a fast, rough collision test with the axis-aligned bounding box (AABB) of each body, a box that is lined up with the world axes and encloses the body's shape.[1] Unity's profiler breaks its physics update into stages, such as the broad phase and the narrow phase, which tests the exact shapes, so that a developer can see which stage is slow.[2] The same Unity tool can show broad-phase boxes and which bodies are asleep, to find colliders that are too complex, pairs that need not interact, and bodies that fail to go to sleep.[2]

Engines try to drop a pair that cannot collide as early as they can, before the costly stages run. NVIDIA's PhysX notes that calling into game code for every pair costs too much, so it filters in several stages. Its cheapest filter drops unwanted pairs at the very start of the pipeline, its usual filter is a small function called a filter shader, and its most flexible filter, a callback into game code, runs only after the broad phase and is the slowest.[3] Unity describes its solver as the part of the engine that settles the motion of joints and the contacts between overlapping bodies, and it runs a set number of solver passes in each physics step.[8]

## Collision layers and masks

A collision layer is a label that says what kind of object a body is, and a mask says which kinds it reacts to. In Godot, each collision object has 32 layers. The layer setting lists the layers that the object is on, and the mask setting lists the layers that it scans for collisions. Every body starts on layer 1. The Godot manual gives the example of a game in which the player must detect both enemies and coins, while enemies and coins ignore each other.[4] Unity keeps the same rules in one table, the Layer Collision Matrix in the physics project settings. A checked box at a row and a column lets those two layers collide, and an empty box stops them.[5] Unity's optimization guide lists the matrix as a way to cut the overhead of collision checks.[6]

Box2D, Erin Catto's physics engine, has 64 collision categories. Each shape belongs to categories and has a mask, and two shapes collide only if the category bits of each pass the mask of the other. Box2D also has a group index. When two shapes have the same group index and it is not zero, the group rule takes the place of the categories and masks: shapes that share a positive index always collide, and shapes that share a negative one never do.[7] Jolt Physics sorts bodies into object layers, and if two object layers are set not to collide, no body in one can touch a body in the other. Its pair filter must be symmetric, so that if layer A collides with layer B, layer B also collides with layer A.[1]

## The broad phase

### Sweep and prune and box pruning

Sweep and prune sorts the bounding boxes of all objects along one axis. Two boxes whose ranges on that axis do not overlap cannot touch, so pairs that are far apart never reach a full test.[8] Unity, which builds on PhysX, offers two other choices. Multibox pruning splits the world into a two-dimensional grid of cells and runs sweep and prune in each cell, which Unity says often helps a flat world with many objects. The grid has world bounds and a number of cells along the x and z axes, which the developer sets. Automatic box pruning works in the same way, but it computes the bounds and the number of cells by itself. Unity says that it helps large scenes, where one sweep along one axis would find many false pairs.[8]

The PhysX 5.4.1 manual compares these methods. Sweep and prune suits scenes in which many objects sleep, but it can slow down when all objects move or when many are added or removed. Multibox pruning avoids those slowdowns but may be slower when many objects sleep. It also needs regions, which should cover the whole play space with as little empty space as possible, and an object outside every region gets no collision detection. NVIDIA calls automatic box pruning a good default choice. PhysX also has a GPU broad phase, which NVIDIA describes as good when many shapes move or when pairs are added and removed at run time.[3]

### Bounding volume trees

Other engines keep their boxes in a bounding volume hierarchy, a tree in which each node holds a box that encloses all the boxes below it. A query starts at the root and skips every branch whose box it misses. Catto wrote in 2014 that such a dynamic tree must be balanced by rotations, as in an AVL tree. Without them, it can decay into what is in effect a long linked list, which slows ray casts and overlap tests and needs a large stack. He noted that the Bullet engine instead keeps its tree balanced through random removals and insertions.[9]

Jolt's broad phase is a quad tree, a tree whose nodes each have four children, which lets the processor do four of the same math operation with one instruction. The tree is split into broad-phase layers, each with a tree of its own. The documentation suggests only a few such layers, since each extra tree costs time to query and maintain, and a common setup has two layers, one for static bodies and one for moving ones.[1] In the notes to his GDC 2022 talk on Jolt, Jorrit Rouwe explains the split. The tree for static objects is very large but rarely changes. The tree for moving objects is much smaller, but it changes all the time and is rebuilt constantly. Rouwe adds that the rebuild skips parts of the tree that have not changed, since rebuilding the whole tree every frame would cost too much processor time.[10]

## Sleeping bodies

A body that has stopped moving will probably stay still, so engines stop simulating it until something touches it. The PhysX manual describes the test. Each moving body has a wake counter. The counter goes down by the step time while the body's kinetic energy is below a threshold and is reset to a minimum value when the energy rises above it, and once it reaches zero the body may go to sleep. A sleeping body is not simulated. It wakes when an awake body touches it, when it loses a contact, when a body touching it is removed, or when the game sets its velocity, applies a force or moves it.[11] Unity, which uses PhysX, sets one global Sleep Threshold: a body whose kinetic energy divided by its mass falls below it can sleep, and a sleeping body is not updated every frame.[8] Unity warns that a sleeping body may fail to wake if a collider without a rigid body is moved by changing its position directly, and a script can then wake it by hand.[12]

Box2D decides sleep for groups of bodies, not for single bodies. Catto describes a simulation as a graph, with bodies as its nodes and contacts and joints as its edges. Each connected group is an island, and static bodies are left out because many islands can share them. An island sleeps only when every body in it has had low energy for several steps, and a waking body must wake all the bodies that it touches at once, or shapes can overlap and joints can come apart. Catto writes that sleeping bodies leave the solver, which greatly lowers their cost, and that this is a large gain in big game worlds.[13] In Godot, a sleeping body acts like a static body. Turning off its ability to sleep keeps it awake, and the manual warns that this can harm performance.[4]

## Shapes

### Simple shapes for props

Jolt's documentation lists its shapes in order of computing cost, from the sphere and the box through the capsule, the convex hull and compound shapes to the triangle mesh and the height field. It calls the cylinder the least stable shape and suggests another shape where possible.[1] Godot advises primitive shapes for moving bodies and says that they often perform better. For an object of medium complexity, a few convex shapes will likely be faster than one concave shape. Concave shapes, built from the triangles of a mesh, are the slowest and most accurate option, and Godot allows them only on static bodies. The manual also advises using as few shapes as possible and not moving, turning or scaling the shapes inside a body.[14]

Unity's manual says that a mesh collider costs more to process than a sphere, box or capsule. It calls it good practice to give static scenery mesh colliders and to give moving objects compound colliders made of simple shapes. A concave mesh collider can only be static or kinematic, and it collides only with convex colliders, so two concave meshes pass through each other. A convex hull fills in the hollows of a mesh, and a compound of convex shapes keeps them. Unity adds that a mesh that changes shape forces the engine to rebuild its collider each time, so such a mesh is better approximated with simple shapes.[15] PhysX does not accept a triangle mesh, a height field or a plane as a simulation shape on a moving body unless the body is kinematic. A moving triangle mesh needs a signed distance field, and only the GPU pipeline supports one.[3]

### Terrain and caves

A height field describes terrain with only one height value at each point of a regular grid. In PhysX, each sample holds a 16-bit height and two materials, and one special material marks a hole. The surface of a PhysX height field has no thickness, so fast bodies can pass through it unless continuous collision detection is on, a problem covered in [[tunneling and CCD|Background/Tunneling and CCD]].[16]

Sources differ on how much a height field saves over a triangle mesh. The Godot class reference says that its HeightMapShape3D is faster to test against than a concave mesh shape but much slower than a box or other primitive.[17] The PhysX manual says that its height fields use the same contact code as its triangle meshes, so that the two give the same behavior and performance and can replace each other.[16] The format also has a fixed limit. With only one height at each grid point, a height field cannot hold an overhang or a cave. The Godot reference notes that holes can be cut in a height map shape, and that separate meshes with their own collision can add overhangs and caves.[17]

## Ragdoll self-collision

A ragdoll is a set of rigid bodies, one for each main bone, held together by joints. Engines can turn off collision between the two bodies that a joint connects, and some do so by default. In Godot, a joint's setting to exclude its two bodies from collision is on by default.[18] Unity's character joint, which its manual names as useful for ragdolls, has an Enable Collision box that allows the joined bodies to collide when it is checked.[19] Box2D also lets a joint turn collision on or off between the two bodies that it connects.[7]

Jolt uses a group filter, a filter that runs after the bounding boxes overlap, to drop collisions between bodies that a constraint joins. Its group filter table is meant for the parts of one ragdoll.[1] A function in Jolt's ragdoll settings adds such a table to every part and sets it so that no part collides with its parent or its children. If a pose is given, the function also turns off collision between any other two parts that are not farther apart than a set distance in that pose. Other pairs of parts keep their collision.[20] Settings that keep the joints themselves calm are covered in [[ragdoll joints and solver stability|Background/Ragdoll joints and solver stability]]. Unity suggests more solver velocity iterations when ragdolls move too much after a collision.[8]

## Simulating near the player

Unity has a setting for games that need physics only for queries, such as ray casts, and not for simulation. It stops the default physics loop from running, to save the overhead.[6]

### Streaming in Horizon Forbidden West

Horizon Forbidden West uses Jolt, and Rouwe's talk describes how the game handles physics in its world. The world is divided into streaming tiles of 256 by 256 meters (840 by 840 ft), and the player is always inside a three-by-three grid of tiles at full detail. Tens of scenes and 28 tiles are active at any time, with about 20,000 bodies among them. A scene becomes active when the player comes within a set radius of it, close enough to interact with it, and all collision under the scene's encounter area is then sure to be loaded. Far tiles keep only low-detail graphics, with no collision at all. Many objects are therefore added to and removed from the broad phase as the player travels, and Rouwe says that a body can be removed from the tree in about 0.5 microseconds on PS4. The game moved from the 30 Hz physics of the studio's earlier games to two steps of 60 Hz (see [[fixed timesteps|Background/Fixed timesteps]]), and Rouwe reports that a full physics update still took 30 percent less time than before.[10]

### Precision far from the origin

Jolt uses 32-bit floating-point numbers by default, and their precision drops with distance from the origin of the world. Its documentation says that they are precise enough if all simulation stays within about 5 kilometers (3.1 mi) of the origin. For larger worlds, Jolt can be built with double-precision positions, and the documentation says that this makes the simulation about 5 to 10 percent slower.[1] Catto reported in 2024 that Box2D 3.0 runs well in worlds up to about 20 kilometers (12 mi) across. Beyond that, he wrote, a game must move the world back toward the origin or use double precision. He also reported that version 3.0 was more than twice as fast as version 2.4 in his tests, and he credited [[data-oriented design|Background/Data-oriented design]] and the use of SIMD instructions.[21]

## See also

- [[Active ragdolls|Background/Active ragdolls]]
- [[Floating-point determinism|Background/Floating-point determinism]]
- [[Threads on phones|Background/Threads on phones]]
- [[Verlet and position-based dynamics|Background/Verlet and position-based dynamics]]
- [[Buoyancy and drag in game physics|Background/Buoyancy and drag in game physics]]
- [[Height queries on terrain|Background/Height queries on terrain]]
- [[Jolt Physics in Godot|Background/Jolt Physics in Godot]]

## References

1. ["Architecture of Jolt Physics"](https://jrouwe.github.io/JoltPhysics/). *Jolt Physics documentation*. Retrieved December 19, 2026.
2. ["Optimize physics performance"](https://docs.unity.com/en-us/engine/6000.7/manual/physics-section/physics-overview/physics-optimization). *Unity 6.7 Manual*. Unity Technologies. Retrieved December 19, 2026.
3. ["Rigid Body Collision"](https://nvidia-omniverse.github.io/PhysX/physx/5.4.1/docs/RigidBodyCollision.html). *PhysX 5.4.1 documentation*. NVIDIA. July 23, 2024. Retrieved December 19, 2026.
4. ["Physics introduction"](https://github.com/godotengine/godot-docs/blob/master/tutorials/physics/physics_introduction.rst). *Godot Engine documentation*. GitHub. Retrieved December 19, 2026.
5. ["Layer-based collision detection"](https://docs.unity.com/en-us/engine/6000.7/manual/physics-section/physics-overview/collision-section/collision-detection/layer-based-collision). *Unity 6.7 Manual*. Unity Technologies. Retrieved December 19, 2026.
6. ["Optimize the physics system for CPU usage"](https://docs.unity.com/en-us/engine/6000.7/manual/physics-section/physics-overview/physics-optimization/cpu). *Unity 6.7 Manual*. Unity Technologies. Retrieved December 19, 2026.
7. ["Simulation"](https://box2d.org/documentation/md_simulation.html). *Box2D documentation*. Retrieved December 19, 2026.
8. ["Physics project settings reference"](https://docs.unity.com/en-us/engine/6000.7/manual/unity-editor/editor-settings-reference/comp-manager-group/class-physics-manager). *Unity 6.7 Manual*. Unity Technologies. Retrieved December 19, 2026.
9. Catto, Erin (August 7, 2014). ["Balancing Dynamic Trees"](https://box2d.org/posts/2014/08/balancing-dynamic-trees/). *Box2D*. Retrieved December 19, 2026.
10. Rouwe, Jorrit (2022). ["Architecting Jolt Physics for Horizon Forbidden West"](https://jrouwe.nl/architectingjolt/ArchitectingJoltPhysics_Rouwe_Jorrit_Notes.pdf). Slides with speaker notes from a talk at GDC 2022. Retrieved December 19, 2026.
11. ["Rigid Body Dynamics"](https://docs.nvidia.com/gameworks/content/gameworkslibrary/physx/guide/Manual/RigidBodyDynamics.html). *NVIDIA PhysX SDK Guide*. NVIDIA. Retrieved December 19, 2026.
12. ["Introduction to rigid body physics"](https://docs.unity.com/en-us/engine/6000.7/manual/physics-section/physics-overview/rigidbody/rigidbodies-overview). *Unity 6.7 Manual*. Unity Technologies. Retrieved December 19, 2026.
13. Catto, Erin (October 8, 2023). ["Simulation Islands"](https://box2d.org/posts/2023/10/simulation-islands/). *Box2D*. Retrieved December 19, 2026.
14. ["Collision shapes (3D)"](https://github.com/godotengine/godot-docs/blob/master/tutorials/physics/collision_shapes_3d.rst). *Godot Engine documentation*. GitHub. Retrieved December 19, 2026.
15. ["Introduction to Mesh colliders"](https://docs.unity.com/en-us/engine/6000.7/manual/physics-section/physics-overview/collision-section/collider-shapes/mesh-colliders/introduction). *Unity 6.7 Manual*. Unity Technologies. Retrieved December 19, 2026.
16. ["Geometry"](https://nvidia-omniverse.github.io/PhysX/physx/5.4.1/docs/Geometry.html). *PhysX 5.4.1 documentation*. NVIDIA. Retrieved December 19, 2026.
17. ["HeightMapShape3D"](https://github.com/godotengine/godot-docs/blob/master/classes/class_heightmapshape3d.rst). *Godot Engine class reference*. GitHub. Retrieved December 19, 2026.
18. ["Joint3D"](https://github.com/godotengine/godot-docs/blob/master/classes/class_joint3d.rst). *Godot Engine class reference*. GitHub. Retrieved December 19, 2026.
19. ["Character Joint component reference"](https://docs.unity.com/en-us/engine/6000.7/manual/physics-section/physics-overview/joints-section/class-character-joint). *Unity 6.7 Manual*. Unity Technologies. Retrieved December 19, 2026.
20. ["RagdollSettings Class Reference"](https://jrouwe.github.io/JoltPhysics/class_ragdoll_settings.html). *Jolt Physics documentation*. Retrieved December 19, 2026.
21. Catto, Erin (August 9, 2024). ["Releasing Box2D 3.0"](https://box2d.org/posts/2024/08/releasing-box2d-3.0/). *Box2D*. Retrieved December 19, 2026.
