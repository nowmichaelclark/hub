# Plush squish and secondary motion

---

**Plush squish and secondary motion** are the ways in which games and animated films make a character look soft and loose: a body that flattens when it lands, and ears, cloth and hair that keep moving after the body stops. In animation the effects come from the principles that Disney animators named between the late 1920s and the late 1930s, such as squash and stretch and follow-through. In real-time computer graphics they are often made without a full soft-body simulation, by methods such as shape matching, which pulls a cloud of particles back toward a stored shape, and spring bones, which let a chain of bones lag behind and swing.

These methods trade physical accuracy for stability and speed. Shape matching was presented in 2005 as a method that cannot become unstable, and its authors pointed to games as a natural use. Game engines now include such tools: Godot added a spring-bone node, SpringBoneSimulator3D, in version 4.4, and Unreal Engine has AnimDynamics, a light physics solver for secondary motion.

**Contents**

- 1 Animation principles
  - 1.1 Squash and stretch
  - 1.2 Follow-through and overlapping action
  - 1.3 Secondary action
- 2 Shape matching
- 3 Spring bones
- 4 See also
- 5 References

## Animation principles

John Lasseter of Pixar described the principles of traditional animation for computer animators in a paper at SIGGRAPH 1987. He traced them to the Disney studio between the late 1920s and the late 1930s, where animators studied live models and film, and the studio isolated, named and taught the practices that worked; they became the basic principles of traditional animation.[1] The Disney animators Frank Thomas and Ollie Johnston, who worked with Walt Disney and animated leading characters themselves, told the inside story of how the studio built its character animation by trial and error in the book The Illusion of Life: Disney Animation. Disney Books lists a 576-page edition with a release date of October 19, 1995.[2] A Disney article reprinted by the news station ABC7 in 2016 credits Johnston and Thomas, two of Walt Disney's Nine Old Men, with making the twelve principles famous.[3]

### Squash and stretch

Squash and stretch is the change of an object's shape during a movement. The Disney article says that the principle gives a moving character the look of weight and volume, as its body squeezes and expands.[3] Lasseter added that the change shows how rigid or soft the object is, and noted that only very rigid things, such as a chair or a pan, keep their shape while they move. The main rule is that the volume stays the same: when an object squashes, its sides must bulge out, or it seems to shrink. In the bouncing-ball exercise, a ball that flattens on impact reads as bouncing, and a ball that is drawn longer just before and after the bounce reads as fast. Soft parts of a character squash more than its hard parts.[1] Many game engines do not scale bones, because scaling costs extra memory, so game animators often suggest stretch by extending limbs in fast actions such as a jump's takeoff and landing instead.[4]

### Follow-through and overlapping action

Follow-through is how an action ends. The Disney article says that no part of a moving character halts at the same moment as the rest when the character stops.[3] Lasseter observed that loose parts lag behind the part that leads the movement and keep moving after it stops, and heavier parts drag farther and take longer to settle. In Lasseter's own work, the feet, antennae and stinger of the character Wally B. drag at different rates because they differ in mass and material. Overlapping action means that a new action starts before the previous one ends, so that the motion flows.[1] In a game, follow-through competes with control. Jonathan Cooper, in his book on video game animation, recommends a marked frame at which the player gets control back before the action ends, so that the follow-through plays out only when the player gives no new input; engines without such a frame force animators to end actions early, which hurts responsiveness.[4]

### Secondary action

The Disney article describes a secondary action as an extra movement that strengthens the main action and gives it more depth.[3] Lasseter defined it as an action that results directly from another action, and said that it must stay below the main action in importance. His examples were Wally B.'s dragging feet and the rippling electrical cord of the lamp in Luxo Jr.[1] Cooper adds that a secondary action must support and not muddy the main one, gives changes of facial expression during combat or damage animations as an example, and says that additive and partial animation let such motion run longer than the animation that the player controls.[4]

## Shape matching

Matthias Müller, Bruno Heidelberger, Matthias Teschner and Markus Gross presented meshless deformation by shape matching at SIGGRAPH 2005. An object is a set of particles with no mesh connections between them. At each step, the method finds the rigid motion that best fits the object's rest shape to the particles' current places, using a polar decomposition to get the rotation, and each particle is pulled toward its place in the fitted shape. A stiffness value between zero and one sets how hard the pull is.[5]

Plain shape matching allows only small changes from the rest shape. The authors extended it with linear and quadratic fits that add shear, stretch, bend and twist, and with overlapping clusters of particles that each match their own part of the shape. They also modeled plastic deformation, in which an object keeps a dent: a stored plastic state changes when the deformation passes a limit.[5] The 2017 survey of position-based methods by Jan Bender, Matthias Müller and Miles Macklin counts shape matching in the same family as position-based dynamics. It describes region-based versions for large deformations and oriented particles, which store a rotation for each particle so that the fit stays stable when there are few particles or they lie nearly in a line.[6]

The authors said that the method is not physically motivated, but that its unconditional stability made it particularly interesting for games.[5] On a 3.2 GHz Pentium 4, a scene of 100 objects with 100 points each, using eight clusters and the quadratic fit, ran at about 50 frames per second, and collision handling, not shape matching, was the main cost.[5]

## Spring bones

A spring bone is a bone of a character's skeleton that is moved by a simple simulation instead of by the animation, so that it swings and lags as the bones above it move. Godot 4.4 added SpringBoneSimulator3D, a node for this kind of motion in hair and clothing. It replaced a VRMSpringBone add-on, which came from the VRM avatar format, because some of the add-on's problems could only be fixed in a more direct implementation, and it is built on Godot's SkeletonModifier3D node. The Godot release notes credit Silc Lizard (Tokage) Renew for the work and say that the change improved both ease of use and performance.[7]

Godot's class reference describes the node as one that adds inertial sway to chains of bones for hair, cloth and tails. A chain runs from a root bone to an end bone and cannot branch. Each joint has a stiffness, which sets how fast the bone returns to its first pose, a drag, which damps the wiggle, and a gravity, which acts as a constant velocity and not as an acceleration. A radius lets the joints slide along simple collision shapes of the node's own, which do not use the physics server. Unlike the ragdoll node PhysicalBoneSimulator3D, the spring bone node tries to bring the bones back to their original pose.[8] The VRM Consortium's notes on its own spring bone code say that it processes each strand of hair from root to tip and holds each joint at a fixed length from the root, so that the motion looks clean and does not stretch, but cannot be split further across threads. The code supports only uniform scaling, with the same value on all three axes.[9]

Unreal Engine offers AnimDynamics, a node in the animation graph that runs a light physics solver for secondary motion. Epic Games gives necklaces, bracelets, wires and antennae as examples. The node simulates its own bodies instead of using the character's Physics Asset, treats each segment as a box and computes no collisions, and limits motion with linear, angular and planar constraints that springs can drive. It can also apply gravity, wind and an external force. A chain of bones costs more and needs more solver iterations than a single bone.[10]

## See also

- [[Verlet and position-based dynamics|Background/Verlet and position-based dynamics]]
- [[Active ragdolls|Background/Active ragdolls]]
- [[Cutout animation|Background/Cutout animation]]
- [[Teddy bear|Background/Teddy bear]]
- [[Cuteness in character design|Background/Cuteness in character design]]
- [[Springs and smoothing|Background/Springs and smoothing]]
- [[Automatic anticipation and follow-through|Background/Automatic anticipation and follow-through]]

## References

1. Lasseter, John (1987). ["Principles of Traditional Animation Applied to 3D Computer Animation"](https://doi.org/10.1145/37402.37407). *Computer Graphics (SIGGRAPH '87)*. 21 (4): 35–44.
2. Thomas, Frank; Johnston, Ollie (1995). [*The Illusion of Life: Disney Animation*](https://books.disney.com/?p=21668). Disney Books. ISBN 9780786860708.
3. ["The 12 principles of animation as illustrated through Disney and Disney-Pixar films"](https://abc7news.com/oh-my-disney-pixar-finding-dory-walt/1437293/). *ABC7 News*, from *Oh My Disney*. July 29, 2016. Retrieved December 19, 2026.
4. Cooper, Jonathan (May 13, 2019). ["The 12 principles of animation in video games"](https://www.gamedeveloper.com/production/the-12-principles-of-animation-in-video-games). *Game Developer*. Retrieved December 19, 2026.
5. Müller, M.; Heidelberger, B.; Teschner, M.; et al. (2005). ["Meshless Deformations Based on Shape Matching"](https://doi.org/10.1145/1073204.1073216). *ACM Transactions on Graphics (SIGGRAPH 2005)*.
6. Bender, J.; Müller, M.; Macklin, M. (2017). ["A Survey on Position Based Dynamics, 2017"](https://doi.org/10.2312/egt.20171034). *Eurographics 2017 Tutorials*. The Eurographics Association. doi:10.2312/egt.20171034.
7. ["Godot 4.4"](https://godotengine.org/releases/4.4/). *Godot Engine*. Retrieved December 19, 2026.
8. ["SpringBoneSimulator3D"](https://docs.godotengine.org/en/stable/classes/class_springbonesimulator3d.html). *Godot Engine (stable) documentation*, class reference. Retrieved December 19, 2026.
9. ["SpringBone implementation"](https://vrm.dev/en/api/spring/spring_and_scaling). *VRM*. VRM Consortium. Retrieved December 19, 2026.
10. ["Animation Blueprint AnimDynamics in Unreal Engine"](https://dev.epicgames.com/documentation/en-us/unreal-engine/animation-blueprint-animdynamics-in-unreal-engine). *Unreal Engine documentation*. Epic Games. Retrieved December 19, 2026.
