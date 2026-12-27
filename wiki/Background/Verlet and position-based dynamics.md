# Verlet and position-based dynamics

---

**Position-based dynamics** (PBD) is a family of methods in computer graphics and game physics that simulate cloth, ropes, soft bodies and ragdolls by moving points directly to positions that satisfy constraints, instead of computing forces and accelerations. It grew out of **Verlet integration** as used in games, where each particle keeps its current and previous position and its velocity is never stored. Thomas Jakobsen described this approach for the physics of Hitman: Codename 47, and Matthias Müller and colleagues gave it a general form as PBD in 2006.

The methods are popular in games because they are stable, easy to control and cheap, and because collisions can be handled by pushing points out of obstacles. Their main weakness was that a material's stiffness depended on the time step and on how many solver iterations ran. Extended position-based dynamics (XPBD), published in 2016, added a physical measure of softness called compliance to fix this.

**Contents**

- 1 History
- 2 Principles
  - 2.1 Verlet particles
  - 2.2 Constraints and relaxation
  - 2.3 The PBD loop
  - 2.4 Compliance in XPBD
- 3 Applications
- 4 Limitations
- 5 See also
- 6 References

## History

Thomas Jakobsen built the physics system of the game Hitman: Codename 47 for IO Interactive. In his article "Advanced Character Physics", published by Game Developer on January 21, 2003, he described a method that simulated cloth, plants, rigid bodies and dead bodies, which fell in different ways depending on where they were hit.[1] He described the method as simple, fast and stable, and said that in some cases it ran up to an order of magnitude faster than other methods of the time.[1]

Matthias Müller, Bruno Heidelberger, Marcus Hennix and John Ratcliff presented "Position Based Dynamics" in 2006 at VRIPHYS, a Eurographics workshop on virtual reality and physical simulation.[2] The paper proposed leaving out the velocity layer of a force-based simulation and working on positions directly, and the authors built a real-time cloth simulator for a game physics library to show the method.[2] In 2016, Miles Macklin, Matthias Müller and Nuttapong Chentanez of NVIDIA published XPBD at the ACM SIGGRAPH Motion in Games conference.[3] A 2017 Eurographics tutorial by Jan Bender, Müller and Macklin surveyed the field and stated that position-based methods had become very popular in computer graphics and in the game industry.[4]

## Principles

### Verlet particles

In Jakobsen's method a body is made of particles. Each particle stores where it is now and where it was one step before, and the difference between the two positions takes the place of a velocity.[1] Because the velocity is implicit, moving a particle to a new place also changes its velocity, so a particle that is pushed out of a wall does not keep moving into it.[1]

### Constraints and relaxation

A constraint is a rule that the positions must obey, such as a fixed distance between two particles (a "stick"). Jakobsen satisfied many constraints at once by relaxation: the solver corrects one constraint at a time and repeats the whole pass a few times, and the result moves toward a state in which all of them hold.[1] He removed most square roots from the distance constraints with a first-order approximation around the rest length.[1]

Collisions use the same idea. When a particle is found inside an obstacle, it is projected out to the nearest valid point, with no penalty springs and no rewinding of time.[1] Four particles joined by six distance constraints form a tetrahedron that acts as a rigid body.[1] Particles shared between bodies act as pin joints or hinges, and Jakobsen built dead bodies as stick figures in this way.[1] Giving a particle zero inverse mass pins it in place, which lets a game drag a limb to a target as a simple form of inverse kinematics.[1]

### The PBD loop

The survey by Bender, Müller and Macklin gives the general PBD step. Each point first gets its external forces, such as gravity, added to its velocity, and a predicted position is computed from that velocity; the survey notes that this step is very similar to the Verlet method.[4] The solver then makes collision constraints from the old and the predicted positions, and corrects the predicted positions one constraint at a time, in the style of a non-linear Gauss-Seidel solver.[4] Last, each velocity is set from how far its point moved during the step, and the predicted positions become the new positions.[4]

Müller and his co-authors named controllability as the main advantage of working on positions. Explicit force-based integration can overshoot and become unstable, and PBD avoids this; a penetration can also be resolved completely by projecting points to valid places.[2]

### Compliance in XPBD

In plain PBD a constraint gets stiffer as the solver runs more iterations or uses a smaller time step, so one cloth or rope asset behaves differently under different settings.[3] XPBD gives each constraint a compliance, the inverse of stiffness, tied to an elastic energy, so that softness becomes a property of the material.[3] XPBD also keeps a running Lagrange multiplier for each constraint, a value that estimates the total force on it; the authors suggest using it for joints that break or for haptic feedback.[3] The algorithm is the original PBD loop with three extra lines, and in the authors' cloth test it added less than 2 percent to the total simulation time.[3]

## Applications

Jakobsen's system handled cloth, plants, rigid bodies and articulated dead bodies in Hitman: Codename 47, and he noted that a single relaxation pass was often enough for cloth.[1] The 2017 survey covers position-based methods for cloth, rods, solid volumes, rigid bodies and fluids.[4] It names games, virtual reality, film and advertising effects as the main uses, and describes NVIDIA Flex, a physics library built on PBD that had been released to several game and visual effects studios.[4]

The survey also describes shape matching, a method in the same family that needs no mesh connections. At each step it finds the rigid motion that best fits a stored rest shape to the current shape and pulls the particles toward that fitted shape.[4]

## Limitations

The survey describes PBD as generally less accurate than force-based methods, with visual plausibility as its aim.[4] Its Gauss-Seidel solver converges slowly because each correction spreads only to nearby points, and damping can change the motion of the whole object.[4] XPBD makes stiffness independent of the iteration count but does not make the solver converge faster.[4] Its authors describe XPBD as only an approximation of an implicit Euler integrator, so a low iteration count still leaves constraints softer than they should be.[3]

## See also

- [[Rope simulation|Background/Rope simulation]]
- [[Cloth, thread and seams|Background/Cloth, thread and seams]]
- [[Active ragdolls|Background/Active ragdolls]]

## References

1. Jakobsen, Thomas (January 21, 2003). ["Advanced Character Physics"](https://www.gamedeveloper.com/programming/advanced-character-physics). *Game Developer*. Retrieved December 13, 2026.
2. Müller, M.; Heidelberger, B.; Hennix, M.; et al. (2006). ["Position Based Dynamics"](https://doi.org/10.2312/PE/vriphys/vriphys06/071-080). *VRIPHYS 2006: 3rd Workshop in Virtual Reality, Interactions, and Physical Simulation*. The Eurographics Association. pp. 71–80. doi:10.2312/PE/vriphys/vriphys06/071-080.
3. Macklin, M.; Müller, M.; Chentanez, N. (2016). ["XPBD: Position-Based Simulation of Compliant Constrained Dynamics"](https://doi.org/10.1145/2994258.2994272). *MIG '16: ACM SIGGRAPH Conference on Motion in Games*. ACM. doi:10.1145/2994258.2994272.
4. Bender, J.; Müller, M.; Macklin, M. (2017). ["A Survey on Position Based Dynamics, 2017"](https://doi.org/10.2312/egt.20171034). *Eurographics 2017 Tutorials*. The Eurographics Association. doi:10.2312/egt.20171034.
