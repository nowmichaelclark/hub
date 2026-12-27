# Buoyancy and drag in game physics

---

**Buoyancy and drag in game physics** are the methods that video games and real-time simulations use to make bodies float, sink and slow down in water and air. In physics, buoyancy is the upward push of a fluid on an object placed in it, and Archimedes' principle says that this push matches the weight of the fluid that the object pushes aside. Whether an object floats depends on its average density compared with that of the fluid. Drag is the force that resists motion through a fluid. It grows with the square of the speed for large objects and in proportion to the speed for very small or slow ones. A falling object stops speeding up when its drag matches its weight, at its terminal speed. Lift is the part of the fluid force that acts across the flow rather than against it.

Rather than simulate the fluid in full, game methods estimate how much of a body lies under the water surface and push it upward. Simple systems test a few points or spheres fixed to the body against the water height, while detailed ones cut the hull mesh at the waterline and add up the force on each submerged triangle. Applying forces at points away from the center of mass creates torque, which can turn a body upright or tip it over, so the placement of the points shapes how stable a boat appears. Linear and angular damping, which remove part of a body's speed each second, serve as a simple stand-in for drag. A ragdoll is made of several bodies, and engines can apply damping and buoyancy to each of them separately.

**Contents**

- 1 Physics of floating
  - 1.1 Archimedes' principle
  - 1.2 Density and why objects float
  - 1.3 Stability of a floating body
- 2 Drag and lift
  - 2.1 The drag equation
  - 2.2 Linear and quadratic drag
  - 2.3 Terminal speed
  - 2.4 Lift
- 3 Buoyancy in game engines
  - 3.1 Sample points and spheres
  - 3.2 Submerged volume from a mesh
  - 3.3 Forces at points and righting
  - 3.4 Water height queries
- 4 Damping as drag
- 5 Bodies made of many parts
- 6 Cost
- 7 See also
- 8 References

## Physics of floating

### Archimedes' principle

The pressure in a fluid rises with depth. For a fluid of constant density, the pressure is `p = p0 + rho * g * h`, where `p0` is the pressure at the surface, `rho` is the density of the fluid, `g` is the acceleration due to gravity and `h` is the depth. Because the bottom of an immersed object sits deeper than its top, the fluid pushes up on the bottom harder than it pushes down on the top, while the sideways pushes cancel. The difference is an upward force, the buoyant force, which acts on any object in a fluid, whether it floats, sinks or hangs suspended.[1]

Archimedes' principle, named after Archimedes (about 287 to 212 BCE), states that the buoyant force equals the weight of the displaced fluid.[1] In symbols, the force is `F_B = rho_fl * V_sub * g`, where `rho_fl` is the density of the fluid and `V_sub` is the volume of the object below the surface.[2] A NASA Glenn Research Center lesson works through a cube of aluminum with a volume of 1 cubic centimeter (0.061 cu in) in water. The cube displaces 1 gram of water, so the water pushes it up with a force of 980 dynes, and its apparent weight under water falls from 2,744 to 1,764 dynes (about 0.018 newtons).[3]

### Density and why objects float

Density is mass per unit volume, `rho = m / V`, measured in kilograms per cubic meter. An object rises when the buoyant force on it is larger than its weight, sinks when the force is smaller, and stays where it is when the two are equal. Whether an object floats therefore depends on its average density compared with the density of the fluid. A lump of clay sinks, but the same clay shaped into a boat displaces more water and floats.[1]

A floating object sinks until it displaces its own mass of fluid, so the fraction of its volume below the surface equals the ratio of its density to the density of the fluid. In the textbook *University Physics*, a woman of 60.0 kilograms (132 lb) floats with 97.0 percent of her volume in fresh water, which gives her an average density of 970 kilograms per cubic meter (60.6 lb/cu ft). The same book lists densities of about 1,000 kilograms per cubic meter (62.4 lb/cu ft) for fresh water, 1,030 for sea water, 917 for ice, 373 for pine, 240 for cork, 2,700 for aluminum and 7,860 for iron.[1]

### Stability of a floating body

A floating body may be in balance and still be unstable. In naval architecture, stability is described with three points. The center of gravity, `G`, is where the total weight acts. The center of buoyancy, `B`, is the center of the submerged part of the hull, and the buoyant force acts upward through it. When the body heels to one side, the shape of the submerged part changes and `B` moves. The metacenter, `M`, is where the line of the buoyant force before the tilt crosses the line after it, a construction that holds mainly for small angles.[2]

The distance from `G` up to `M` is the metacentric height, `GM`. A floating body is statically stable when `GM` is positive, unstable when it is negative, and neutral when it stays at any angle. In a stable body, the weight acting down through `G` and the buoyancy acting up through the moved center of buoyancy form a pair of forces, the righting moment, that turns the body back toward upright.[2]

## Drag and lift

### The drag equation

Drag opposes the motion of an object through a gas or a liquid, and unlike simple friction it depends on the speed of the object, its shape and size, and the fluid. For large objects that are not moving too slowly, the drag equation gives its size as `F_D = 0.5 * C * rho * A * v^2`, where `C` is the drag coefficient, `rho` is the density of the fluid, `A` is the cross-sectional area that faces the flow and `v` is the speed. The drag coefficient has no units and is usually found by experiment, often in a wind tunnel.[1]

*Some drag coefficients listed in University Physics.[1]*

| Object | Drag coefficient |
|---|---|
| Airfoil | 0.05 |
| Sphere | 0.45 |
| Skydiver, feet first | 0.70 |
| Bicycle | 0.90 |
| Skydiver, horizontal | 1.0 |
| Circular flat plate | 1.12 |

NASA Glenn describes the drag coefficient as the measured drag divided by the dynamic pressure, `0.5 * rho * v^2`, and by a reference area. The value depends on which reference area is used, such as the frontal area or the surface area, so a published coefficient should say which one it assumes. The coefficient also changes with the Reynolds number, which reflects the effects of viscosity.[4]

### Linear and quadratic drag

A more general form writes drag as `F_D = b * v^n`, where `b` collects the shape, area and fluid terms. For motion through air at high speed the exponent `n` is 2, which is quadratic drag. For very small particles moving slowly in a fluid, `n` is 1, which is linear drag. Stokes' law gives the linear drag on a small sphere as `F_s = 6 * pi * r * eta * v`, where `r` is the radius and `eta` is the viscosity of the fluid.[1]

Under linear drag alone, a body slows down exponentially. *University Physics* works the case of a motorboat that cuts its engine: its speed follows `v = v0 * e^(-b*t/m)`, where `v0` is the starting speed, `m` is the mass and `t` is the time, and it coasts toward a fixed distance `m * v0 / b`. A boat that slows from 4.0 to 1.0 meters per second (8.9 to 2.2 mph) in 10 seconds has `b / m` of about 0.14 per second and coasts at most about 29 meters (95 ft).[1]

### Terminal speed

A body falling through a fluid speeds up until its drag equals its weight. From then on the net force is zero and the body falls at a steady terminal speed. With quadratic drag the terminal speed is `v_T = sqrt(2 * m * g / (rho * C * A))`, and with linear drag it is `m * g / b`. For a skydiver of 75 kilograms (165 lb) falling head first, with an area of 0.18 square meters (1.9 sq ft) and a drag coefficient of 0.70, the formula gives about 98 meters per second, or 350 kilometers per hour (220 mph). In the spread-eagle position the larger area lowers this to about 200 kilometers per hour (120 mph).[1]

### Lift

Lift is the fluid force on a moving body that points at right angles to the flow, and it acts through the body's center of pressure.[5] NASA Glenn gives the lift equation as `L = Cl * (rho * V^2 / 2) * A`, where `Cl` is the lift coefficient, `rho` is the density of the air, `V` is the speed and `A` is the wing area. The lift coefficient gathers the effects of the shape of the body, its inclination to the flow, and the viscosity and compressibility of the air. It can be worked out by calculation only for some simple flows at small inclinations and is otherwise measured.[6]

## Buoyancy in game engines

### Sample points and spheres

Simple game methods stand in for the shape of a body with a few points or simple shapes and test each one against the water surface. The Water plugin of Unreal Engine has a Buoyancy component that approximates the volume of an object with spheres called pontoons, which Epic Games describes as a low-cost way to float many objects at once. Each pontoon has a radius and a position relative to the object or a socket on its mesh. Settings scale the buoyant force on each pontoon, cap it at a maximum, and damp it according to vertical speed.[7]

The Crest ocean system for Unity offers similar choices. Its SimpleFloatingObject script sets the position and rotation of a small object, such as a buoy, to match the height of the water and the direction of its surface normal, while its BoatProbes script computes buoyant forces at several force points and uses them to apply force and torque, which is more accurate but needs more height queries.[8] Unity's 2D Buoyancy Effector works at the scale of a whole collider: it applies buoyant forces to any collider that crosses or lies below a set surface level, and colliders denser than the fluid sink, lighter ones float and equal ones stay suspended.[9]

Other methods divide a body into small cells. According to the review of earlier work in a paper by David Algis and colleagues, Casas-Yrurzum and colleagues in 2012 simulated speedboats by breaking the solid into many small cubes.[10] Jacques Kerner, a senior software engineer at Avalanche Studios who worked on the boats of *Just Cause 3*, tried approximating the hull with spheres and rejected the idea, because spheres leave gaps, overlap each other and do not easily yield the waterline.[11]

### Submerged volume from a mesh

More detailed methods use the triangle mesh of the hull. In a 2015 article for Game Developer, Kerner describes computing the height of each hull vertex above the water. Triangles with all three corners above the water are skipped, triangles with all three below are kept whole, and triangles that cross the waterline are cut, giving up to two submerged triangles each. The force of the water pressure on each submerged triangle is added up. The sideways parts cancel, so only the vertical part is summed, and its total equals the weight of the displaced water. Kerner made the cut change smoothly, because sudden jumps in the submerged shape made his early tests unstable.[11]

The same split is used in Arc Blanc, a real-time ocean framework that Algis, Berenger Bramas, Emmanuelle Darles and Lilian Aveneau described in the *Journal of Computer Graphics Techniques* in 2025. Arc Blanc estimates the submerged volume as a sum of prisms: each submerged triangle adds its area times the depth of its center times the vertical part of its normal. The buoyant force is then computed once for the whole boat from that volume and the density of the water. The authors note that the volume formula holds only for a closed mesh.[10] A chapter by Erin Catto titled "Exact Buoyancy for Polyhedra" appeared in *Game Programming Gems 6* in 2006.[12]

### Forces at points and righting

A force through the center of mass only moves a body, while a force applied elsewhere also turns it. Godot defines the center of mass as the balance point where an applied force causes only linear acceleration, and its bodies have separate functions for a force at a position, a force without rotation and a pure torque.[13] Crest's BoatProbes turn the forces at its points into both force and torque, and in Unreal's example four pontoons at the front and back keep a floating cube upright.[8][7]

Small errors in the points of application show up as false torques. Kerner found that applying the force of each triangle at its centroid gives the right total force but leaves a leftover torque, which can make a boat tip over on flat water. The pressure on a triangle grows with depth, so its true point of application lies below the centroid, and Kerner gives formulas for it.[11] Arc Blanc applies its single buoyant force at a center of immersion computed from the submerged faces, and its authors stress that a vessel's mesh should be symmetric to keep it stable.[10]

Drag can also be applied at points. Arc Blanc computes drag for each triangle from the speed of its center relative to the surrounding fluid, using quadratic drag with a coefficient set by the user. Submerged triangles use the density of water, and triangles above the surface use the density of air, 1.204 kilograms per cubic meter (0.0752 lb/cu ft).[10] In the second part of his series, Kerner adds forces for skin friction along the hull, a pressure drag, and a slamming force for hard impacts on the water. His pressure drag also gives a planing effect: at speed, water pressure lifts the bottom of the hull, which lowers the friction and drag on the rising hull. Rather than a stiff spring, the slamming force is computed as the force that would stop the motion of the boat in one frame, blended in by the strength of the impact, which avoids the instability of very stiff forces under a [[fixed time step|Background/Fixed timesteps]].[14]

### Water height queries

Every method needs the height of the water at many points each frame. When the water height is costly to compute, as with waves made by fast Fourier transforms, Kerner samples it once on an even grid around the boat, a water patch, and looks up heights from the triangles of that grid. His method does not resolve waves smaller than the hull's triangles, and it ignores the effect of the boat on the water.[11] In Crest, height queries run on the graphics processor by default and return their results asynchronously, so an object asks again each frame until the results arrive, makes at most one query per frame and keeps the number of its points the same from frame to frame.[8] The shape of the waves themselves is covered in [[Real-time water rendering|Background/Real-time water rendering]].

## Damping as drag

In Godot, damping is a setting that removes part of a body's velocity over time, and an Area3D can change the gravity and damping of the bodies inside it. The class reference describes its linear damping as the linear velocity that objects in the area lose per second, and its angular damping as the same for spin. Both default to 0.1. Override modes decide whether an area adds its values to those found so far, replaces them, or is ignored, which is the default, and areas with a higher priority are processed first. Area wind, by contrast, affects only soft bodies.[15] The loss is a share of the speed and not a fixed amount: in each physics tick, Godot multiplies the velocity by one minus the damping divided by the number of ticks per second. The same damping therefore gives another result at another tick rate.[16] A Godot rigid body has its own damping, which by default comes from a project setting and can be added to or replace the values set by areas.[13]

Unity's rigid bodies have a linear damping value, where zero means no damping and larger values slow linear motion faster. The documentation's example sets it to 20 to mimic an open parachute. The documentation gives the rule as a factor of one minus the damping value times the time step, applied to the velocity.[17] Unity's 2D Buoyancy Effector applies its linear and angular damping only to objects inside the fluid.[9] In Unreal Engine, the Buoyancy component has separate drag coefficients for drag in proportion to speed and to its square, an angular drag coefficient, and a maximum speed for drag.[7]

Damping can also hide faults. Kerner found that buoyancy alone made his boats bob up and down like an undamped spring, so he first added strong linear and angular damping, in linear and quadratic forms, scaled by the fraction of the hull under water. The strong damping made a floating barrel behave well, but problems appeared once he moved on to a boat hull.[14]

## Bodies made of many parts

A ragdoll is made of several physics bodies rather than one (see [[Ragdolls and dismemberment in 3D|Background/Ragdolls and dismemberment in 3D]]). In Godot, each bone of a ragdoll can be a PhysicalBone3D, a physics body with its own mass, gravity scale and linear and angular damping, which may be added to or replace the damping of the space around it. By default, each bone takes its damping from the project setting or from an Area3D that it overlaps.[18]

Buoyancy can also act shape by shape. A 2D physics interface in Unity's scripting reference for version 7000.0, as of December 2026, applies buoyancy, flow and damping forces according to how the shapes of a body lie below a fluid plane, and every shape attached to a body contributes by default. Its damping force acts at the center of the submerged part, relative to the fluid, and grows with the density of the fluid and the submerged area.[19] One call can apply the same fluid settings to a list of bodies or to every dynamic body shape that overlaps a box.[20]

## Cost

Kerner set a budget of under 1 millisecond per boat for his hull method, and because cutting can at most double the number of triangles, the memory for the submerged triangles can be set aside in advance.[11] He chose a simplified model over full computational fluid dynamics, which he estimated would need hours of computing for a few seconds of motion.[14] Epic Games presents its pontoon spheres as low-cost and suitable for many floating objects.[7] In Crest, more force points mean more height queries.[8]

*Time on the graphics processor for the forces from water on solids in Arc Blanc, on an Intel Core i7-10700 and an RTX 2070 Super.[10]*

| Scene | Triangles | Geometry (ms) | Forces (ms) | Total (ms) |
|---|---|---|---|---|
| One solid | 165 | 1.125 | 0.406 | 1.531 |
| Ten solids | 4,135 | 4.588 | 3.677 | 8.265 |

In Arc Blanc, finding the submerged geometry costs more than computing the forces, and the time did not grow in step with the number of solids because the solids are processed in parallel.[10] Damping, by contrast, is part of the ordinary update of a body: in Godot, one physics tick applies gravity and damping to its linear and angular velocity.[21] Kerner notes that hulls with few polygons give larger errors on each triangle and leftover torques.[11] Kerner treats the pressure on each submerged triangle as constant, a coarse approximation, and reports that his model stayed stable even on hulls with fairly few polygons.[14]

## See also

- [[Cheap physics in a large 3D world|Background/Cheap physics in a large 3D world]]
- [[Ragdoll joints and solver stability|Background/Ragdoll joints and solver stability]]
- [[Active ragdolls|Background/Active ragdolls]]
- [[Wet fur, dirt and tears|Background/Wet fur, dirt and tears]]
- [[Swimming in land mammals|Background/Swimming in land mammals]]
- [[Springs and smoothing|Background/Springs and smoothing]]
- [[Falling leaves and paper|Background/Falling leaves and paper]]

## References

1. Moebs, William; Ling, Samuel J.; Sanny, Jeff (2016). [*University Physics Volume 1*](https://openstax.org/books/university-physics-volume-1/pages/14-4-archimedes-principle-and-buoyancy). OpenStax. Sections 6.4, 14.1 and 14.4.
2. Techet, A. H. (September 11, 2003). ["Reading #3: Archimedes's Principle and Static Stability"](https://web.mit.edu/13.012/www/handouts/2003/Reading3.pdf). *13.012 Hydrodynamics for Ocean Engineers*. Massachusetts Institute of Technology. Retrieved December 25, 2026.
3. Hodanbosi, Carol (August 1996). ["Buoyancy: Archimedes Principle"](https://www.grc.nasa.gov/WWW/k-12/WindTunnel/Activities/buoy_Archimedes.html). *NASA Glenn Research Center*. Retrieved December 25, 2026.
4. ["Drag Coefficient"](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/drag-coefficient/). *Beginner's Guide to Aeronautics*. NASA Glenn Research Center. July 19, 2024. Retrieved December 25, 2026.
5. ["What is Lift?"](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/what-is-lift/). *Beginner's Guide to Aeronautics*. NASA Glenn Research Center. July 21, 2022. Retrieved December 25, 2026.
6. ["Lift Equation"](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/lift-equation). *Beginner's Guide to Aeronautics*. NASA Glenn Research Center. July 10, 2024. Retrieved December 25, 2026.
7. ["Water Buoyancy Component in Unreal Engine"](https://dev.epicgames.com/documentation/en-us/unreal-engine/water-buoyancy-component-in-unreal-engine). *Unreal Engine 5.9 Documentation*. Epic Games. Retrieved December 25, 2026.
8. ["Collision Shape and Buoyancy Physics"](https://crest.readthedocs.io/en/4.23.0/user/collision-shape-and-buoyancy-physics.html). *Crest 4.23.0 documentation*. Retrieved December 25, 2026.
9. ["Buoyancy Effector 2D reference"](https://docs.unity.com/en-us/engine/6000.7/manual/unity2d/2d-physics/effectors-2d/buoyancy-effector-2d-reference). *Unity 6000.7 Manual*. Unity Technologies. October 29, 2026. Retrieved December 25, 2026.
10. Algis, D.; Bramas, B.; Darles, E.; et al. (2025). ["Arc Blanc: a real time ocean simulation framework"](https://jcgt.org/published/0014/01/05/). *Journal of Computer Graphics Techniques*. 14 (1): 70–115.
11. Kerner, Jacques (February 27, 2015). ["Water interaction model for boats in video games"](https://www.gamedeveloper.com/programming/water-interaction-model-for-boats-in-video-games). *Game Developer*. Retrieved December 25, 2026.
12. ["Exact Buoyancy for Polyhedra"](https://gameenginegems.com/gemsdb/article.php?id=403). *Graphics and Game Gems Database*. Retrieved December 25, 2026. Lists Catto, Erin (2006), in *Game Programming Gems 6*, Charles River Media, pp. 175–187.
13. ["RigidBody3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/RigidBody3D.xml). *Godot Engine class reference*. Godot Engine contributors. Retrieved December 25, 2026.
14. Kerner, Jacques (January 8, 2016). ["Water interaction model for boats in video games: Part 2"](https://www.gamedeveloper.com/programming/water-interaction-model-for-boats-in-video-games-part-2). *Game Developer*. Retrieved December 25, 2026.
15. ["Area3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/Area3D.xml). *Godot Engine class reference*. Godot Engine contributors. Retrieved December 25, 2026.
16. ["ProjectSettings.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/ProjectSettings.xml). *Godot Engine class reference* (4.7.1). Godot Engine contributors. Retrieved December 26, 2026.
17. ["Rigidbody.linearDamping"](https://docs.unity.com/en-us/engine/6000.7/script-reference/unityengine/rigidbody/lineardamping). *Unity 6000.7 Scripting API*. Unity Technologies. December 9, 2026. Retrieved December 25, 2026.
18. ["PhysicalBone3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/PhysicalBone3D.xml). *Godot Engine class reference*. Godot Engine contributors. Retrieved December 25, 2026.
19. ["PhysicsBody.BuoyancyInput"](https://docs.unity.com/en-us/engine/7000.0/script-reference/unity/u2d/physics/physicsbody/buoyancyinput). *Unity 7000.0 Scripting API*. Unity Technologies. Retrieved December 25, 2026.
20. ["PhysicsBody.ApplyBuoyancy"](https://docs.unity.com/en-us/engine/7000.0/script-reference/unity/u2d/physics/physicsbody/applybuoyancy). *Unity 7000.0 Scripting API*. Unity Technologies. Retrieved December 25, 2026.
21. ["PhysicsDirectBodyState3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/PhysicsDirectBodyState3D.xml). *Godot Engine class reference*. Godot Engine contributors. Retrieved December 25, 2026.

*Categories: Game physics | Fluid mechanics | Physics engines*
