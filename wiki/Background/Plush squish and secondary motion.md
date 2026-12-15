# Plush squish and secondary motion

---

**Plush squish and secondary motion** are the ways in which games and animated films make a character look soft and loose: a body that flattens when it lands, and ears, cloth and hair that keep moving after the body stops. In animation the effects come from the principles that Disney animators named between the late 1920s and the late 1930s, such as squash and stretch and follow-through. In real-time computer graphics they are often made without a full soft-body simulation, by methods such as shape matching, which pulls a cloud of particles back toward a stored shape, and spring bones, which let a chain of bones lag behind and swing.

These methods trade physical accuracy for stability and speed. Shape matching was presented in 2005 as a method that cannot become unstable, and its authors pointed to games as a natural use. Game engines now include spring-bone tools; Godot added one, SpringBoneSimulator3D, in version 4.4.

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

John Lasseter of Pixar described the principles of traditional animation for computer animators in a paper at SIGGRAPH 1987. He traced them to the Disney studio between the late 1920s and the late 1930s, where animators studied live models and film, and the studio isolated, named and taught the practices that worked; they became the basic principles of traditional animation.[1]

### Squash and stretch

Squash and stretch is the change of an object's shape during a movement, and it shows how rigid or soft the object is. Lasseter noted that only very rigid things, such as a chair or a pan, keep their shape while they move.[1] The main rule is that the volume stays the same: when an object squashes, its sides must bulge out, or it seems to shrink.[1] In the bouncing-ball exercise, a ball that flattens on impact reads as bouncing, and a ball that is drawn longer just before and after the bounce reads as fast.[1] Soft parts of a character squash more than its hard parts.[1] Many game engines do not scale bones, because scaling costs extra memory, so game animators often suggest stretch by extending limbs in fast actions such as a jump's takeoff and landing instead.[2]

### Follow-through and overlapping action

Follow-through is how an action ends, and Lasseter observed that actions very rarely stop suddenly and completely. Loose parts lag behind the part that leads the movement and keep moving after it stops, and heavier parts drag farther and take longer to settle.[1] In Lasseter's own work, the feet, antennae and stinger of the character Wally B. drag at different rates because they differ in mass and material.[1] Overlapping action means that a new action starts before the previous one ends, so that the motion flows.[1] In a game, follow-through competes with control. Jonathan Cooper, in his book on video game animation, recommends a marked frame at which the player gets control back before the action ends, so that the follow-through plays out only when the player gives no new input; engines without such a frame force animators to end actions early, which hurts both responsiveness and the look of the motion.[2]

### Secondary action

Lasseter defined a secondary action as an action that results directly from another action, and said that it must stay below the main action in importance. His examples were Wally B.'s dragging feet and the rippling electrical cord of the lamp in Luxo Jr.[1] Cooper adds that a secondary action must support and not muddy the main one, gives changes of facial expression during combat or damage animations as an example, and says that additive and partial animation let such motion run longer than the animation that the player controls.[2]

## Shape matching

Matthias Müller, Bruno Heidelberger, Matthias Teschner and Markus Gross presented meshless deformation by shape matching at SIGGRAPH 2005.[3] An object is a set of particles with no mesh connections between them. At each step, the method finds the rigid motion that best fits the object's rest shape to the particles' current places, using a polar decomposition to get the rotation, and each particle is pulled toward its place in the fitted shape.[3] A stiffness value between zero and one sets how hard the pull is.[3]

Plain shape matching allows only small changes from the rest shape. The authors extended it with linear and quadratic fits that add shear, stretch, bend and twist, and with overlapping clusters of particles that each match their own part of the shape.[3] They also modeled plastic deformation, in which an object keeps a dent: a stored plastic state changes when the deformation passes a limit.[3] The 2017 survey of position-based methods by Jan Bender, Matthias Müller and Miles Macklin counts shape matching in the same family as position-based dynamics. It describes region-based versions for large deformations and oriented particles, which store a rotation for each particle so that the fit stays stable when there are few particles or they lie nearly in a line.[4]

The authors said that the method is not physically motivated, but that its unconditional stability made it particularly interesting for games.[3] On a 3.2 GHz Pentium 4, a scene of 100 objects with 100 points each, using eight clusters and the quadratic fit, ran at about 50 frames per second, and collision handling, not shape matching, was the main cost.[3]

## Spring bones

A spring bone is a bone of a character's skeleton that is moved by a simple simulation instead of by the animation, so that it swings and lags as the bones above it move. Godot 4.4 added SpringBoneSimulator3D, a node for this kind of motion in hair and clothing.[5] It replaced a VRMSpringBone add-on, which came from the VRM avatar format, because some of the add-on's problems could only be fixed in a more direct implementation, and it is built on Godot's SkeletonModifier3D node.[5] The Godot release notes credit Silc Lizard (Tokage) Renew for the work and say that the change improved both ease of use and performance.[5]

## See also

- [[Verlet and position-based dynamics|Background/Verlet and position-based dynamics]]
- [[Active ragdolls|Background/Active ragdolls]]
- [[Cutout animation|Background/Cutout animation]]

## References

1. Lasseter, John (1987). ["Principles of Traditional Animation Applied to 3D Computer Animation"](https://doi.org/10.1145/37402.37407). *Computer Graphics (SIGGRAPH '87)*. 21 (4): 35–44.
2. Cooper, Jonathan (May 13, 2019). ["The 12 principles of animation in video games"](https://www.gamedeveloper.com/production/the-12-principles-of-animation-in-video-games). *Game Developer*. Retrieved December 15, 2026.
3. Müller, M.; Heidelberger, B.; Teschner, M.; et al. (2005). ["Meshless Deformations Based on Shape Matching"](https://doi.org/10.1145/1073204.1073216). *ACM Transactions on Graphics (SIGGRAPH 2005)*.
4. Bender, J.; Müller, M.; Macklin, M. (2017). ["A Survey on Position Based Dynamics, 2017"](https://doi.org/10.2312/egt.20171034). *Eurographics 2017 Tutorials*. The Eurographics Association. doi:10.2312/egt.20171034.
5. ["Godot 4.4"](https://godotengine.org/releases/4.4/). *Godot Engine*. Retrieved December 13, 2026.
