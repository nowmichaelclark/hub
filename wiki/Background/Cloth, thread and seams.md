# Cloth, thread and seams

---

**Cloth simulation** is the part of computer graphics and game physics that makes fabric, rope and thread hang, stretch, fold and tear. Most real-time methods model the material as points joined by springs or by distance constraints, and the main problem is that real cloth barely stretches, while a simple simulation stretches like rubber or becomes unstable. Games add seams, threads and tearing by breaking constraints when they are stretched too far.

Xavier Provot's mass-spring model of 1995 limited stretch by correcting positions after each step, and David Baraff and Andrew Witkin's implicit integration of 1998 made large time steps stable for film-quality cloth. Thomas Jakobsen's Verlet method and position-based dynamics (PBD) brought fast, stable cloth to games, with tearing, pinned points and inflated shapes.

**Contents**

- 1 Mass-spring cloth
  - 1.1 Too much stretch
  - 1.2 Implicit integration
- 2 Constraint-based cloth
- 3 Rope and thread
- 4 Tearing and seams
- 5 See also
- 6 References

## Mass-spring cloth

In the model that Xavier Provot of INRIA described at Graphics Interface 1995, cloth is a grid of point masses joined by three kinds of springs. Structural springs resist stretching, shear springs run along the diagonals, and flexion springs resist bending; the motion comes from stepping the equations of motion forward under the spring forces, gravity, damping and wind.[1]

### Too much stretch

Provot showed the main weakness of the plain model with a sheet hung from two neighboring corners. The springs next to the fixed corners stretched by more than 100 percent, while real woven fabrics seldom stretch by more than about 10 percent, so the sheet looked like rubber.[1] Stiffer springs reduce the stretch, but they force a smaller time step to stay stable and so cost more, and stronger damping against the resulting slow wobble makes the cloth look oily.[1]

Provot's fix checks every spring after each step. A spring that has stretched past a set limit, such as 10 percent, has its free ends moved closer together along the same direction, so that it acts as a spring up to the limit and as a nearly rigid rod beyond it. Bending springs are left alone, because real fabric folds easily.[1] He reported that this cost about 15 percent more per step than the plain model but was about 90 percent faster than an equally stiff elastic model, and that it stayed stable on a flag in the wind where the elastic model did not.[1]

### Implicit integration

David Baraff and Andrew Witkin presented "Large Steps in Cloth Simulation" at SIGGRAPH 1998. They noted that most cloth simulators of the time needed very small time steps to stay stable, and used implicit integration to take large steps instead.[2] Their cloth was a mesh of triangles whose internal forces allowed stretch and compression to differ by direction. Constraints on single particles, such as a point held in place, were enforced exactly inside a modified conjugate gradient solver.[2]

## Constraint-based cloth

Thomas Jakobsen's method for Hitman: Codename 47 replaced springs with distance constraints between Verlet particles, which are corrected directly, one after another. He found that a single correction pass per frame was often enough for cloth.[3] The position-based dynamics paper by Matthias Müller and colleagues, presented at VRIPHYS 2006, made cloth from edge-length constraints for stretch and a constraint on the angle between neighboring triangles for bending; the bending constraint does not depend on edge lengths, so the two can be tuned separately.[4] A cloth vertex can be attached to a fixed or moving target by giving it zero inverse mass, so that no other constraint moves it.[4]

PBD can also hold a volume. For a closed mesh, a constraint keeps the enclosed volume equal to the starting volume times an overpressure factor, which makes a cloth balloon.[4] The paper shows inflated cloth characters, one of them squeezed through turning gears.[4]

## Rope and thread

A rope or thread is the one-dimensional case: a chain of particles joined by distance constraints. In Jakobsen's method, particles that are shared between two bodies act as pin joints, and a particle with zero inverse mass stays fixed, so a chain can hang from a point or be dragged.[3]

## Tearing and seams

The PBD paper tears cloth by splitting vertices. When an edge stretches past a threshold, the method picks one of the edge's vertices, splits it along a plane across the edge, and gives the triangles on each side their own copy of the vertex.[4] Extended position-based dynamics (XPBD) keeps an estimate of the total force on each constraint, and its authors suggest using that force to decide when a joint breaks.[5]

## See also

- [[Verlet and position-based dynamics|Background/Verlet and position-based dynamics]]
- [[Plush squish and secondary motion|Background/Plush squish and secondary motion]]
- [[Active ragdolls|Background/Active ragdolls]]
- [[Teddy bear|Background/Teddy bear]]

## References

1. Provot, Xavier (1995). ["Deformation Constraints in a Mass-Spring Model to Describe Rigid Cloth Behavior"](https://graphicsinterface.org/wp-content/uploads/gi1995-17.pdf). *Graphics Interface '95*. Retrieved December 13, 2026.
2. Baraff, D.; Witkin, A. (1998). ["Large Steps in Cloth Simulation"](https://publications.ri.cmu.edu/large-steps-in-cloth-simulation). *SIGGRAPH '98: Proceedings of the 25th Annual Conference on Computer Graphics and Interactive Techniques*. pp. 43–54.
3. Jakobsen, Thomas (January 21, 2003). ["Advanced Character Physics"](https://www.gamedeveloper.com/programming/advanced-character-physics). *Game Developer*. Retrieved December 13, 2026.
4. Müller, M.; Heidelberger, B.; Hennix, M.; et al. (2006). ["Position Based Dynamics"](https://doi.org/10.2312/PE/vriphys/vriphys06/071-080). *VRIPHYS 2006: 3rd Workshop in Virtual Reality, Interactions, and Physical Simulation*. The Eurographics Association. pp. 71–80. doi:10.2312/PE/vriphys/vriphys06/071-080.
5. Macklin, M.; Müller, M.; Chentanez, N. (2016). ["XPBD: Position-Based Simulation of Compliant Constrained Dynamics"](https://doi.org/10.1145/2994258.2994272). *MIG '16: ACM SIGGRAPH Conference on Motion in Games*. ACM. doi:10.1145/2994258.2994272.
