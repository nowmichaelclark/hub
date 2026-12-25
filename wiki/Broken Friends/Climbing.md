# Climbing

**Climbing** in Broken Friends is a state of the Rust character controller, not a physics simulation. The bear holds a wall with ray casts, moves along it with its input projected onto the wall plane, and drops back to walking, falling or a mantle when the wall ends. Mikey asked for a bear that can climb (decision R11). This page gives the method, the sources behind it and what the first build (S-107) learned.

## Method

The controller uses no physics bodies for the climb. The steps below are the plan of the 2026-11-14 research run; the build follows them with ray casts only.

- **Start.** The player pushes into a surface steeper than about 50 to 60 degrees, and a forward cast hits it within reach.
- **Move.** The input is projected onto the plane of the wall. Each frame, a short cast along the negative normal finds the wall again. Averaging 3 to 5 cast normals smooths corners.
- **Stop.** When the normal is flat enough to walk on, the bear walks. When a cast above the head misses and a down-cast at the top hits flat ground, the bear mantles: a timed move over the edge.
- **Jump off.** Climbing is off for a short time after a jump, so the bear does not grab the wall again at once. In the build, the bear keeps its speed for 0.4 s after a jump off, because the walk code would otherwise stop all speed in the air when the player gives no direction.
- **Stamina.** The drain depends on the slope and is zero while the bear does not move. A climb-jump costs a fixed amount. This follows the stamina rule of *The Legend of Zelda: Breath of the Wild* (Vidqvist's thesis, section 3.2.2).
- **Grip.** Each surface has a grip value from 0 to 1, from its material or from a procedural field such as wet, oil or sand. The slide speed is `max(0, gravity_along_wall * (1 - grip) - hold_force)`. Low grip gives a slow slide. With no stamina, or very low grip, the bear falls or tumbles and keeps its momentum.
- **Scale.** The bear is 0.40 m tall and reaches about 0.15 to 0.2 m. Every cast length is set for the bear, not for a human.
- **Hands and feet.** Built after the first climb, in row S-122. Each hand and foot holds one place on the wall and steps to a new hold when the body moves away from it. The game does this with its own code, because Godot's IK nodes need a skeleton and the bear has none. [[The bear|Broken Friends/The bear]] describes it, under "Hands and feet on a wall".

## What the first build learned

The code of the movement is `rust/game/src/climb.rs`. It has no shape casts.

- Terrain3D v1.1.0 makes collision near the camera, and physics ray casts hit it, also in a headless run. The hit normal is the normal of one triangle, 1 m wide, so it changes in steps. [[Jolt Physics in Godot|Background/Jolt Physics in Godot]] explains how such ground shapes work.
- Do not place the bear at "hit point plus hit normal times distance" every frame. When the smooth normal and the hit normal differ, a bear that holds still creeps along the wall. The bear stays on the ray instead.
- One ray in the move direction finds the ground below the feet and a second wall in an inner corner. If the ray to the wall misses, one ray from behind the corner finds the top of a ledge.

## Sources

| Source | What it gave | License |
|---|---|---|
| Catlike Coding, [Movement 8: Climbing](https://catlikecoding.com/unity/tutorials/movement/climbing/) | The core loop: wall-relative input, corners, overhangs, jump off. The logic was ported to Rust. | Code MIT-0; the text is CC BY-NC-SA, so it is not copied |
| [AitorSimona/Traverser](https://github.com/AitorSimona/Traverser) | Ledge mantling without hand-placed markers | Not confirmed; study only |
| [conankzhang/procedural-climbing](https://github.com/conankzhang/procedural-climbing) | Surface following in the style of Breath of the Wild, in Unity | Not confirmed; study only |
| [wynterCG/grip_up](https://github.com/wynterCG/grip_up) | A Godot 4.7 and Jolt project. Its climb is physics-based, which is not our method, but its IK rig only renders | Not confirmed |
| GDC 2017, "Breaking Conventions with Breath of the Wild" | Design: walls are climbable, and gliding gets you down | Talk |

Check each license again before you copy any code.

## Since the first build

Three things came after the first build and follow decisions R20 and R21. Jump makes the bear hop up the wall for some stamina, jump with the stick away from the wall pushes it off, and a let-go button drops it. The limbs that the bear still has set what it can climb ([[Coming apart|Broken Friends/Coming apart]]). In November 2026 Mikey found the climb, the stamina and the camera good during a climb, and asked for no rest ledges yet (`plan/play-notes.md`). The tuning of the holds waits for his next play. Ideas for later, such as paws on the edge at a mantle, are in `plan/inbox.md`.

## See also

- [[The bear|Broken Friends/The bear]]
- [[Character controllers|Background/Character controllers]]
- [[Procedural animation|Background/Procedural animation]]
- [[Climbing in games|Background/Climbing in games]]
- [[Diegetic interfaces|Background/Diegetic interfaces]]
- [[Traversal in games|Background/Traversal in games]]
