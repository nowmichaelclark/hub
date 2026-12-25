# Particles on a budget

---

In video games, **particles on a budget** covers how to make effects such as smoke, sparks, dust and magic from many small images without overloading a weak processor or graphics processor. A particle system emits small sprites or meshes, moves them over a set lifetime and then retires them. It can run on the central processor or on the graphics processor. Graphics processor systems can handle far more particles, while central processor systems work on more hardware, including older phones.

The number of particles is only part of the cost. Particles are often drawn as transparent, blended images, and where many overlap, the graphics processor shades the same screen pixels again and again, which is called overdraw. Engines offer ways to update and draw particles less often, a pool of reused particles avoids constant memory allocation, and animated textures make a few particles look busier.

**Contents**

- 1 Particle systems
- 2 Processor or graphics processor
- 3 Overdraw
- 4 Updating and culling
- 5 Pooling
- 6 Rich effects from few particles
- 7 See also
- 8 References

## Particle systems

The Godot engine's documentation describes settings that most particle systems share. Each particle lives for a set lifetime in seconds, and when one expires, a new one replaces it. An effect can emit its particles at an even rate, all at once in a burst, or anywhere in between, and a one-shot effect emits them once and stops.[1]

## Processor or graphics processor

Godot has two kinds of particle node. The graphics processor version is the more advanced one and is the default choice. The central processor version is slower with many particles, but Godot's documentation says it may do better on low-end systems and in projects that are limited by the graphics processor. No new features are planned for it.[1] In 3D, the documentation adds that central processor particles work on a wider range of hardware and give better support for older devices and phones, while graphics processor particles can use custom shaders and react to attractor and collision nodes. It reports that graphics processor systems can draw hundreds of thousands of particles on modern hardware, and that a single system typically has anywhere from a couple of hundred to tens of thousands.[2]

The Unity engine makes a similar split. Its documentation describes the built-in Particle System as suited to thousands of particles, which can interact with the engine's physics and which scripts can read and change one by one. The Visual Effect Graph runs on the graphics processor and is suited to millions of particles, but its particles can interact only with elements defined in the graph, such as the depth buffer.[3]

## Overdraw

Arm's guide to best practices for its graphics processors states that overdraw causes excess memory bandwidth use, so it must be limited as much as possible. To keep blending correct, transparent meshes must be drawn from back to front after all the opaque ones. Opaque meshes should be drawn front to back, so that the hardware can skip fragments that are hidden. Transparent, blended surfaces defeat some of the hardware's methods for removing hidden work, and so do small triangles. The guide also warns against many small draw calls, such as single points or quads, that are not batched together.[4]

Particles drawn with blending are transparent draws in this sense. Where several layers of an effect, such as a cloud of smoke, cover the same pixels, each layer is shaded again.

## Updating and culling

In Godot, a fixed frame rate for a particle system lets it update less often than the game draws, without slowing the effect itself, and interpolation can smooth the motion between updates. A visibility rectangle marks the area that an effect can reach, and when that rectangle lies outside the view, the engine does not draw the particles. The editor can generate a tight rectangle from the effect. A setting for more accurate timing improves fast or very random particles, but it costs speed, so the documentation suggests using it sparingly in systems with many particles.[1]

## Pooling

Particles are created and retired constantly, so allocating and freeing each one separately can be slow and can fragment memory. Robert Nystrom's book *Game Programming Patterns* uses particles as its example of an object pool, which reuses objects from a fixed array instead. The book warns that on consoles and phones, the total memory may be large while the largest contiguous free region is small, and that a pool helps because the memory manager sees one large allocation made up front. In its example, each particle in the array counts down the frames it has left and is free when the count reaches zero. To find a free slot quickly, dead particles store a pointer to the next free one in their own unused memory, which forms a free list and lets a new particle be created in constant time.[6]

The book says that a pool's size must be tuned for the game. A pool that is too small runs out, and one that is too large wastes memory that other features could use. When the pool is full, a game can size it so that this never happens, skip the new particle, kill an existing one to make room, or grow the pool. For particles, the book's example simply does not create the new one.[6]

## Rich effects from few particles

An effect can look busier than its particle count suggests. Unity's texture sheet animation treats a texture as a grid of small images and plays them as frames of animation over each particle's lifetime. Its documentation gives flickering flames and insects that seem to flap their wings as examples, and it notes that animated particles add energy to effects in which the particles form one mass, such as a cloud. Choosing a random row of frames for each particle breaks up visible regularity, and flipping the texture adds variety without new images.[5]

## See also

- [[Drawing only what changed|Background/Drawing only what changed]]
- [[Seeded randomness|Background/Seeded randomness]]
- [[Caches on budget ARM chips|Background/Caches on budget ARM chips]]
- [[Memory allocation for games|Background/Memory allocation for games]]
- [[Depth testing and overdraw|Background/Depth testing and overdraw]]
- [[Real-time water rendering|Background/Real-time water rendering]]

## References

1. ["Particle systems (2D)"](https://docs.godotengine.org/en/stable/_sources/tutorials/2d/particle_systems_2d.rst.txt). *Godot Engine documentation*. Retrieved December 13, 2026.
2. ["Particle systems (3D)"](https://docs.godotengine.org/en/stable/_sources/tutorials/3d/particles/index.rst.txt). *Godot Engine documentation*. Retrieved December 13, 2026.
3. ["Choosing your particle system"](https://docs.unity.com/en-us/engine/6000.7/manual/visual-effects/particle-systems/choosing-your-particle-system). *Unity Manual* (6000.7). Unity Technologies. Retrieved December 13, 2026.
4. *Arm GPU Best Practices Developer Guide* (PDF) (Revision 3.4, Issue 10). Arm. January 31, 2025. [Online](https://documentation-service.arm.com/static/67a62b17091bfc3e0a947695). Retrieved December 13, 2026.
5. ["Texture Sheet Animation module"](https://docs.unity3d.com/2021.2/Documentation/Manual/PartSysTexSheetAnimModule.html). *Unity Manual* (2021.2). Unity Technologies. Retrieved December 13, 2026.
6. Nystrom, Robert. ["Object Pool"](https://gameprogrammingpatterns.com/object-pool.html). *Game Programming Patterns*. Retrieved December 15, 2026.
