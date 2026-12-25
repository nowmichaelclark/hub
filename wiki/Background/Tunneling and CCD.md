# Tunneling and CCD

---

In game physics, **tunneling** is the failure in which a fast or small body passes through a thin one, such as a wall or the ground, because the engine checks for contacts only at separate moments and never sees the two shapes overlap. **Continuous collision detection** (CCD) is the general name for the methods that prevent it. Some methods sweep a body's shape along its path to find the moment of first contact, and they move the body only that far. Others, called speculative contacts, give the solver contacts that have not happened yet, so that it slows the body before the impact. Engines also use smaller timesteps and thicker shapes.

In 3D games the problem arises when a body falls a long way onto terrain, because a height field surface has no thickness, and when bodies meet the thin walls of a cave mesh, which has no clear inside. Each fix has a price. Sweeps cost more as speeds rise and can make a body seem to stop for a moment. Speculative contacts are cheaper, but they can make bodies hit invisible walls or lose their bounce, and bodies that slide over meshes can snag on the seams between triangles. Jolt Physics, the engine behind Godot's Jolt option, offers a choice of two motion qualities, Discrete and LinearCast, and a small speculative contact distance for every body.

| **Tunneling and CCD** | |
|---|---|
| Field | Game physics; collision detection |
| Cause | A body moves farther in one step than the thickness of an obstacle |
| Main fixes | Swept time-of-impact tests; speculative contacts; smaller steps |
| Jolt motion qualities | Discrete (default); LinearCast |
| Jolt speculative contact distance | 0.02 meters by default |
| Side effects | Lost time; ghost collisions; lost bounce; bodies stuck in meshes |
| Talk | Erin Catto, "Continuous Collision", GDC 2013 |

**Contents**

- 1 Definition
- 2 Causes
  - 2.1 Speed and thickness
  - 2.2 Falls onto terrain
  - 2.3 Thin walls and meshes
- 3 Methods
  - 3.1 Time of impact
  - 3.2 Speculative contacts
  - 3.3 Smaller steps and thicker shapes
- 4 Engine settings
  - 4.1 Jolt
  - 4.2 PhysX and Unity
  - 4.3 Godot
  - 4.4 Bepu and Avian
- 5 Costs
- 6 Side effects
  - 6.1 Lost time
  - 6.2 Ghost collisions and snagging
  - 6.3 Bounce and push-out
- 7 See also
- 8 References

## Definition

Most physics engines simulate motion in discrete steps. At the start of each step they look for collisions, and then they move each body by its velocity over the length of the step.[1] A body that moves far enough in one step can start on one side of a thin obstacle and end on the other, so no test ever finds the two overlapping. The documentation of the Avian engine calls this tunneling and gives thin walls and triangle meshes as examples of what bodies pass through.[1] Erin Catto, then a software engineer at Blizzard, described the same bug at GDC 2013 as objects that go through each other or drop out of the world. In his example, a fast ball skips the moment at which it touches the floor, and so it never bounces.[2]

The documentation of bepuphysics2 defines continuous collision detection as a set of techniques that keep bodies from tunneling into or through each other at high speed.[3] Christer Ericson's textbook Real-Time Collision Detection has a section on discrete compared to continuous motion and a section of tests for objects in motion, among them a method called interval halving.[4]

## Causes

### Speed and thickness

The risk grows with the speed of a body and falls with the size of the bodies involved. The Jolt documentation says that discrete steps usually work for large or slow bodies, but that small fast bodies can cross a thin object completely within one step.[5] The Godot class reference says that without CCD the engine can miss small, fast bodies.[6] Catto gives two cases from games. Diablo 3 needed continuous collision because its actions could throw ragdolls and debris at high speed. Tomb Raider: Legend used ray casts, which missed long, narrow shapes, so the game had to limit how stretched a shape could be.[2]

Rotation can also cause tunneling. A long, thin body that spins fast can turn through an obstacle within one step. Jolt warns that such a body can still tunnel in its LinearCast mode.[7]

### Falls onto terrain

Falling bodies gain speed fast. NASA's guide to free fall gives the speed of a dropped body as `V = g t` and the distance it falls as `X = 0.5 g t^2`, where `t` is the time since release and `g` is the acceleration of gravity, about 9.8 meters per second squared (32 ft/s2) at sea level. Drag from the air adds a further force that makes the real motion harder to describe. So the distance that a falling body covers in one physics step grows the longer it falls.[8] The Jolt documentation says its engine is usually stable at 60 steps per second.[5] Jolt limits the linear speed of each body to 500 meters per second (about 1,120 mph) by default.[9]

Terrain is often stored as a height field, a grid of heights. Jolt's height field shape is meant for hilly ground and must be static.[5] The PhysX documentation states that a height field surface has no thickness, so a fast body can tunnel through it when CCD is off. PhysX finds contacts with a height field by the same code that it uses for triangle meshes.[10]

### Thin walls and meshes

Triangle meshes, such as the walls of a cave, have the same weakness, and a cave surface built from a grid by [[surface nets|Background/Surface nets]] is one such mesh. The Jolt documentation explains that a mesh shape has no clear inside or outside, so the engine counts a collision only while one of its triangles crosses the other shape. A body that ends up behind the wall can then stay stuck there, with no way for the engine to tell which direction leads out.[5] The Avian documentation advises developers to make walls thicker than they need to be, and to build solids that dynamic bodies must never pass through from convex pieces in place of triangle meshes.[1]

## Methods

### Time of impact

The time of impact (TOI) is the moment within a step at which two shapes first touch. An engine that has found it can stop the body there, or move it to that moment and simulate the rest of the step in smaller substeps.[2] Catto lists several ways to find the TOI. A ray cast traces a single line, and a linear shape cast moves the whole shape in a straight line but ignores rotation. Conservative advancement moves time forward by an amount that the distance between the shapes and a bound on their motion show to be safe, but Catto notes that it becomes too careful when shapes are close without touching. His own method, bilateral advancement, works only on convex shapes and accepts that it can miss glancing contacts, in which a polygon rotates into contact and back out again within a single step. In Box2D, a TOI test that fails falls back to discrete collision.[2]

### Speculative contacts

A speculative contact is a contact that the engine creates before two bodies touch. Catto describes it as a constraint that limits how fast a body may move toward a contact that could happen in the near future, so that the body slows before the impact.[2] In bepuphysics2, such a contact has a negative depth. The [[solver|Background/Ragdoll joints and solver stability]] handles it like any other contact, but it applies a force only if the bodies are moving fast enough to meet within the next frame, and then it removes the part of the velocity that would make them overlap. The distance within which a body makes these contacts is its speculative margin. Bepu derives it from the speed of the body, inside limits that the developer sets, and a static body adds nothing to the margin of a pair.[3]

The broad phase, the first stage of collision detection, finds pairs of bodies whose bounding boxes overlap, as described in [[spatial partitioning|Background/Spatial partitioning]]. For speculative contacts, the Unity manual says that the engine enlarges the bounding box of each body according to its linear and angular motion, then passes every possible contact for the next step to the solver.[11]

### Smaller steps and thicker shapes

Simpler measures also help. Catto notes that a game can ignore the bug for debris that does not matter to play, at the risk of objects leaving the world, and that thicker floors and a speed limit help only while speeds stay low.[2] The Unity manual calls CCD a safety net that does not always give physically correct results, and it suggests a shorter [[physics step|Background/Fixed timesteps]] for a more precise simulation.[12] The Avian documentation gives the same advice but warns that a shorter step slows the whole simulation.[1] Jolt can divide each physics step into several collision steps. At 60 hertz with two collision steps, it runs collision detection and integration twice, each time over one 120th of a second.[5]

## Engine settings

### Jolt

Each Jolt body has a motion quality, and the default is Discrete.[9] With Discrete, the engine finds collisions at the start of the step and then lets the body move freely. With LinearCast, it does the same, but once it knows the new position it also casts the shape along the path to find contacts that it missed. If it finds one, it puts the body back at that point and leaves it there until the next step.[5] The cast uses the rotation that the body had at the start of the step.[7] The inner radius of a shape is the radius of the largest sphere that fits entirely inside it, and Jolt uses it to judge how far a shape can move without the risk of passing through geometry.[13] A body is queued for the cast only when it moves farther in one step than a fraction of its inner radius, which is 0.75 by default. It may sink into another body by up to 0.25 of its inner radius.[14] The engine always lets a cast body move by a small fraction of its inner radius, so that it cannot get fully stuck, but Jolt warns that this can, in time, let it pass through geometry.[7]

Every Jolt body also gets speculative contacts within a distance that is 0.02 meters (0.8 in) by default. Bodies may overlap by up to the same distance, the penetration slop.[14] Jolt's contact listener can report contacts from a cast that then do not happen, and the engine removes them in the next frame.[7]

### PhysX and Unity

NVIDIA PhysX offers three forms of CCD. Sweep-based CCD, also called linear CCD, moves bodies to the TOI of their first contact. It must be turned on for the scene, for each pair of shapes and for each body, and it acts only above a speed limit that the engine computes for each shape. It handles straight-line motion only. Raycast CCD, part of the PhysX extensions, casts rays from the centers of shapes after each step and pulls back a body that has passed through something. The PhysX documentation calls it an example and not a finished system, and small bodies can still slip through cracks with it. Speculative CCD, also called angular CCD, enlarges the contact distance of a body in line with its motion and leaves the solver to stop it, so it can catch contacts caused by fast rotation. Since PhysX 5, a body can use both sweep-based and speculative CCD.[15]

The Unity manual offers three modes besides Discrete, and they use two methods. Continuous and Continuous Dynamic use sweeps, the first for bodies that hit only static colliders and the second for bodies that also hit moving ones. Unity supports CCD only for box, sphere and capsule colliders.[12] A sweep looks ahead along the path of a body at its current velocity, moves the body to the TOI and can then sweep again along the new direction. Because a sweep cannot follow rotation, it can miss the hit of a pinball flipper, which only turns.[16] The third mode, Continuous Speculative, uses speculative contacts and also covers rotation.[11]

### Godot

Godot's RigidBody3D has a property, continuous_cd, that is off by default. When it is on, the engine works out in advance where the body will hit something, rather than moving it first and fixing the outcome afterward. The class reference says that this is more precise and catches more of the hits made by small, fast bodies, while the off setting takes less computation.[6] Jolt became an alternative physics engine in Godot 4.4, and as of December 2026 the Godot documentation says that new projects use it by default. The same page lists the project settings for Jolt's continuous collision detection and notes that they are now fractions and no longer percentages.[17] Godot's project settings for Jolt set these defaults: a body must move 0.75 of its inner radius in a step to use CCD, it may sink 0.25 of its inner radius into another body, and the speculative contact distance is 0.02 meters.[18]

### Bepu and Avian

By default, a bepuphysics2 body uses a mode called Passive. Its bounding box grows with its full velocity, its speculative margin has no upper limit, and it makes no sweep tests. A Continuous body first runs a sweep test to estimate the TOI, then creates speculative contacts for the predicted hit. The documentation says that this works well at high speed with few ghost collisions, but that it can miss later contacts caused by the change in velocity at the first impact.[3] The Avian engine offers swept CCD in two modes. The Linear mode follows only movement in a straight line, while the NonLinear mode also follows rotation and costs more.[1]

## Costs

The main costs are extra tests and extra contacts. Catto notes that substeps after each TOI can use a great deal of processor time, so the Domino engine of Diablo 3 used continuous collision only between moving and static bodies.[2] The PhysX documentation says that sweep-based CCD costs little for slow bodies but more as speeds rise, most of all with many fast bodies close together. A setting, ccdMaxPasses, lets PhysX run more passes in each step. It defaults to one, and more passes cost more.[15] The Unity manual calls its sweep modes the most accurate and the most expensive, and says that the cost rises quickly with many fast bodies close together.[16] It says that speculative CCD costs less because the work happens only during collision detection.[11] PhysX also calls its speculative CCD cheaper but less robust than sweeps.[15]

Jolt calls Discrete the cheapest motion quality.[7] Its documentation adds that stepping the whole simulation back to the time of impact would cost too much, which is why the engine moves only the affected body.[5] Bepu says that its sweeps are not free and advises against using them with complex compound shapes and meshes. A sweep runs only when the relative speed of a pair is greater than its speculative margin. Smaller margins mean fewer contacts to solve, and the documentation gives the case of a collapsing building with tens of thousands of bodies as one where this can give a noticeable gain in speed with little loss of quality.[3] In Avian, CCD runs only for bodies at risk of tunneling, while large speculative margins can lead to too many collision tests and false contacts.[1]

## Side effects

### Lost time

A body stopped at its TOI loses the rest of its step. Catto notes that this can show as a visible hitch.[2] Jolt calls the effect time stealing: the body seems to slow down for one step and then speeds up again.[5] It also does not bounce until the next step.[7] PhysX drops the remaining time after the first impact by default, and very thin or very small bodies can lose so much time that the whole group of touching bodies stutters.[15] Avian's swept CCD can make bodies seem to freeze for a moment in fast collisions, and its documentation says that a substepped TOI solver would reduce this at a much higher cost.[1]

### Ghost collisions and snagging

A ghost collision is a hit against something that is not really in the way. Catto says that speculative contacts can make an object seem to strike an invisible wall.[2] Bepu explains that a contact acts like a plane that goes on without end to the sides. This works when contacts are in sensible places, but when bodies move quickly past each other it can throw a body off to the side. A smaller maximum margin or a shorter step reduces the problem, at the risk of missing real fast collisions.[3] The Unity manual shows a fast sphere sliding across a flat surface made of many triangles. A contact normal found from the closest points makes the solver treat the surface as a ramp, and the sphere jumps up instead of moving straight on.[11] Jolt and Godot both warn that too large a speculative contact distance causes ghost collisions, because the closest points at the time of detection may not be the closest points at the time of impact.[14][18]

Snagging also happens on internal edges, the edges between triangles of one mesh or between two boxes placed side by side. A body that slides over them can sink in a little, catch an edge, and stop or jump up. Jolt's mesh and height field shapes mark which edges are active, by default those with an angle of more than five degrees between faces. A larger threshold reduces ghost collisions but can cause errors when a body hits an edge head-on. A further setting, enhanced internal edge removal, checks edges while the simulation runs, but only for edges that are shared and part of the same shape.[5] This setting is off by default and costs extra time, in exchange for smoother motion over meshes with convex edges.[9] The Godot documentation for its Jolt module says that active edge detection applies to its concave polygon and height map shapes, and that neither method removes ghost collisions between two separate bodies.[17] PhysX leaves friction out of its CCD by default, because the linear motion that CCD assumes can make friction look wrong.[15]

### Bounce and push-out

Speculative contacts change how bounce works. Catto notes that restitution, the measure of bounciness, needs special handling because the body arrives at the contact with no velocity left toward it.[2] Bepu calls speculative contacts mostly incompatible with the usual approach to restitution. It has no coefficient of restitution and treats every contact as a spring, whose settings, such as its damping ratio, decide how much energy a bounce loses.[3] Avian notes that its speculative contacts can soak up some energy, so that even perfectly elastic bodies bounce lower over several bounces.[1] Godot's Jolt settings make a collision bouncy only above a relative speed of 1.0 meter per second (3.3 ft/s) by default.[18]

When a body does end up inside another, the solver must push it back out, and the speed of that push affects how it looks. Unity provides a maximum speed at which a body may leave an overlap, so that it can move out more smoothly than by default.[19] Jolt's LinearCast mode allows a body to sink up to a quarter of its inner radius,[14] and a body that ends up inside a mesh shape may not be pushed out at all.[5]

## See also

- [[Automated testing of 3D games|Background/Automated testing of 3D games]]
- [[Active ragdolls|Background/Active ragdolls]]
- [[Sounds from physics|Background/Sounds from physics]]
- [[Verlet and position-based dynamics|Background/Verlet and position-based dynamics]]
- [[Jolt Physics in Godot|Background/Jolt Physics in Godot]]
- [[Character controllers|Background/Character controllers]]

## References

1. ["Module ccd"](https://docs.rs/avian3d/latest/avian3d/dynamics/ccd/index.html). *avian3d 0.8.0 documentation*. Docs.rs. Retrieved December 19, 2026.
2. Catto, Erin (2013). ["Continuous Collision"](https://box2d.org/files/ErinCatto_ContinuousCollision_GDC2013.pdf). Slides from a talk at GDC 2013. *Box2D*. Retrieved December 19, 2026.
3. ["Continuous Collision Detection"](https://github.com/bepu/bepuphysics2/blob/master/Documentation/ContinuousCollisionDetection.md). *bepuphysics2 documentation*. GitHub. Retrieved December 19, 2026.
4. Ericson, Christer. [*Real-Time Collision Detection*](https://shop.elsevier.com/books/real-time-collision-detection/ericson/978-1-55860-732-3). Elsevier. ISBN 978-1-55860-732-3.
5. ["Architecture of Jolt Physics"](https://jrouwe.github.io/JoltPhysics/). *Jolt Physics documentation*. Retrieved December 19, 2026.
6. ["RigidBody3D"](https://docs.godotengine.org/en/stable/classes/class_rigidbody3d.html). *Godot Engine (stable) documentation*, class reference. Retrieved December 19, 2026.
7. ["MotionQuality.h File Reference"](https://jrouwe.github.io/JoltPhysics/_motion_quality_8h.html). *Jolt Physics documentation*. Retrieved December 19, 2026.
8. Hall, Nancy (December 11, 2020). ["Motion of Free Falling Object"](https://www.nasa.gov/aeronautics/aero-stem/bga/motion-of-free-falling-object/). *Beginner's Guide to Aeronautics*. NASA. Retrieved December 19, 2026.
9. ["BodyCreationSettings Class Reference"](https://jrouwe.github.io/JoltPhysics/class_body_creation_settings.html). *Jolt Physics documentation*. Retrieved December 19, 2026.
10. ["Geometry"](https://nvidia-omniverse.github.io/PhysX/physx/5.4.0/docs/Geometry.html). *NVIDIA PhysX SDK 5.4.0 Documentation*. NVIDIA. Retrieved December 19, 2026.
11. ["Speculative CCD"](https://docs.unity.com/en-us/engine/6000.7/manual/physics-section/physics-overview/collision-section/collision-detection/continuous/speculative-ccd). *Unity Manual 6000.7*. Unity Technologies. Retrieved December 19, 2026.
12. ["Continuous collision detection (CCD)"](https://docs.unity.com/en-us/engine/6000.7/manual/physics-section/physics-overview/collision-section/collision-detection/continuous). *Unity Manual 6000.7*. Unity Technologies. Retrieved December 19, 2026.
13. ["Shape Class Reference"](https://jrouwe.github.io/JoltPhysics/class_shape.html). *Jolt Physics documentation*. Retrieved December 19, 2026.
14. ["PhysicsSettings Struct Reference"](https://jrouwe.github.io/JoltPhysics/struct_physics_settings.html). *Jolt Physics documentation*. Retrieved December 19, 2026.
15. ["Advanced Collision Detection"](https://nvidia-omniverse.github.io/PhysX/physx/5.4.0/docs/AdvancedCollisionDetection.html). *NVIDIA PhysX SDK 5.4.0 Documentation*. NVIDIA. Retrieved December 19, 2026.
16. ["Sweep-based CCD"](https://docs.unity.com/en-us/engine/6000.7/manual/physics-section/physics-overview/collision-section/collision-detection/continuous/sweep-based-ccd). *Unity Manual 6000.7*. Unity Technologies. Retrieved December 19, 2026.
17. ["Using Jolt Physics"](https://docs.godotengine.org/en/stable/tutorials/physics/using_jolt_physics.html). *Godot Engine (stable) documentation*. Retrieved December 19, 2026.
18. ["ProjectSettings" class reference source](https://github.com/godotengine/godot/blob/master/doc/classes/ProjectSettings.xml). *Godot Engine*. GitHub. Retrieved December 19, 2026.
19. ["Rigidbody.maxDepenetrationVelocity"](https://docs.unity.com/en-us/engine/6000.7/script-reference/unityengine/rigidbody/maxdepenetrationvelocity). *Unity Scripting API 6000.7*. Unity Technologies. Retrieved December 19, 2026.
