# Entity component systems

---

An **entity component system** (ECS) is a way to organize the objects of a game in which an entity is only an identifier, components are plain data attached to it, and systems are code that runs over every entity with a given set of components. Keeping data apart from code lets a library store each kind of component in tightly packed arrays, so that a system can walk through thousands of objects with few cache misses.

ECS libraries mostly store components in one of two ways. Archetype storage, used by Unity's Entities package and by Flecs, groups entities that have exactly the same set of components and keeps them together, which is fastest to iterate but makes adding or removing a component costly. Sparse set storage, used by EnTT, keeps one packed pool for each component type, which makes adding and removing cheap. The Bevy engine offers both and lets each component choose. Godot's lead developer has argued that most games have too few objects to need an ECS at all.

**Contents**

- 1 Entities, components and systems
- 2 Archetype storage
- 3 Sparse set storage
- 4 Libraries
  - 4.1 EnTT
  - 4.2 Flecs
  - 4.3 Bevy
- 5 When an ECS helps
- 6 See also
- 7 References

## Entities, components and systems

Unity's Entities package describes an entity as a unique identifier, a lightweight alternative to its usual GameObject. An entity has components that hold data about it, and it contains no code. Entities are units of data that systems process.[1] A game might give a bullet a position component and a velocity component, and a movement system would then update the position of every entity that has both.

## Archetype storage

In Unity's Entities package, an archetype is the identifier for all the entities in a world that have the same combination of component types. Entities are stored in chunks of 16 KiB, each holding entities of one archetype, and the number of entities that fit in a chunk depends on the number and size of that archetype's components. When a game adds a component to an entity or removes one, the entity moves to the archetype that matches its new set of components, which the engine creates if it does not exist yet. The documentation warns that moving entities often is resource-intensive and reduces performance. It also notes that the set of archetypes tends to settle early in a program's life, so queries over them can be cached.[2]

Unity calls such operations structural changes. Creating or destroying an entity, adding or removing a component and setting a shared component value are all structural changes, but setting an ordinary component's value is not, since the entity does not need to move. Structural changes run only on the main thread, and making one forces a sync point, where the main thread waits for every job scheduled so far, which keeps the game from using all of its worker threads. The documentation names structural changes as the main cause of sync points.[3]

Flecs describes its own storage as cache-friendly archetype storage in a structure-of-arrays layout, one array for each component.[4]

## Sparse set storage

EnTT, a C++ library, is built on sparse sets. Each pool holds all the instances of one component type together with the entities that have it, and the library rearranges the pool's items to keep its arrays tightly packed. Its sparse arrays are split into pages to avoid wasting memory.[5]

A system that needs several components has to match entities across several pools. EnTT's views over several component types do this by iterating along the smallest of the pools involved. A view over a single component type is the fastest case, and the documentation says that nothing is as fast, since it simply walks a packed array. For hot paths, EnTT offers groups, which may own component types and rearrange their pools to speed up iteration. The more components a group owns, the faster it is to iterate.[5]

## Libraries

### EnTT

EnTT describes itself as a header-only C++ library for game programming that needs a compiler with C++20 support. Besides its ECS, it includes runtime reflection, signals and resource management, and it is released under the MIT license. Its README lists Mojang's Minecraft among the projects that use it. The README claims that the library is faster than its competitors, but it gives no comparison of its own and points readers to an outside benchmark project.[6]

### Flecs

Flecs is an ECS with a C99 core and a C++17 interface. Its README says that it can process millions of entities every frame. It supports relationships between entities, a query language with joins, systems arranged into pipelines, multithreading, reflection and a web-based Explorer for watching a running game. The README lists the games Tempest Rising and Territory Control 2 among its users.[4]

### Bevy

Bevy is a game engine written in Rust. Its components are stored in tables by default, which suit iterating in queries, and a component can instead be marked for sparse set storage, which suits components that are added and removed often.[7] Bevy's documentation describes tables as contiguous columns of memory optimized for fast iteration, and sparse sets as mappings from entities to components optimized for random lookup and regular insertion and removal.[8]

## When an ECS helps

In 2021, Godot's lead developer, Juan Linietsky, explained why Godot does not use an ECS. He wrote that an ECS helps when a game has very many similar objects, because their component data can sit in contiguous memory, and that city builders, sandboxes and some strategy games that run logic for tens of thousands of objects benefit. He also wrote that most games have only hundreds of objects at most, so this kind of cache optimization is often unneeded. For the games that do need it, he suggested calling Godot's low-level servers directly instead of adopting a full ECS.[9]

A small 2D game with a few hundred sprites rarely falls into the first group. Where one kind of object is numerous, such as bullets or particles, the ideas of [[data-oriented design|Background/Data-oriented design]] can be applied to that kind alone, without an ECS for the whole game.

## See also

- [[Caches on budget ARM chips|Background/Caches on budget ARM chips]]
- [[Memory allocation for games|Background/Memory allocation for games]]
- [[Particles on a budget|Background/Particles on a budget]]

## References

1. ["Entities overview"](https://docs.unity.cn/Packages/com.unity.entities@1.0/manual/concepts-intro.html). *Entities* (1.0). Unity Technologies. Retrieved December 15, 2026.
2. ["Archetypes concepts"](https://docs.unity3d.com/Packages/com.unity.entities@1.4/manual/concepts-archetypes.html). *Entities* (1.4). Unity Technologies. Retrieved December 15, 2026.
3. ["Structural changes concepts"](https://docs.unity3d.com/Packages/com.unity.entities@1.3/manual/concepts-structural-changes.html). *Entities* (1.3). Unity Technologies. Retrieved December 15, 2026.
4. Mertens, Sander. ["Flecs"](https://github.com/SanderMertens/flecs). README. GitHub. Retrieved December 15, 2026.
5. ["Crash Course: entity-component system"](https://github.com/skypjack/entt/blob/master/docs/md/entity.md). *EnTT* documentation. GitHub. Retrieved December 15, 2026.
6. ["EnTT"](https://github.com/skypjack/entt). README. GitHub. Retrieved December 15, 2026.
7. ["Component"](https://docs.rs/bevy/latest/bevy/prelude/trait.Component.html). *bevy* (0.20.1). Docs.rs. Retrieved December 15, 2026.
8. ["bevy_ecs::storage"](https://docs.rs/crate/bevy_ecs/latest/source/src/storage/mod.rs). *bevy_ecs* (0.20.1) source. Docs.rs. Retrieved December 15, 2026.
9. Linietsky, Juan (February 26, 2021). ["Why isn't Godot an ECS-based game engine?"](https://godotengine.org/article/why-isnt-godot-ecs-based-game-engine/). *Godot Engine*. Retrieved December 15, 2026.
