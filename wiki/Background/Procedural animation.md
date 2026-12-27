# Procedural animation

---

**Procedural animation** is character animation that a program computes while a game runs, instead of playing back motions that an animator made frame by frame. In game development it covers methods from blending a few key poses to building whole creatures from points and constraints, and it usually relies on **inverse kinematics** (IK), which finds the joint angles that put a hand or a foot at a given place.

Independent developers have used it to get lively characters from few hand-made poses: David Rosen of Wolfire Games described this approach for Overgrowth in 2014, and Joar Jakobsson built the creatures of Rain World from points held at set distances. Game engines provide IK tools for common tasks such as planting feet on uneven ground. Godot removed its 3D IK in version 4.0 and brought it back, rebuilt, in versions 4.4 to 4.6.

**Contents**

- 1 Definition
- 2 History
- 3 Inverse kinematics
  - 3.1 Two-bone IK
  - 3.2 Iterative solvers
- 4 Applications
  - 4.1 Feet on uneven ground
  - 4.2 Creatures built from points
- 5 See also
- 6 References

## Definition

Inverse kinematics works the opposite way from ordinary animation. Instead of rotating each joint, an animator or a program sets where the end of a chain, called the end effector, should be, and a solver works out the joint rotations that reach it.[1]

## History

At the Animation Bootcamp of the Game Developers Conference (GDC) in 2014, David Rosen, a co-founder of Wolfire Games, gave a 30-minute talk on building simple procedural animation systems for independent games. His examples came from Overgrowth, Receiver and Black Shades, and the talk showed how such systems give interactive, fluid animation from very few keyframes.[2] Rosen argued that animation and code should work more closely together, with code taking repetitive tasks away from animators.[2]

At the GDC 2016 Animation Bootcamp, Joar Jakobsson and James Therrien presented the animation process of Rain World, a game whose creatures are animated procedurally.[3] Godot had IK in its 3.x versions but removed it in the move to 4.0, because the old skeleton design needed reworking. Godot 4.4 added SkeletonModifier3D, a base for nodes that adjust a skeleton's bones in a set order, and Godot 4.6 brought back 3D IK on top of it.[4]

## Inverse kinematics

### Two-bone IK

An arm or a leg is a chain of two bones, such as the thigh and the shin, and the position of its end decides how the middle joint must bend. Unreal Engine's documentation describes its two-bone IK as suited to arms and legs.[1] Godot 4.6 has a TwoBoneIK3D node for the same case.[4]

### Iterative solvers

Longer chains need a solver that improves its answer step by step. Cyclic coordinate descent (CCD) and Jacobian methods are two such families, and Godot 4.6 offers both, as CCDIK3D and JacobianIK3D, beside FABRIK3D and a SplineIK3D node.[4]

FABRIK (Forward And Backward Reaching Inverse Kinematics) was published by Andreas Aristidou and Joan Lasenby of the University of Cambridge in 2011. It finds each joint's new position by locating a point on a line, and so it works with positions alone, with no rotation angles or matrices.[5] The authors report that, compared with popular earlier methods, it needs fewer iterations, costs little to compute and gives realistic-looking poses.[5] Joint limits can be added to it, and it handles several chains with several end effectors.[5]

## Applications

### Feet on uneven ground

A walk animation made on flat ground leaves feet floating above slopes and steps or sinking into them. Unreal Engine's documentation shows the usual fix: each frame, the character casts a trace down through each foot to find the ground, turns the result into an offset, and moves the target of the leg's two-bone IK by that offset.[1]

### Creatures built from points

Jakobsson described the creatures of Rain World as points in space joined at set distances, rather than drawn frames that are played back. Each creature is made of separate parts, like a paper doll, and this makes them soft and flexible enough to move through most of the game's spaces.[6] The creatures also follow their own needs, such as hunting for food, and keep doing so when the player cannot see them, as level designer James Therrien explained.[6]

## See also

- [[Active ragdolls|Background/Active ragdolls]]
- [[Verlet and position-based dynamics|Background/Verlet and position-based dynamics]]
- [[Plush squish and secondary motion|Background/Plush squish and secondary motion]]
- [[Cutout animation|Background/Cutout animation]]
- [[Springs and smoothing|Background/Springs and smoothing]]
- [[Getting up after a fall|Background/Getting up after a fall]]
- [[Swimming in land mammals|Background/Swimming in land mammals]]
- [[Climbing in games|Background/Climbing in games]]
- [[Motion matching|Background/Motion matching]]
- [[Gaits from oscillators|Background/Gaits from oscillators]]
- [[Timing of natural movement|Background/Timing of natural movement]]
- [[Third-person character movement|Background/Third-person character movement]]
- [[Skeletal animation|Background/Skeletal animation]]

## References

1. ["IK Setups"](https://dev.epicgames.com/documentation/en-us/unreal-engine/ik-setups?application_version=4.27). *Unreal Engine 4.27 Documentation*. Epic Games. Retrieved December 13, 2026.
2. ["Video: An indie approach to procedural animation"](https://www.gamedeveloper.com/design/video-an-indie-approach-to-procedural-animation). *Game Developer*. May 5, 2014. Retrieved December 13, 2026.
3. ["Video: Animating Rain World and its many squishy, stretchy creatures"](https://www.gamedeveloper.com/art/video-animating-i-rain-world-i-and-its-many-squishy-stretchy-creatures). *Game Developer*. July 17, 2017. Retrieved December 13, 2026.
4. Renew, Silc (December 16, 2025). ["Inverse kinematics returns to Godot 4.6"](https://godotengine.org/article/inverse-kinematics-returns-to-godot-4-6/). *Godot Engine*. Retrieved December 13, 2026.
5. Aristidou, A.; Lasenby, J. (2011). ["FABRIK: A fast, iterative solver for the Inverse Kinematics problem"](https://doi.org/10.1016/j.gmod.2011.05.003). *Graphical Models*. 73 (5): 243–260. doi:10.1016/j.gmod.2011.05.003.
6. Priestman, Chris (March 28, 2017). ["Crafting the complex, chaotic ecosystem of Rain World"](https://www.gamedeveloper.com/design/crafting-the-complex-chaotic-ecosystem-of-i-rain-world-i-). *Game Developer*. Retrieved December 13, 2026.
