# Fixed timesteps

---

In game programming, a **fixed timestep** is a way to run a game's physics and game logic in steps of one constant length, such as one sixtieth of a second, while the screen draws frames at whatever rate the hardware allows. Each step is called a tick, and the number of steps in one second is the tick rate. The main loop measures how much real time has passed, keeps it in a store called an accumulator, and runs as many whole steps as that time covers. A simulation that always takes the same step behaves the same way on fast and slow computers, which helps stability, testing and networked games.

Glenn Fiedler described the method in his 2004 article "Fix Your Timestep!", and Robert Nystrom gave a similar loop in the Game Loop chapter of "Game Programming Patterns". Because ticks and frames rarely line up, a game can blend the last two physics states for each frame to hide the steps, at the cost of showing the world a little in the past. Godot calls this physics interpolation and added it for 3D in version 4.4. On a slow computer, the work of catching up can make the game fall further behind each frame, a failure called the spiral of death, so engines cap how many steps one frame may run. Animation outside the fixed loop must also use the measured time, or it runs faster on screens above 60 Hz.

| **Fixed timesteps** | |
|---|---|
| Field | Game programming; game physics |
| Other names | Fixed update; fixed timestep interpolation |
| Key article | "Fix Your Timestep!" by Glenn Fiedler, June 10, 2004 |
| Main parts | Accumulator; fixed step; interpolation; cap on steps per frame |
| Godot default | 60 physics ticks per second; at most eight steps per frame |
| Godot interpolation | 2D in Godot 4.3; 3D in Godot 4.4; off by default |
| Unity time cap | Maximum Allowed Timestep, one third of a second by default |
| Failure on slow machines | Spiral of death |

**Contents**

- 1 Definition
- 2 History
- 3 Problems with a variable step
- 4 The accumulator loop
- 5 Interpolation and extrapolation
  - 5.1 Interpolation
  - 5.2 Extrapolation
- 6 The spiral of death
- 7 In engines
  - 7.1 Godot
  - 7.2 Unity
  - 7.3 Jolt Physics
- 8 Screens faster than 60 Hz
- 9 See also
- 10 References

## Definition

A game loop runs for as long as the game is open. On each pass it reads input without waiting for it, updates the state of the game, and draws the result. Robert Nystrom describes the purpose of the loop as keeping game time apart from both the player's input and the speed of the processor. The update step can move forward by a different amount of time on each pass, or always by the same amount. The second choice is a fixed timestep.[1]

In a fixed-step loop, the step length is a property of the simulation, not of the display. Nystrom notes that the step sets how finely the game is simulated, not how often the screen changes. A shorter step gives a more exact simulation but costs more processing time. The step must also stay longer than the time that one update takes on the slowest machine that the game supports.[1] Fiedler describes the same split as the display producing time and the simulation using it up in pieces of exactly one step.[2]

## History

Fiedler published "Integration Basics" on June 1, 2004,[3] and "Fix Your Timestep!" on June 10, 2004, as parts of a series on game physics on his site Gaffer On Games.[2] The first article compares ways to move a body forward by one step,[3] and the second covers how to choose and run those steps. "Fix Your Timestep!" works through four loops in turn: a fixed step once per frame, a step equal to the frame time, a "semi-fixed" step that splits long frames, and finally a fixed step with an accumulator and interpolation.[2]

The Godot documentation says that older consoles and computers with fixed hardware often ran one physics tick for each frame, because the developer knew that every player had the same speed. Modern games are released on desktops and phones with very different speeds and refresh rates, so that plan no longer works.[4] Nystrom's chapter gives the fixed update with variable rendering as the most adaptable choice, though also the most complex one.[1]

## Problems with a variable step

The simplest loop that adapts to any speed measures the time of the last frame and passes it to the update as the step. Fiedler argues against this, because the result of a physics simulation depends on the step size. A larger step can change only the feel of the game, or it can make a spring simulation explode and let fast objects pass through walls or floors. He also asks what a simulation should do with a step of one second, ten seconds or 100 seconds.[2]

Nystrom lists more problems. With a variable step, the same inputs can give different results, so bugs are hard to reproduce. Rounding errors in floating-point arithmetic build up differently on fast and slow machines. His example is a bullet that crosses the screen in about 50 frames on one networked machine and about five on another, so it lands in different places. Damping in physics engines is tuned for a certain step, and a different step can make objects fly off with wrong velocities.[1] Fiedler adds that [[deterministic lockstep|Background/Netcode basics]] networking needs runs that repeat exactly, and that even a semi-fixed step with a smaller last step falls short of this, because of the limits of floating-point precision.[2]

The Godot documentation gives the same reasons against changing the tick rate to suit each computer. A racing game tuned for 60 ticks per second behaves very differently at ten, with slower controls and different collisions. Problems that appear only at some tick rates are hard to reproduce in testing, and in multiplayer games one tick rate can give some players an advantage.[4]

The choice of integrator, the formula that moves a body forward by one step, also depends on the step. Fiedler's "Integration Basics" shows that the explicit Euler method, which moves the position with the old velocity, makes a stiff spring gain energy and become unstable at a step of 1/100 second. The semi-implicit Euler method updates the velocity first and then the position, and it stays stable at the same step while remaining cheap and simple. Fiedler writes that most commercial game physics engines use the semi-implicit form, and that for any step there is a spring stiffness above which explicit Euler fails.[3] The Jolt Physics documentation says that Jolt uses a symplectic Euler integrator.[5]

## The accumulator loop

In the loop that Fiedler and Nystrom describe, each frame adds the real time since the last frame to a running total. Fiedler calls this total the accumulator, and Nystrom calls it `lag`. While the total holds at least one step, the loop runs one update and takes one step off the total. Time that is left over stays in the total for the next frame and is not thrown away.[2][1]

The number of updates in a frame then changes from frame to frame. Fiedler's examples use a simulation at 100 steps per second. A display at 50 frames per second gets two steps in each frame, and a display at 200 frames per second gets a step on every second frame. At 60 frames per second there is no whole-number ratio, and the accumulator carries a different remainder each time.[2] The Unity manual describes the same pattern. With a step of 0.02 seconds, which is 50 updates per second, and a frame rate of about 128 frames per second, a fixed update happens every two or three frames. With a step of 0.01 seconds and about 40 frames per second, Unity runs an average of two or three fixed updates in each frame to keep up.[6]

A loop of this kind, after Fiedler's final example, can be written in pseudocode as below. Here `dt` is the fixed step and `frameTime` is the measured time of the last frame.[2]

```text
accumulator += frameTime
while accumulator >= dt:
    previousState = currentState
    integrate(currentState, dt)
    accumulator -= dt
alpha = accumulator / dt
draw(blend(previousState, currentState, alpha))
```

## Interpolation and extrapolation

### Interpolation

A frame usually falls between two physics steps. If the game draws only the most recent step, an object can stay still for some frames and then jump, and the motion looks uneven. The Godot documentation gives an example of ten ticks per second on a 60 Hz display, where an object keeps one position for six frames before it moves.[4] Fiedler's fix is to keep both the previous and the current physics state and to blend them. The blend factor `alpha` is the time left in the accumulator divided by the step `dt`, so it lies between zero and one. The drawn state is `current * alpha + previous * (1 - alpha)`. A remainder of half a step gives a value of 0.5, halfway between the two states. Positions and other vectors can be blended in this simple way, but Fiedler recommends spherical linear interpolation (slerp) for rotations stored as quaternions.[2]

Godot describes the same method under the name physics interpolation, and notes that it is also called fixed timestep interpolation, because it can move objects that are not driven by physics. The engine keeps the previous and current transform of each object, including rotation and scale, and computes the physics interpolation fraction, the time since the last tick divided by the length of a tick. The documentation's linear formula is `x = x_prev + (x_curr - x_prev) * fraction`. With a previous position of 10, a current position of 30 and a fraction of 0.2, the drawn position is 14. Godot says that it may use more complex forms of interpolation inside the engine.[4]

Interpolation shows each object where it was, not where it is. Because the blend runs between the previous and the current tick, the picture is about one tick behind the simulation. The Godot documentation says that most people do not find this delay objectionable, but that it can slow the response to input in fast action games. It suggests turning interpolation off for some objects, such as a Camera3D, or using a higher tick rate to shorten the delay.[4]

### Extrapolation

Extrapolation predicts where an object will be instead of where it was. Nystrom's loop passes the leftover time, divided by the step, to the drawing code, which moves each object forward along its current velocity. In his example, a bullet 20 pixels from the left edge that moves 400 pixels per step is drawn at 220 pixels when the value is 0.5. The guess is wrong when a collision or a decision by an enemy changes the path during the step, but Nystrom judges that such errors are less visible than the stutter that they replace.[1]

The Godot documentation names the costs of extrapolation. A prediction can be wrong, most often when objects collide during a tick, and an object can then appear in an impossible place such as inside a wall. When the next tick corrects the path, the object may have to snap back, which can look jarring. As of December 2026, the documentation says that Godot may offer extrapolation as an option in future.[4]

## The spiral of death

A fixed-step loop can fail when the physics needs more real time to simulate a stretch of game time than that stretch lasts. The loop then falls behind, it must run more steps in the next frame to catch up, and those extra steps put it further behind. Fiedler calls this the spiral of death.[2] Godot's project settings reference describes the result as a frame rate that keeps falling until it reaches one or two frames per second.[7] Nystrom, who does not use the name, explains that a game whose single update takes longer than one step can never catch up.[1]

Fiedler gives two defenses. A game can leave a large margin between the time that a step takes and the length of the step, so that it can recover after a spike. It can also limit the number of steps in each frame, so that under heavy load the game slows down instead of locking up. His final loop also limits the measured frame time to 0.25 seconds, so that one long pause cannot fill the accumulator with many steps.[2] Nystrom gives the same two answers: a step well above the worst update time, and a cap on the number of updates in one frame.[1]

Engines apply such a cap by default. In Godot, the setting `physics/common/max_physics_steps_per_frame` defaults to eight. If the display runs slower than one eighth of the tick rate, the game appears to slow down, even when the code uses the time step correctly, and the reference advises raising the cap when the tick rate is raised far above its default.[7] Unity limits the time that any frame may count, and this limit also stops the physics system from simulating more than that much time between two frames. During a long frame, physics objects then move slower than real time, which the Unity manual says is usually hard to notice.[8]

## In engines

### Godot

Godot runs physics and each node's `_physics_process` method at the rate set by `physics/common/physics_ticks_per_second`, which defaults to 60. The setting `physics/common/physics_interpolation` turns on interpolation for the whole project, and it is off by default. Single branches of the scene tree can opt in or out with each node's `physics_interpolation_mode`.[7] The Godot 4.4 release notes say that 3D physics interpolation, by Ricardo Buring and lawnjelly, followed the 2D version that came with [[Godot 4.3|Background/Godot 4 release history]]. The notes say that the feature reduces jitter that is most visible on displays with a high refresh rate, and that mobile games can lower their tick rate and keep smooth motion.[9]

An older setting, `physics/common/physics_jitter_fix`, defaults to 0.5. It lets the game clock move a little away from real time to smooth uneven frame times, and a value of zero or less keeps the ticks synchronized, which the reference recommends for network games. Godot switches it off when physics interpolation is on, because the two methods do not work together.[7]

### Unity

In Unity, the physics system updates at a fixed interval called the fixed timestep, which a script sets through `Time.fixedDeltaTime` and which the editor shows in its Time window. Code that runs on each fixed update, such as code that applies a force to a rigid body, goes in the `FixedUpdate` method.[6] The Maximum Allowed Timestep, set by `Time.maximumDeltaTime`, defaults to one third of a second. In the manual's example, a pause of just over one second advances game time by only 0.333 seconds, so objects cannot jump through walls after a hitch.[8]

### Jolt Physics

Jolt Physics is a 3D physics library that Godot 4.4 includes as an experimental option.[9] As of December 2026, the Godot documentation says that new projects use Jolt by default.[10] In Jolt, each physics step can be split into several collision steps. At 60 Hz with two collision steps, collision detection and integration each run at intervals of 1/120 second. The Jolt documentation says that the engine is stable at 60 Hz with one collision step. It also warns that a motor set to a frequency above half the simulation frequency becomes unstable.[5]

## Screens faster than 60 Hz

The Godot documentation notes that monitors refresh at 75, 144, 240 Hz or more, and that a slow computer with vertical sync may reach only 30 frames per second.[4] MDN's reference for the browser's `requestAnimationFrame` function says that callbacks usually come at the refresh rate of the display, and it warns that an animation that does not use the frame's time stamp runs faster on screens with a high refresh rate.[11]

Apple's WWDC21 session "Optimize for variable refresh rate displays" describes ProMotion displays on iPad Pro, which refresh at up to 120 Hz and change their rate to suit the content. The rate can fall to 60 Hz in Low Power Mode, with the Limit Frame Rate accessibility setting, or when the device is hot. The session advises against a fixed time per frame, because a skipped callback then slows the animation. Instead, an app adds the time between the target time stamps of two frames to its animation progress, so that the motion stays even when the rate changes from 120 Hz to 60 Hz.[12]

## See also

- [[Deterministic replays|Background/Deterministic replays]]
- [[Floating-point determinism|Background/Floating-point determinism]]
- [[Frame pacing and hitches on PC|Background/Frame pacing and hitches on PC]]
- [[Verlet and position-based dynamics|Background/Verlet and position-based dynamics]]
- [[Sample-accurate scheduling|Background/Sample-accurate scheduling]]
- [[Springs and smoothing|Background/Springs and smoothing]]

## References

1. Nystrom, Robert. ["Game Loop"](https://www.gameprogrammingpatterns.com/game-loop.html). *Game Programming Patterns*. Retrieved December 19, 2026.
2. Fiedler, Glenn (June 10, 2004). ["Fix Your Timestep!"](https://gafferongames.com/post/fix_your_timestep/). *Gaffer On Games*. Retrieved December 19, 2026.
3. Fiedler, Glenn (June 1, 2004). ["Integration Basics"](https://www.gafferongames.com/post/integration_basics/). *Gaffer On Games*. Retrieved December 19, 2026.
4. ["Introduction" (physics interpolation)](https://docs.godotengine.org/en/stable/tutorials/physics/interpolation/physics_interpolation_introduction.html). *Godot Engine (stable) documentation*. Retrieved December 19, 2026.
5. ["Architecture of Jolt Physics"](https://jrouwe.github.io/JoltPhysics/). *Jolt Physics documentation*. Retrieved December 19, 2026.
6. ["Fixed updates"](https://docs.unity.com/en-us/engine/6000.3/manual/scripting/managing-time-and-frame-rate/fixed-updates). *Unity Manual 6000.3*. Unity Technologies. Retrieved December 19, 2026.
7. ["ProjectSettings"](https://github.com/godotengine/godot/blob/4.5-stable/doc/classes/ProjectSettings.xml). *Godot Engine class reference*, version 4.5, godot repository, GitHub. Retrieved December 19, 2026.
8. ["Handling variation in time"](https://docs.unity.com/en-us/engine/6000.3/manual/scripting/managing-time-and-frame-rate/time-handling-variations). *Unity Manual 6000.3*. Unity Technologies. Retrieved December 19, 2026.
9. ["Godot 4.4"](https://godotengine.org/releases/4.4). *Godot Engine*. Retrieved December 19, 2026.
10. ["Using Jolt Physics"](https://docs.godotengine.org/en/stable/tutorials/physics/using_jolt_physics.html). *Godot Engine (stable) documentation*. Retrieved December 19, 2026.
11. ["Window: requestAnimationFrame() method"](https://developer.mozilla.org/docs/Web/API/Window/requestAnimationFrame). *MDN Web Docs*. Mozilla. Retrieved December 19, 2026.
12. Sanner, Kyle; Li, Alex (2021). ["Optimize for variable refresh rate displays"](https://developer.apple.com/videos/play/wwdc2021/10147/). *WWDC21*. Apple Developer. Retrieved December 19, 2026.
