# Springs and smoothing

---

In game programming, **springs and smoothing** are methods that move a value toward a target over several frames instead of at once. Cameras follow a character with them, limbs and ears swing with them, and a floating body rises to the surface of the water on one.

Two methods cover most uses. Exponential smoothing covers a fixed part of the remaining distance in each unit of time. A damped spring also has a speed, so its motion starts and ends softly, and it can overshoot. Both have well-known faults. A smoothing factor that is applied once per frame gives another speed at another frame rate. A spring that is too stiff for the length of a step gains energy and flies apart, and one that is stretched very far pulls very fast even when its settings are right.

*Two ways to approach a target*

| Property | Exponential smoothing | Damped spring |
|---|---|---|
| Stored state | position | position and speed |
| Start of the motion | sudden | soft |
| Overshoot | never | below a damping ratio of 1; at 1 only after a fast start |
| Settings | rate or half-life | frequency and damping ratio |

**Contents**

- 1 Exponential smoothing
  - 1.1 Dependence on the frame rate
  - 1.2 Half-life
- 2 Damped springs
  - 2.1 Frequency and damping ratio
  - 2.2 Stability
  - 2.3 Exact solution
  - 2.4 Large distances
- 3 Ready-made functions
- 4 Smoothing and hard limits
- 5 See also
- 6 References

## Exponential smoothing

### Dependence on the frame rate

A common line of code moves a value toward its target by a fixed part, such as one tenth, in each frame. Scott Lembcke shows in Game Developer that the result depends strongly on the frame rate, because the part is applied once per frame.[1] At 60 frames per second, ten frames take a sixth of a second. At 30, they take a third of a second.

Multiplying the part by the frame time looks like a cure, but it is only an approximation. Godot's documentation says of its own example that the formula still depends on the frame rate, because the weight is a percentage of the distance that is left. It gives a version that does not: the weight is `1 - exp(-speed * delta)`, where `delta` is the time of the frame.[2] The approximation is close while the product is small, and it fails in a long frame. With a speed of 4 and a frame of half a second, the product is 2, so the value would jump past the target to the other side. The exact formula gives a weight of 0.86.

### Half-life

The rate of the exact formula is hard to picture. A half-life is easier: the time in which half of the distance disappears. Lembcke uses powers of two for this reason. With his formula, a rate of 1 halves the distance each second, and a rate of 2 halves it each half second. He also gives a conversion for a factor that was tuned at a known frame rate: `rate = -fps * log2(1 - factor)`.[1] A factor of 0.1 at 60 frames per second gives a rate of about 9.1, which is a half-life of 0.11 seconds.

In exact arithmetic, exponential smoothing never fully arrives. Lembcke notes that rounding can also leave the value stuck just before the target.[1] A program that waits for the value to equal the target needs a small distance at which it counts as there.

## Damped springs

### Frequency and damping ratio

A damped spring pulls toward the target with a force that grows with the distance, and it brakes with a force that grows with the speed. Erin Catto, the author of the Box2D physics engine, advises setting it by two numbers instead of by the raw forces. The frequency says how fast it reacts. The damping ratio has no unit and controls how much it swings. Below 1 the value swings past the target. At 1 all swinging is gone, which is called critical damping, and larger values only slow the motion.[3] The spring and damper constants are then computed from these two numbers and the mass, so the same settings look alike on a light body and on a heavy one.[3]

### Stability

A game moves a spring forward in steps, and the method of the step decides whether it stays stable. In a 2015 talk, Catto compared three. Explicit Euler, which uses the old speed to move the position, is unstable for a spring without damping at any step length, and the swing grows without limit. Semi-implicit Euler updates the speed first and then uses the new speed. It keeps the energy on average, but only while the step length times the angular frequency is at most 2. Implicit Euler is stable for every step length, and it loses energy, so the motion dies down by itself.[4]

As a rule of thumb, Catto takes at least four steps for each swing.[4] In physics with 60 steps per second, that limits springs to about 15 swings per second. For soft constraints, which act like damped springs inside a physics solver, he names 30 hertz or less for the same rate.[5] A stiffer connection needs shorter steps or a hard constraint, as [[Ragdoll joints and solver stability|Background/Ragdoll joints and solver stability]] explains.

### Exact solution

A damped spring with a target that stays still does not need small steps at all, because its motion has an exact formula. At critical damping, the distance to the target after a time `t` is a straight line in `t` multiplied by a falling exponential, `(A + B*t) * exp(-w*t)`, where `w` is the angular frequency in radians per second.[6] The distance `x0` and the speed `v0` at the start give the two constants: `A = x0` and `B = v0 + w*x0`. Such a value can still pass the target once, if it starts with a speed toward the target that is greater than `w*x0`.[7]

A game can use the present distance and speed as the start in every frame and compute the next ones directly. The new speed follows from the same formula as `(v0 - w*B*t) * exp(-w*t)`. No length of step makes this unstable, and with a still target, one long frame ends in the same place as two short ones. A target that moves within the frame is still an approximation.

### Large distances

A spring that is stable, or one that uses the exact solution, can still move too fast. Its force grows with the distance, so its highest speed does too. For a critically damped spring that starts at rest, the highest speed is the distance times the angular frequency, divided by about 2.7. A spring with an angular frequency of 3 per second that corrects 0.1 meters reaches 0.11 meters per second. The same spring reaches over 200 meters per second when something places the body 190 meters from its target.

Springs that were tuned for small corrections meet such distances after a teleport, a respawn or a change of the world. A cap on the speed or on the distance that the spring sees keeps them harmless. Another cure is to set the value to the target at once when the distance is larger than any that normal play can cause, and to set the stored speed to zero with it.

## Ready-made functions

Unity's `Mathf.SmoothDamp` moves a value with an algorithm similar to a spring and damper, based on a chapter of the book Game Programming Gems 4. It takes the approximate time to reach the target, and optionally a maximum speed. It tries not to overshoot. The documentation warns about one trap: a time step of zero turns the stored speed into NaN, the value for "not a number", and every later result with it.[8] A paused game can cause such a step.

The follow cameras in [[Third-person cameras|Background/Third-person cameras]] and the ears and limbs in [[Plush squish and secondary motion|Background/Plush squish and secondary motion]] use the same methods.

## Smoothing and hard limits

Smoothing is wrong for values that must hold in every frame. A camera that eases out of a wall is inside the wall while it eases. One design therefore smooths in one direction only. The camera jumps to the free place at once when something blocks it, and it goes back slowly when the way is clear.

The path of a smoothed value matters as well. A camera angle that returns slowly from a high view to a low one passes through all the angles between, and some of them may have no room. A check of the end point alone does not find this. The value can be tested at each frame, or it can be moved at once to the next place that is free.

The order of the steps also counts. A limit that is applied before the smoothing can be broken by the smoothing, so the check against walls comes last.

## See also

- [[Fixed timesteps|Background/Fixed timesteps]]
- [[Verlet and position-based dynamics|Background/Verlet and position-based dynamics]]
- [[Active ragdolls|Background/Active ragdolls]]
- [[Buoyancy and drag in game physics|Background/Buoyancy and drag in game physics]]
- [[Game feel and juice|Background/Game feel and juice]]
- [[Procedural animation|Background/Procedural animation]]
- [[Third-person cameras|Background/Third-person cameras]]
- [[Timing of natural movement|Background/Timing of natural movement]]
- [[Automatic anticipation and follow-through|Background/Automatic anticipation and follow-through]]
- [[Motion matching|Background/Motion matching]]

## References

1. Lembcke, Scott (April 4, 2018). ["Improved Lerp Smoothing"](https://www.gamedeveloper.com/programming/improved-lerp-smoothing-). *Game Developer*. Retrieved December 26, 2026.
2. ["Interpolation"](https://docs.godotengine.org/en/4.6/tutorials/math/interpolation.html). *Godot Engine documentation* (4.6). Retrieved December 26, 2026.
3. Catto, Erin (2011). ["Soft Constraints: Reinventing the Spring"](https://box2d.org/files/ErinCatto_SoftConstraints_GDC2011.pdf). *Game Developers Conference 2011*. Box2D. Retrieved December 26, 2026.
4. Catto, Erin (2015). ["Numerical Methods"](https://box2d.org/files/ErinCatto_NumericalMethods_GDC2015.pdf). *Game Developers Conference 2015*. Box2D. Retrieved December 26, 2026.
5. Catto, Erin (February 2024). ["Solver2D"](https://box2d.org/posts/2024/02/solver2d/). *Box2D*. Retrieved December 26, 2026.
6. Chong, Y. D. ["General Solution for the Damped Harmonic Oscillator"](https://phys.libretexts.org/Bookshelves/Mathematical_Physics_and_Pedagogy/Complex_Methods_for_the_Sciences_%28Chong%29/05%3A_Complex_Oscillations/5.03%3A_General_Solution_for_the_Damped_Harmonic_Oscillator). *Complex Methods for the Sciences*. Physics LibreTexts. Retrieved December 26, 2026.
7. Tatum, Jeremy. ["Critical damping"](https://phys.libretexts.org/Bookshelves/Classical_Mechanics/Classical_Mechanics_%28Tatum%29/11%3A_Simple_and_Damped_Oscillatory_Motion/11.05%3A_Damped_Oscillatory_Motion/11.5iii%3A_Critical__damping-_%28_gamma_%3D_2omega_0%29). *Classical Mechanics*. Physics LibreTexts. Retrieved December 26, 2026.
8. ["Mathf.SmoothDamp"](https://docs.unity.com/en-us/engine/6000.7/script-reference/unityengine/mathf/smoothdamp). *Unity Scripting API* (6000.7). Unity Technologies. Retrieved December 26, 2026.
