# Active ragdolls

---

An **active ragdoll** is a physically simulated game character whose joints are driven by motors so that it can stand, walk, balance and react to hits, instead of falling limp like an ordinary ragdoll. In game physics and character animation, the motors are usually proportional-derivative (PD) controllers that pull each joint toward a target angle, often taken from an animation. The look ranges from the realistic stumbles of NaturalMotion's Euphoria in Grand Theft Auto IV to the deliberately wobbly characters of Human: Fall Flat and Totally Accurate Battle Simulator.

Research on physics-based characters in the early 2000s showed simulated figures that followed motion capture, reacted to impacts and then went back to the recorded motion. Later work such as SIMBICON produced walking, running and skipping from a few target poses and a simple balance rule. Game teams have since built their own systems from the same parts: joint motors, forces that hold the body upright and rules that decide when to take a step.

**Contents**

- 1 Definition
- 2 History
- 3 Principles
  - 3.1 PD controllers
  - 3.2 Balance
  - 3.3 Blending with animation
- 4 Applications
- 5 See also
- 6 References

## Definition

An ordinary ragdoll is a set of rigid bodies joined by joints, with no muscles; once a character becomes a ragdoll it can only fall. An active ragdoll adds a torque at each joint that works toward a goal, so the same bodies and joints can hold a pose, move and recover. In the SIMBICON controller, for example, each joint is driven toward a target angle, and the targets come from a small set of poses.[1] Physics engines expose such torques as joint motors: The Jolt Physics engine lets most of its constraints use a motor that drives two bodies toward a relative position or rotation, with a velocity mode, a position mode, or both.[2]

## History

Victor Zordan and Jessica Hodgins presented a system in 2002 that combined physical simulation with human motion capture for interactive characters in games and training. Tracking controllers made a simulated figure follow the recorded motion while a balance controller kept it upright. When a collision produced an impact force, the system changed the stiffness and damping of the controllers, so the character reacted on its own and then went back to tracking the motion data.[3]

KangKang Yin, Kevin Loken and Michiel van de Panne of the University of British Columbia published SIMBICON (Simple Biped Locomotion Control) in 2007. Walking used about four states, each with its own target pose, and the controller moved to the next state after a fixed time or when a foot touched the ground. Running and skipping used the same control laws.[1]

In 2007 Rockstar confirmed that Grand Theft Auto IV used Euphoria, a procedural animation package from NaturalMotion that made character motion on the fly instead of playing stored animations. Euphoria was based on NaturalMotion's DMS technology and simulated a character's motor control, muscles and biomechanics.[4]

## Principles

### PD controllers

A proportional-derivative controller computes a joint torque from two terms. The first pushes the joint toward its target angle in proportion to how far away it is, and the second resists the joint's current speed. In SIMBICON's notation the torque is `tau = kp(theta_d - theta) - kd * theta_dot`, where `theta_d` is the target angle, `theta` is the current angle, `theta_dot` is the joint's angular velocity, and `kp` and `kd` are the stiffness and damping gains.[1] The authors note that the target poses are typically not reached, and this shortfall is what pushes the swing leg down toward the ground.[1]

Jolt describes the stiffness of a position motor in one of three ways: as stiffness and damping, as stiffness and damping scaled by mass, or as a frequency and a damping ratio. A motor can also have limits on the force or torque that it may apply.[2]

### Balance

Joint motors alone do not keep a character standing, because nothing ties them to the character's center of mass. SIMBICON solves this with a feedback rule on the swing hip: the target angle of the leg that is about to land is changed in proportion to how far the center of mass is ahead of the stance foot and how fast it moves.[1] The authors found the midpoint of the hips a simple and effective stand-in for the center of mass.[1] The torso is held at an angle in the world, and the stance hip makes the torque that this needs, so the controller uses only internal torques.[1] In their tests the 2D walker survived pushes of up to 600 newtons lasting 0.1 seconds, and the 3D model recovered from pushes of about 190 to 340 newtons lasting 0.4 seconds, depending on direction.[1]

Many game systems use simpler rules. In Landfall's Totally Accurate Battle Simulator, a standing handler measures the distance from the head to the floor and applies an upward force to the torso and head, and a balance script pushes the legs and feet to keep them under the body.[5]

### Blending with animation

An active ragdoll can take its target angles from a normal animation, so that it follows the animation when nothing disturbs it and reacts physically when something does. Zordan and Hodgins used motion capture in this way, and their system changed the controllers' stiffness and damping at an impact before returning to the recorded motion.[3] Landfall drives a basic walk by applying torque to the legs according to animation curves, while a step handler decides when one step ends and the next may begin.[5]

## Applications

Physics-driven characters are the core of several comic games. In Human: Fall Flat every movement of the player's character, Bob, comes with swaying and tumbling, and each trigger on the controller makes one of Bob's arms reach out and stick to whatever it touches; grabbing is how the player climbs, carries crates and pulls levers.[6] Landfall's physics animation system was in its third version by 2018. Lead designer and chief executive Wilhelm Nylund described it as built from components, such as upright posture, ground checks and leg rotation, that a character can use or leave out. The snakes in Stick Fight: The Game reuse the movement and rotation handlers of the humanoids but have no standing handler, because they have no legs.[5]

In Grand Theft Auto IV, Rockstar used Euphoria so that characters responded to their situation in real time; NaturalMotion's chief executive Torsten Reil described it as giving players an interactive experience they had never seen before.[4] Research controllers such as Zordan and Hodgins' system aimed at humanlike characters for games and training, and compared their results with video and recorded human motion.[3]

## See also

- [[Getting up after a fall|Background/Getting up after a fall]]
- [[Springs and smoothing|Background/Springs and smoothing]]
- [[Learned controllers for simulated characters|Background/Learned controllers for simulated characters]]

## References

1. Yin, K.; Loken, K.; van de Panne, M. (2007). ["SIMBICON: Simple Biped Locomotion Control"](https://doi.org/10.1145/1276377.1276509). *ACM Transactions on Graphics (SIGGRAPH 2007)*. doi:10.1145/1276377.1276509.
2. Rouwe, Jorrit. ["Jolt Physics"](https://jrouwe.github.io/JoltPhysics/). *Jolt Physics documentation*. Retrieved December 13, 2026.
3. Zordan, V. B.; Hodgins, J. K. (2002). ["Motion Capture-Driven Simulations that Hit and React"](https://publications.ri.cmu.edu/motion-capture-driven-simulations-that-hit-and-react). *Proceedings of the ACM SIGGRAPH/Eurographics Symposium on Computer Animation*. pp. 89–96.
4. Boyer, Brandon (June 29, 2007). ["Product: Grand Theft Auto IV Using NaturalMotion's Euphoria"](https://www.gamedeveloper.com/pc/product-i-grand-theft-auto-iv-i-using-naturalmotion-s-euphoria). *Game Developer*. Retrieved December 13, 2026.
5. Yarwood, Jack (October 15, 2018). ["How Landfall Games finds the fun in physics engines"](https://www.gamedeveloper.com/design/how-landfall-games-finds-the-fun-in-physics-engines). *Game Developer*. Retrieved December 13, 2026.
6. DeVries, Jack (March 17, 2016). ["Learning How to Walk Again in Human: Fall Flat"](https://news.xbox.com/en-us/2016/03/17/gdc-2016-human-fall-flat-xbox-one/). *Xbox Wire*. Retrieved December 13, 2026.
