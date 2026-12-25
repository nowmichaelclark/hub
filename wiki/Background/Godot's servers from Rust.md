# Godot's servers from Rust

---

**Godot's servers from Rust** covers drawing and simulating many objects in the Godot 4 engine by calling its low-level servers directly from Rust code through godot-rust, instead of creating a node for each object. Godot's scene system of nodes is built on servers for rendering, physics and audio, and a game can skip the nodes and ask the servers to create objects itself. Each object is then known only by an opaque handle that the game must free by hand.

Godot's documentation says that nodes are fine for most projects, and that servers help only when tens of thousands of objects must be processed every frame. For many copies of the same mesh, a MultiMesh already draws thousands of instances in one draw call and needs no server code. Servers also bring their own costs: manual memory management, no reading back of results without a stall, and no gain at all if the graphics processor is already the bottleneck.

**Contents**

- 1 Servers and the scene system
- 2 RIDs
- 3 Drawing through the RenderingServer
- 4 Physics through the PhysicsServer3D
- 5 Calling servers from Rust
- 6 MultiMesh
- 7 When servers pay off
- 8 See also
- 9 References

## Servers and the scene system

Godot's documentation explains that its scene system sits on top of servers, which can be used directly. The RenderingServer handles graphics, the PhysicsServer3D and PhysicsServer2D handle physics, and the AudioServer handles audio. Nodes add a layer of complexity: they run slower than simple interfaces called directly, they cannot be controlled from several threads, and they use more memory. The documentation adds that this rarely matters, but it can become a bottleneck with tens of thousands of instances that must be processed every frame, and that servers are the way around it.[1]

The RenderingServer's class reference calls it the backend for everything visible, on which the whole scene system mounts. Bypassing the scene system can improve performance where the scene system is the bottleneck, but not otherwise, for instance when the graphics processor is already fully used.[2]

## RIDs

Almost every server function takes a resource ID, or RID, an opaque handle to an object inside the server. RIDs are allocated and freed by hand. Unlike Godot's resources, they are not reference-counted, so a game must keep its own reference to a resource such as a texture or mesh while a server uses it, or the resource and its RID may be erased. The documentation also advises against controlling the RIDs of objects that already belong to nodes, and recommends creating new objects through the server instead.[1]

## Drawing through the RenderingServer

In 3D, every visible object in the RenderingServer is made of a resource, such as a mesh, a light or a particle system, and an instance that places it. The instance must be given the resource as its base and attached to a scenario, the server's picture of the world, before it shows. In a running game, the scenario of the scene tree can be taken from any 3D node's world. In 2D, every visible object is a canvas item, which must hang below a canvas attached to a viewport. Functions for 2D start with `canvas_`.[2]

Godot's documentation walks through both cases. A 2D sprite is a canvas item created by the server, parented to a node's canvas item, given a texture rectangle and then moved by setting its transform. Its transform can change without redrawing, but changing what it draws means clearing the item and adding its shapes again. A 3D mesh is an instance created by the server, assigned to the scenario of a node's world so that it appears beside the scene's objects, given the mesh as its base and placed by its transform.[1]

The documentation warns that servers run asynchronously for speed, so any server function that returns a value forces them to finish their pending work, which can severely reduce performance. Most server interfaces are designed so that data cannot be read back at all.[1]

## Physics through the PhysicsServer3D

The PhysicsServer3D's class reference describes its objects. A space is a self-contained world for simulation that holds bodies, areas and joints. A shape, such as a sphere or a box, is added to bodies and areas for collision detection, and one shape can be added many times with different offsets. A body can be static, kinematic or rigid, and a force integration callback can customize its physics. These objects need not be tied to nodes. Physics nodes use the server internally: a rigid body node, for example, registers a callback that copies the body's transform from the server to the node on every physics update.[3]

A game that skips nodes does the same work itself. Godot's documentation shows a 2D body created by the server, given a shape, placed in the space of a node's world so that it collides with the scene, and connected through a force integration callback that moves a canvas item whenever the body moves. It says that 3D physics works the same way with the PhysicsServer3D.[1]

## Calling servers from Rust

In godot-rust, Godot's singleton classes provide a `singleton()` function that returns their one instance, and methods are called on that instance.[4] The servers are such singletons. Godot's documentation on threads adds that global singletons are thread-safe, and that the rendering and physics servers can be used from other threads once threaded operation is turned on in the project settings.[5] Godot-rust's own support for threads, however, sits behind an experimental feature with a warned risk of unsoundness.[6]

## MultiMesh

A MultiMesh is often the simpler answer. Its class reference says that drawing thousands of mesh nodes can be slow because each object is sent to the graphics processor and drawn separately, while a MultiMesh draws thousands of instances in a single draw call. The cost is that all its instances are indexed in space as one object, so every instance is always drawn, and the bounding box for visibility must be supplied by the game. A MultiMesh also counts as one object for the limit on lights per object, so once its instances use up the lights, the rest receive no lighting.[7]

Godot's guide to MultiMeshes calls it a single draw primitive that can draw up to millions of objects at once. Since no instance can be culled alone, it suggests several MultiMeshes for different areas of the world. A game can allocate the most instances that it will need and then change how many are visible. For compiled code, a single server call sets the state of every instance from one block of linear memory, which can be filled by several threads and is efficient for the processor's caches.[8]

## When servers pay off

Both Godot's documentation and its lead developer place the line at very large numbers. The guide to servers says that nodes are fine for most projects and servers are for cases such as tens of thousands of instances updated every frame.[1] The guide to MultiMeshes recommends servers for objects in the thousands and says that at hundreds of thousands or millions, none of these approaches is efficient anymore.[8] Juan Linietsky wrote in 2021 that most games have hundreds of objects at most, and that for games with far more, using the servers directly from GDScript, C# or C++ is usually enough without a full entity component system.[9]

## See also

- [[Rust inside Godot|Background/Rust inside Godot]]
- [[godot-rust in depth|Background/godot-rust in depth]]
- [[Entity component systems|Background/Entity component systems]]
- [[Spatial partitioning|Background/Spatial partitioning]]
- [[Procedural meshes in Godot|Background/Procedural meshes in Godot]]

## References

1. ["Optimization using Servers"](https://docs.godotengine.org/en/4.4/tutorials/performance/using_servers.html). *Godot Engine documentation* (4.4). Retrieved December 15, 2026.
2. ["RenderingServer.xml"](https://github.com/godotengine/godot/blob/4.4-stable/doc/classes/RenderingServer.xml). *Godot* class reference source (4.4-stable). GitHub. Retrieved December 15, 2026.
3. ["PhysicsServer3D.xml"](https://github.com/godotengine/godot/blob/4.4-stable/doc/classes/PhysicsServer3D.xml). *Godot* class reference source (4.4-stable). GitHub. Retrieved December 15, 2026.
4. ["Calling functions"](https://godot-rust.github.io/book/godot-api/functions.html). *The godot-rust book*. Retrieved December 15, 2026.
5. ["Thread-safe APIs"](https://docs.godotengine.org/en/4.4/tutorials/performance/thread_safe_apis.html). *Godot Engine documentation* (4.4). Retrieved December 15, 2026.
6. ["Crate godot"](https://docs.rs/godot/latest/godot/). *godot* (0.5.6). Docs.rs. Retrieved December 15, 2026.
7. ["MultiMesh.xml"](https://github.com/godotengine/godot/blob/4.4-stable/doc/classes/MultiMesh.xml). *Godot* class reference source (4.4-stable). GitHub. Retrieved December 15, 2026.
8. ["Optimization using MultiMeshes"](https://docs.godotengine.org/en/4.4/tutorials/performance/using_multimesh.html). *Godot Engine documentation* (4.4). Retrieved December 15, 2026.
9. Linietsky, Juan (February 26, 2021). ["Why isn't Godot an ECS-based game engine?"](https://godotengine.org/article/why-isnt-godot-ecs-based-game-engine/). *Godot Engine*. Retrieved December 15, 2026.
