# Memory allocation for games

---

In game programming, **memory allocation** covers the ways a game gets memory for its objects while it runs and gives that memory back. A general-purpose heap allocator can be slow, and on machines with little memory its free space can break into many small holes. Games therefore often use special allocators that suit how their data lives: pools of objects of one kind, arenas that are cleared all at once, and allocators whose memory lasts for a single frame.

Languages with a garbage collector add another concern. The collector reclaims memory that nothing refers to any more, but its work can pause the game and cause a visible hitch. Engines that use a collector, such as Unity, offer ways to spread that work over several frames or to turn the collector off for a short time, and many games avoid creating garbage in their main loop at all.

**Contents**

- 1 The problem
  - 1.1 Cost of allocation
  - 1.2 Fragmentation
- 2 Object pools
  - 2.1 Free lists
  - 2.2 A full pool
- 3 Arenas and bump allocation
- 4 Per-frame allocators
- 5 Garbage collection
- 6 See also
- 7 References

## The problem

### Cost of allocation

Robert Nystrom writes in his book *Game Programming Patterns* that allocating memory can be slow, so games manage it with care. An object pool hands the program many small objects while the system's memory manager sees only one large block, set aside once.[1] Unity's documentation for its allocators of unmanaged memory makes the same point from the other side: its allocator for memory with no fixed lifetime is the slowest of its standard allocators, and slower than its allocators for temporary memory.[2]

### Fragmentation

Fragmentation happens when the free memory of a heap is split into many separate pieces. Nystrom describes how a heap can hold enough free memory in total for a request and still fail it, because no single free piece is large enough. Over a long run, the heap can turn into what he calls a foam of open holes. The problem matters most on consoles and mobile devices, where memory is tight. Nystrom writes that most console makers require soak tests, in which a game runs in demo mode for days, and that a crash in such a test can stop a game from shipping.[1]

## Object pools

An object pool is a fixed set of objects of one kind that the game creates up front and then reuses. Instead of allocating and freeing each object, the game marks a pooled object as in use or not in use. Because every object comes from the one block that the pool owns, creating and destroying objects does not fragment the heap.[1]

### Free lists

Finding an unused object by scanning the whole pool takes time that grows with the pool. Nystrom shows a faster method, the free list: each unused object stores a pointer to the next unused one, in memory that a live object would use for its own data. The pool keeps a pointer to the first unused object, so taking an object and returning one each take constant time, and the list needs no extra memory.[1]

### A full pool

A pool holds only a fixed number of live objects, so the code must decide what to do when it is full. Nystrom lists several choices: size the pool so that it never fills, skip the new object when players would not notice, replace an existing object such as the quietest sound, or let the pool grow. A pool that is too small causes failures, and one that is too large wastes memory that other systems could use. Every slot must also be large enough for the largest object it may hold, and a reused object is not cleared on its own, so a missed field can carry stale data from its last use.[1]

## Arenas and bump allocation

An arena, or region, gets one large block of memory and hands out pieces of it, then frees everything at the same time. The Rust crate bumpalo, version 3.20, describes the simplest form, bump allocation. The arena keeps a pointer into its current block. To allocate, it checks that enough room remains and moves the pointer forward by the size of the object, and when the block is full it gets a new block from the system allocator.[3]

A bump arena cannot free a single object. It frees all of its objects together by moving the pointer back to the start of its memory, which bumpalo describes as an extremely fast operation. Its documentation suits it to phase-oriented work, in which a group of objects is created during one phase of a program, used together and then dropped together. Because the whole arena is reset at once, bumpalo does not run the cleanup code (the `Drop` implementations) of the objects inside it unless the program wraps them in its own box type.[3]

## Per-frame allocators

Games run in frames, and much of the memory a frame needs is not needed by the next one. A per-frame allocator gives out such memory and discards it all when the frame ends, so the code never frees it item by item. Unity's `Temp` allocator works this way. Its documentation calls it the fastest of Unity's allocators, a stack-style allocator for small, short-lived allocations that cannot cross a frame boundary. Each frame, the main thread creates a `Temp` allocator and frees it whole at the end of the frame, and each job thread does the same at the end of its job.[2]

The same documentation describes a linear allocator, `TempJob`, for larger temporary memory that passes from job to job. A program must free each `TempJob` allocation within four frames of creating it. Unity warns about a later free but does not free the memory on its own. When the space set aside for `Temp` or `TempJob` runs out, allocations fall back to overflow allocators.[2]

## Garbage collection

A garbage collector frees memory that the program no longer refers to, so the programmer does not free objects by hand. In Unity, the Mono and IL2CPP scripting back ends use the Boehm-Demers-Weiser collector. In its non-incremental mode, the collector stops the main thread in one long interruption while it processes every object on the managed heap. These pauses show in Unity's profiler as garbage collection spikes, and the documentation says that one may last for hundreds of milliseconds. The collector does not compact the heap, so it does not move objects to close the gaps between them.[4]

Unity's default incremental mode splits the work of a collection over several frames, with shorter interruptions. The documentation states that this does not make collection faster, but lowers the spikes. When a frame rate cap or vertical sync is set, Unity uses the time left over in a frame for collection. The incremental mode has a cost: Unity adds code called write barriers that tell the collector each time a reference changes, and this slows code that changes references. A third mode lets a program turn collection off, which removes the spikes but means memory use never falls. Unity suggests this only for short sections where speed matters most, or for memory that lasts a long time such as level data, followed by turning collection back on.[4]

## See also

- [[Data-oriented design|Background/Data-oriented design]]
- [[Real-time audio programming|Background/Real-time audio programming]]
- [[Voice budget|Background/Voice budget]]

## References

1. Nystrom, Robert. ["Object Pool"](https://gameprogrammingpatterns.com/object-pool.html). *Game Programming Patterns*. Retrieved December 13, 2026.
2. ["Introduction to allocators"](https://docs.unity.com/en-us/engine/6000.7/manual/analysis/performance-memory/collections/allocation/allocator-overview). *Unity 6.7 Manual*. Retrieved December 13, 2026.
3. ["Crate bumpalo"](https://docs.rs/bumpalo). *docs.rs*. Retrieved December 13, 2026.
4. ["Garbage collection modes"](https://docs.unity.com/en-us/engine/6000.7/manual/analysis/performance-memory/managed-memory/incremental-garbage-collection). *Unity 6.7 Manual*. Retrieved December 13, 2026.
