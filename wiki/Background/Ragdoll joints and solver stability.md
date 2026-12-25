# Ragdoll joints and solver stability

---

In game physics, **ragdoll joints and solver stability** are about why a body made of rigid parts and joints can shake, sink into itself, stretch or become unstable, and about the settings that keep it calm. A ragdoll is a chain of rigid bodies, one for each main bone, with a joint between each part and its parent. Each step, the engine's solver looks for the impulses that hold every joint and contact together. Game solvers stop after a few passes, so their answer is only close, and the leftover error shows as jitter, overlap and stretching. Some settings, such as a spring that is too stiff for the time step, make the simulation unstable.

The usual remedies are more solver iterations, smaller substeps, masses that are not too different across a joint, angle limits that are neither tiny nor near a singular pose, and soft constraints that are tuned by a frequency and a damping ratio instead of a raw stiffness. Engines also let a joint break when the impulse on it passes a limit, and they put bodies to sleep when they stop moving. Jolt Physics, the engine that Guerrilla Games adopted for Horizon Forbidden West and that Godot 4.4 added as an option, handles each of these in its own way.

| **Ragdoll joints and solver stability** | |
|---|---|
| Field | Game physics; rigid-body simulation |
| Usual failures | Jitter; overlap; stretching; instability |
| Typical solver | Iterative; sequential impulses or Gauss-Seidel |
| Iterations in games | About 4 to 10 per step |
| Safe mass ratio | Below about 10 to 1 across a joint |
| Ragdoll joints | Hinge; cone; swing-twist |
| Soft constraint controls | Frequency in hertz; damping ratio |
| Jolt defaults | 10 velocity and two position iterations; sleep after 0.5 seconds |

**Contents**

- 1 Joints and the solver
- 2 Iterations
- 3 Substeps
- 4 Mass ratios
- 5 Joint types and angle limits
- 6 Soft constraints
- 7 Breaking joints
- 8 Sleeping
- 9 Jolt in games
- 10 See also
- 11 References

## Joints and the solver

A joint is a constraint, a rule that removes some of the ways in which two bodies can move against each other. In Jolt, a point constraint joins two bodies at one point and removes three degrees of freedom, a distance constraint keeps them a fixed length apart and removes one, and a fixed constraint removes all of them.[1] Jolt builds a ragdoll from a skeleton: for each joint of the skeleton, the settings hold one body and the constraint that attaches it to its parent body.[2] Jolt's constraints can also carry motors that drive a joint toward a target velocity or position within set force and torque limits, as in an [[active ragdoll|Background/Active ragdolls]].[1]

Erin Catto, the author of the Box2D engine, explains in a talk of 2014 that game solvers usually stop after a small number of iterations, so their solutions have low accuracy. When the iterations end too soon, bodies are still moving into each other, and they overlap after the positions are updated.[3] The solver then pushes the bodies apart with an extra velocity term, the velocity bias, and Catto notes that this term adds kinetic energy to the simulation and can make it unstable.[3] Unity's manual, which covers the PhysX engine inside Unity, calls joined bodies with very different masses "jittery". It says that a large force, or a ragdoll spawned partly inside a wall, can leave the joint solver unable to hold the parts together, so that the ragdoll stretches.[4]

## Iterations

Jolt uses a sequential impulse solver with warm starting, and its documentation names Catto's GDC 2009 talk as the basis.[1] In NVIDIA's PhysX engine, each iteration of the projected Gauss-Seidel (PGS) solver runs through the same list of constraints.[5] Warm starting begins each step with the impulses of the step before, so the work of finding the answer is spread over several frames. Catto writes that the solver must clamp the total impulse, not each small correction, to avoid jitter.[6] His 2014 talk adds that warm starting can make bodies bounce when a heavy load is taken away all at once.[3]

Iteration counts are small. Catto wrote in 2024 that game physics typically uses 4 to 8 iterations,[6] and in 2014 that games often allow 10 or fewer.[3] Jolt's defaults are 10 velocity iterations and two position iterations, and the velocity count must be at least two because friction uses the non-penetration impulse of the previous iteration.[7] PhysX defaults to four position iterations and one velocity iteration, treats these counts as lower bounds, and suggests that a project which needs more than 30 has a problem in its setup.[5]

The position iterations correct overlap and joint separation directly. Catto describes this as a pass with pseudo velocities that are not kept in the body's state and are not warm started, with a correction factor that is typically 0.2.[3] Jolt's Baumgarte factor, which sets how much of the position error one update corrects, also defaults to 0.2, and Jolt corrects at most 0.2 meters (8 in) of penetration in one position iteration.[7] The Godot documentation compares this with Godot's own physics engine, which pushes overlapping bodies apart like a spring and can overshoot so that they separate. Jolt changes only the positions, so it cannot overshoot, but it may need more time to remove the overlap. A factor of 1.0 removes the whole overlap in one step, which the documentation calls often unstable.[8]

Some constraints need more work than others. A Jolt constraint can override the number of velocity and position iterations, and it has a priority: constraints with higher numbers are more likely to be solved correctly.[9] For ragdolls, Jolt can compute these priorities so that the joints near the leaves of the skeleton, such as hands and feet, get a lower priority than the joints near the root.[2] The size of a stack matters too. In Catto's tests, the weight of a stack of circles takes more iterations to reach the bottom as the stack grows, and a stack of four needed about 20 iterations to reach 95 percent accuracy.[3]

## Substeps

The other way to spend the same computing time is to cut the step into smaller substeps and run fewer iterations in each. Catto's Solver2D study of 2024 explains that as the step shrinks, the nonlinear parts of the motion fade, and that a substepping solver can keep its contact points across substeps instead of finding them again.[6] Box2D 3.0 chose a solver that Catto calls "soft step", which combines substeps, warm starting, soft constraints and relaxation. Relaxation is an extra solve after the positions have moved, with the position-correcting bias turned off, so that the extra energy which the bias added is removed again.[6]

Miles Macklin and colleagues made a similar case in 2019. They found that n small time steps with one solver iteration each work better than one large step with n iterations, with less constraint error and less artificial damping.[10] Their method runs one iteration of extended position-based dynamics (XPBD) in each substep, a method described in [[Verlet and position-based dynamics|Background/Verlet and position-based dynamics]].[10] PhysX offers a temporal Gauss-Seidel (TGS) solver that splits the step into equal substeps, one for each position iteration. Its documentation lists better handling of high mass ratios among the advantages of TGS, and recommends it, although each TGS iteration is a little slower than a PGS iteration.[5]

Jolt can divide one physics step into several collision steps, each followed by an integration step. At 60 hertz with two collision steps, each step lasts one 120th of a second. The documentation says that the system is in general stable at 60 hertz with one collision step.[1]

## Mass ratios

Large differences in mass slow an iterative solver down. In Catto's tests with two stacked circles of equal mass, the solver needed five iterations to reach 95 percent accuracy. A light circle on a heavier one needed only three, but a heavy circle on a light one converged much worse, and at a mass ratio of 10 to 1 it needed about 50 iterations. Catto's slides conclude that the iterations needed grow linearly with the mass ratio.[3]

PhysX's documentation says that the solver has trouble converging when a light object is held between two heavy ones, and that mass ratios above 10 are best avoided there. In a ragdoll with parts of mass 1 and 10, the solver usually fixes the joint by changing the velocity of the light part much more than that of the heavy one.[11] PhysX lets a joint scale the mass and inertia that it sees, so that a mass scale of 10 on the heavy body makes both velocities change by the same amount. The documentation warns that this is not physical: momentum may not be conserved, and the forces that the engine reports may be wrong.[11] Unity's manual gives a similar rule of thumb: twice the mass on one side of a joint is fine, but ten times can make the simulation jittery.[4] Jolt lets a body's computed inertia be multiplied by a factor, and values above one make the body harder to turn.[1]

## Joint types and angle limits

Jolt's joints for ragdolls include the hinge, which allows rotation about one axis, and the cone constraint, which joins two bodies at a point and keeps the rotation inside a cone. The swing-twist constraint combines a point constraint with limits on swing and twist, which Jolt says approximates a human shoulder. A six-degrees-of-freedom constraint can set a limit for each axis of translation and rotation.[1] A hinge's lower limit lies between minus pi and zero radians and its upper limit between zero and pi, and a spring can make the limits soft.[12] The swing-twist constraint uses a cone-shaped swing limit by default and takes twist limits between minus pi and pi. Without a motor, it can apply a set amount of friction torque.[13]

Some limit shapes are unstable. PhysX warns that very small or very elliptical limit cones may make the solver jitter. Its six-degrees-of-freedom joint has a singularity at a swing of 180 degrees, so it should always have a swing limit, and the same joint set up as a universal joint has singularities at 90 degrees.[11] Unity's manual advises against very small angular limits and puts the smallest stable limit at about 5 to 15 degrees, depending on the setup. It suggests a limit of zero instead, which locks the axis and is stable.[4] Godot's Jolt module does not support several of the softness settings of Godot's joints, such as bias, softness and relaxation, and it gives a warning when one of them is set to a value other than its default.[8]

Collisions between the parts of a ragdoll are filtered too. Jolt can discard collisions between bodies that a constraint joins, and it has a filter table for the bodies within one ragdoll.[1] Its ragdoll settings can also give each body a subgroup number equal to its joint, turn off collisions between each part and its parent, and, given the pose of the skeleton, between other parts that overlap. Each ragdoll type should have its own group number in the physics system.[2] When bodies overlap as they enter the world and the overlap cannot be avoided, Unity suggests a lower maximum depenetration speed, so that the bodies move out of each other more gently.[4]

## Soft constraints

A spring is the obvious way to make a joint soft, but its stiffness and damping are hard to tune. Catto's slides on soft constraints explain that these values have awkward units and depend on mass, which a designer often does not know.[14] Designers give two other numbers instead. The frequency, in hertz, sets how fast the joint pulls back, and the damping ratio sets whether it oscillates freely, oscillates a little or does not oscillate. At run time the engine takes the effective mass that the constraint sees, which includes rotational inertia, and turns the two numbers into a stiffness and a damping.[14] These in turn give the two softness terms that the solver uses, which Catto names gamma and beta and equates with the terms known as CFM and ERP. Catto shows that the resulting constraint matches the implicit Euler solution of a harmonic oscillator, which is why it stays stable.[14]

The frequency has an upper limit. The same slides give a general rule for the semi-implicit Euler method, which most physics engines use: at least four time steps for each period of oscillation.[14] In 2024 he advised keeping the frequency at 30 hertz or below with a 60 hertz step, and noted that substeps allow higher frequencies, so a soft constraint can look almost rigid. An example in his code uses 5 hertz with a damping ratio of 1.[6] Jolt's springs take a stiffness and damping, a stiffness and damping divided by mass, or a frequency and damping that follows Catto's GDC 2011 talk. Its documentation says that a frequency above half the simulation rate makes the simulation unstable. At 60 hertz it calls 20 hertz a stiff spring and 2 hertz a soft one. A damping ratio of 1 is critical damping, below 1 the joint oscillates, and even at zero a little damping remains because of the integrator.[1] PhysX also supports soft limits, with a spring that pulls the joint back to its limit and is computed fully implicitly.[11]

## Breaking joints

A joint can be made to break when the load on it is too large. PhysX lets a joint have a maximum breaking force and torque, which default to the largest number that the engine can store. If holding the joint together needs more than either, the joint breaks. The engine checks this after it has applied the constraints, sets a flag on the joint and calls a callback; the broken joint stops acting but stays attached until it is deleted.[11]

Jolt's documentation describes another approach: the program reads the total impulse of a constraint after each step, which Jolt calls lambda, and turns the constraint off when the value passes a threshold.[1] Jolt describes lambda as the linear or angular impulse applied at the constraint during the last step. A hinge reports it for its rotation and a slider for its position, and a constraint can be turned on and off at any time.[1]

## Sleeping

Engines put bodies that have stopped moving to sleep. In Jolt, dynamic bodies that touch or share a constraint form an island, and at the end of each step the engine checks whether the bodies of an island are at rest. If they are, the whole island sleeps: its bodies still take part in collision detection but do not move. They wake when an awake body touches them or when the program wakes them.[1] Jolt tracks three points on each body, the center of mass and the centers of the two faces of its bounding box farthest from that center. A body may sleep after all three have moved slower than 0.03 meters per second (1.2 in/s) for 0.5 seconds.[7]

PhysX uses kinetic energy instead. A body goes to sleep when its energy stays below a threshold for a set time. Each body has a wake counter that falls by one step at a time while its energy is low, and a body whose counter reaches zero is ready to sleep, though it need not be asleep yet.[5]

## Jolt in games

Jolt began as a personal hobby project. Guerrilla Games replaced a commercial physics engine with it for Horizon Forbidden West, and Jorrit Rouwe, Guerrilla's lead of game technology, described the switch at GDC 2022 in the talk "Architecting Jolt Physics for Horizon Forbidden West".[15] Guerrilla's page on the talk credits Jolt with lower memory use, a smaller executable, less processor time and double the simulation frequency, and explains that it was designed around data streaming and multithreaded game object updates.[16] Godot added Jolt as an alternative to its own Godot Physics engine in version 4.4, and its documentation names Rouwe as Jolt's developer. As of December 2026, the same documentation says that new projects use Jolt by default.[8]

Jolt's documentation says that the engine works best in SI units: meters, kilograms, seconds and radians. Dynamic objects should be between about 0.1 and 10 meters (4 in and 33 ft) long, move at up to about 500 meters per second (1,100 mph), and feel gravity of up to about 10 meters per second squared.[1]

## See also

- [[Floating-point determinism|Background/Floating-point determinism]]
- [[Procedural animation|Background/Procedural animation]]
- [[Sounds from physics|Background/Sounds from physics]]
- [[Deterministic replays|Background/Deterministic replays]]
- [[Cloth, thread and seams|Background/Cloth, thread and seams]]
- [[Jolt Physics in Godot|Background/Jolt Physics in Godot]]

## References

1. ["Architecture of Jolt Physics"](https://jrouwe.github.io/JoltPhysics/). *Jolt Physics documentation*. Retrieved December 19, 2026.
2. ["RagdollSettings class reference"](https://jrouwe.github.io/JoltPhysics/class_ragdoll_settings.html). *Jolt Physics documentation*. Retrieved December 19, 2026.
3. Catto, Erin (2014). ["Understanding Constraints"](https://box2d.org/files/ErinCatto_UnderstandingConstraints_GDC2014.pdf). *Box2D*. Game Developers Conference 2014. Retrieved December 19, 2026.
4. ["Joint and Ragdoll stability"](https://docs.unity.com/en-us/engine/6000.3/manual/physics-section/physics-overview/ragdoll/ragdoll-stability). *Unity 6.3 User Manual*. Unity Technologies. Retrieved December 19, 2026.
5. ["Rigid Body Dynamics"](https://nvidia-omniverse.github.io/PhysX/physx/5.5.1/docs/RigidBodyDynamics.html). *NVIDIA PhysX SDK 5.5.1 Documentation*. Retrieved December 19, 2026.
6. Catto, Erin (February 5, 2024). ["Solver2D"](https://box2d.org/posts/2024/02/solver2d/). *Box2D*. Retrieved December 19, 2026.
7. ["PhysicsSettings struct reference"](https://jrouwe.github.io/JoltPhysics/struct_physics_settings.html). *Jolt Physics documentation*. Retrieved December 19, 2026.
8. ["Using Jolt Physics"](https://docs.godotengine.org/en/stable/tutorials/physics/using_jolt_physics.html). *Godot Engine documentation*. Retrieved December 19, 2026.
9. ["ConstraintSettings class reference"](https://jrouwe.github.io/JoltPhysics/class_constraint_settings.html). *Jolt Physics documentation*. Retrieved December 19, 2026.
10. Macklin, M.; Storey, K.; Lu, M.; et al. (2019). ["Small Steps in Physics Simulation"](https://diglib.eg.org/handle/10.1145/3309486-3340247). *Eurographics/ACM SIGGRAPH Symposium on Computer Animation*. doi:10.1145/3309486.3340247.
11. ["Joints"](https://nvidia-omniverse.github.io/PhysX/physx/5.4.0/docs/Joints.html). *NVIDIA PhysX SDK 5.4.0 Documentation*. Retrieved December 19, 2026.
12. ["HingeConstraintSettings class reference"](https://jrouwe.github.io/JoltPhysics/class_hinge_constraint_settings.html). *Jolt Physics documentation*. Retrieved December 19, 2026.
13. ["SwingTwistConstraintSettings class reference"](https://jrouwe.github.io/JoltPhysics/class_swing_twist_constraint_settings.html). *Jolt Physics documentation*. Retrieved December 19, 2026.
14. Catto, Erin. ["Soft Constraints"](https://box2d.org/files/ErinCatto_SoftConstraints_GDC2011.pdf). *Box2D*. Retrieved December 19, 2026.
15. ["Horizon Forbidden West GDC session covers studio's switch to open source physics engine"](https://www.gamedeveloper.com/marketing/-horizon-forbidden-west-gdc-session-covers-studio-s-switch-to-open-source-physics-engine). *Game Developer*. February 22, 2022. Retrieved December 19, 2026.
16. ["Architecting Jolt Physics for Horizon Forbidden West"](https://www.guerrilla-games.com/read/architecting-jolt-physics-for-horizon-forbidden-west). *Guerrilla Games*. Retrieved December 19, 2026.
