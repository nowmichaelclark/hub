# Character controllers

---

A **character controller** is the part of a 3D game that moves a player or creature through the world and stops it at walls, floors and ceilings. A dynamic controller is a body that a physics engine moves together with everything else, while a kinematic controller is moved directly by the game. In each step, a kinematic controller sweeps a simple shape such as a capsule along the wanted path, stops at the first hit, and slides the rest of the motion along the surface.

On top of this method sit the rules that make movement feel right: the steepest slope that counts as floor, the height of a step that needs no jump, and a snap that keeps the feet on the ground on the way downhill. A small gap or skin around the shape keeps it from starting a step inside a wall. When it does start inside something, a recovery pass pushes it out.

**Contents**

- 1 Kinematic and dynamic controllers
- 2 Collide and slide
  - 2.1 Sweeps
  - 2.2 Skin and margin
  - 2.3 Recovery from overlap
- 3 Shapes
- 4 Slopes, steps and snapping
  - 4.1 Slope limits
  - 4.2 Steps
  - 4.3 Ground snapping
- 5 Other bodies
- 6 CharacterBody3D in Godot
- 7 See also
- 8 References

## Kinematic and dynamic controllers

A dynamic controller is a rigid body that cannot rotate. The physics engine moves it together with everything else, so it pushes crates and is pushed by them with no extra code, but its motion is harder to predict. A kinematic controller is assumed to start each step free of overlap and to end it free of overlap. Its motion is easier to predict and to program, but it affects other bodies only through code written for that purpose. The Godot documentation says that the Havok engine favors dynamic controllers, while PhysX promotes kinematic ones.[1]

The PhysX guide from NVIDIA lists the problems of dynamic controllers. Forces and impulses do not put a body at an exact place. A character needs infinite friction when it stands on a ramp and none when it slides along a wall. It can bounce a little on landing even with no restitution, it often jumps a little at the top of a ramp where it should stay on the ground, and it is often held upright with extra joints. A fast one can also pass through a thin wall.[2]

The Jolt physics engine offers both kinds. Its `Character` class is a rigid body that cannot turn, which the documentation calls cheap and recommends for simple computer-controlled characters. It is usually not the best choice for a player, who needs a lot of behavior that is not physical. `CharacterVirtual` is more advanced and works only through collision queries.[3]

## Collide and slide

### Sweeps

PhysX and the Rapier physics engine both describe their controllers as a move that slides along obstacles.[2][4] PhysX also gives the general steps for a studio that writes its own. The program sweeps the shape in the wanted direction and moves it to the first hit. It removes the part of the remaining motion that points into the surface, and it sweeps again with what is left. If the shape overlaps something at the start, it is pushed out first.[2]

The number of repeats is limited. In a corner, each new sweep can hit another wall, so an engine stops after a fixed count or when the rest of the motion is very short. Godot's limit is six changes of direction by default.[5] PhysX has a minimum distance below which it stops.[2]

A shape that slides over many triangles can catch on the edges between them, a fault called a ghost collision.[3] [[Tunneling and CCD|Background/Tunneling and CCD]] and [[Jolt Physics in Godot|Background/Jolt Physics in Godot]] cover its causes and settings.

### Skin and margin

Controllers keep a small distance from the world, because a shape that touches a wall exactly can cause numerical problems. PhysX calls this distance the contact offset,[2] Rapier the offset,[4] and Jolt the character padding, 0.02 meters (0.8 in) by default.[6] Unity's skin width is different: it is the depth to which another collider may sink into the controller.[7] Godot has a safe margin of 0.001 meters (0.04 in). If the body is at least that close to another, the two count as colliding, and the body is pushed away before it moves.[5]

The size is a trade. Unity's manual says that a character that often gets stuck most likely has too small a skin width, and it recommends more than 0.01 meters (0.4 in) and more than 10 percent of the radius.[7] Rapier also suggests a larger offset for a character that gets stuck.[4] Godot's class reference says that a larger margin finds walls and floors more reliably, while a smaller one is more exact and helps against visible jitter at very small scale.[5]

### Recovery from overlap

A character can start a step inside something. The PhysX guide names spawning, teleporting, rounding errors and a change of the up direction as causes. Its overlap recovery module moves the character out of static objects and ignores dynamic ones.[2] Jolt has a recovery speed from 0 to 1, where 1, the default, removes the whole overlap in one update.[6]

A change of size can cause overlap too. In PhysX, the position of a controller is the center of its shape, and a new height does not move it. A character that crouches therefore floats above the ground for a few frames, unless its position is corrected as well. A separate call changes the height and keeps the bottom in place. The guide also asks for a check of the free space before a character stands up, because the larger shape may overlap something nearby.[2]

## Shapes

PhysX offers a box that never rotates and a capsule, and recommends the capsule as the default. The rounded bottom of a capsule lifts it over small obstacles, while the box does not get stuck as it turns in a narrow place, because it does not turn.[2] Rapier recommends boxes, balls and capsules because they need less calculation and give fewer rounding errors than other shapes.[4] Godot's troubleshooting page adds that a box takes more space along its diagonal, and that the rounded edge of a capsule makes exact platforming harder.[8]

The round bottom also blurs the rules for steps. In PhysX, a capsule can climb a small obstacle even with a step height of zero, and how far it climbs above the limit depends on its radius and on the length of the move. A stricter mode tries to prevent this.[2]

## Slopes, steps and snapping

### Slope limits

A slope limit is the steepest angle on which a character can walk. The default is 45 degrees in Godot[5] and 50 degrees in Jolt.[9] PhysX can either stop the climb on a slope that is too steep or also force the character to slide down it. It can add invisible walls at the border of such slopes, so that a jump does not carry the character onto them.[2] Rapier uses two angles, one above which a slope cannot be climbed, and one below which gravity causes no sliding.[4]

Godot reports the normal of the collision with the floor and warns that it is not always the same as the normal of the surface.[5] A character at the bottom of a narrow funnel touches only slopes that are too steep. Jolt has a check for this case, so that it still counts as standing.[3]

### Steps

Step climbing, also called auto-stepping, lets a character walk over a curb or a stair without a jump. Unity suggests a step offset between 0.1 and 0.4 meters (4 and 16 in) for a character two meters (6.6 ft) tall.[7] PhysX advises the smallest value that works.[2] Rapier has three settings: the highest step, the narrowest ledge that can hold the character, and whether loose bodies can be stepped on as well.[4]

Jolt's stair function lifts the shape, moves it forward and puts it down again. The default step is 0.4 meters (16 in) up. When a game runs at a high rate, one update covers a very short distance, and the shape may then hit the side of the stair on its way down. In that case, the function tests again 0.15 meters (6 in) ahead.[6]

### Ground snapping

A character that walks off a small step keeps moving horizontally and loses contact with the ground. Snapping looks for the floor below and puts the character back on it.[6] Godot moves the body down by up to its snap length, 0.1 meters (4 in) by default, but not while the body moves upward, so that a jump can leave the floor.[5] In the 4.7.1 source, `move_and_slide` also snaps only a body that stood on the floor after the call before.[10] Rapier likewise snaps only a character that stood on the ground at the start of the step and moves slightly down.[4] Jolt's default reaches 0.5 meters (20 in) down.[6]

## Other bodies

Because of the gap around the shape, a Rapier character usually does not push loose objects by itself. Rapier returns the list of collisions, and a separate function turns it into impulses.[4] In Unity, scripts must apply the forces, and other physics objects cannot push the character at all.[7] PhysX moves a hidden kinematic body along with each controller. That body can show up in ray casts and overlap tests, and a program can mark it to leave it out.[2] In Jolt, ray casts miss a `CharacterVirtual` unless it is given an inner body.[3]

Moving platforms depend on the order of the updates. Jolt's guide notes that a character may hover slightly above an elevator that goes down, because the two move at different times in the frame.[3]

## CharacterBody3D in Godot

`CharacterBody3D` holds a velocity in meters per second and moves with `move_and_slide`, which multiplies it by the time step itself. The class reference calls it a common mistake to multiply by the time step first.[5] The function belongs in the physics step, `_physics_process`.[5]

*Some settings of CharacterBody3D that change how it walks.[5]*

| Property | Default | Effect |
|---|---|---|
| floor_max_angle | 45 degrees | Steepest slope that counts as floor |
| floor_snap_length | 0.1 m | Reach of the ground snap |
| floor_stop_on_slope | On | A standing body does not slide down |
| floor_constant_speed | Off | Same speed uphill and downhill |
| safe_margin | 0.001 m | Distance at which bodies count as touching |

The body has no setting for step height.[5] Godot's separation ray, a shape that moves its end point up to what it hits, can lift a character onto stairs when it is placed beside the main shape.[11] After a move, the functions `is_on_floor` and `is_on_wall` describe the last call only, and `get_real_velocity` gives the speed that the body reached, which on a slope differs from the one that was asked for.[5]

For finer control, `move_and_collide` moves the body along one vector and stops at the first hit. Its option `recovery_as_collision` also reports contacts that only the push-out found, which `CharacterBody3D` uses to find the floor while it snaps. `test_move` does the same check without moving the body, from any given place. With the same option on, it also tells whether the body would touch others there.[12]

## See also

- [[Platformer controllers|Background/Platformer controllers]]
- [[Third-person cameras|Background/Third-person cameras]]
- [[Fixed timesteps|Background/Fixed timesteps]]
- [[Gyms, sandboxes and debug tools|Background/Gyms, sandboxes and debug tools]]
- [[Height queries on terrain|Background/Height queries on terrain]]
- [[Momentum in player movement|Background/Momentum in player movement]]

## References

1. ["Kinematic character (2D)"](https://docs.godotengine.org/en/stable/tutorials/physics/kinematic_character_2d.html). *Godot Engine documentation*. Read from its source in the godot-docs repository, branch 4.7. Retrieved December 25, 2026.
2. ["Character Controllers"](https://nvidia-omniverse.github.io/PhysX/physx/5.4.0/docs/CharacterControllers.html). *PhysX 5.4.0 documentation*. NVIDIA. Retrieved December 25, 2026.
3. ["Architecture of Jolt Physics"](https://github.com/jrouwe/JoltPhysics/blob/master/Docs/Architecture.md). *Jolt Physics documentation*. Retrieved December 25, 2026.
4. ["Character controller"](https://rapier.rs/docs/user_guides/rust/character_controller). *Rapier documentation*. Dimforge. Retrieved December 25, 2026.
5. ["CharacterBody3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/CharacterBody3D.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
6. ["CharacterVirtual.h"](https://github.com/jrouwe/JoltPhysics/blob/master/Jolt/Physics/Character/CharacterVirtual.h). *Jolt Physics source code*. Retrieved December 25, 2026.
7. ["Character Controller component reference"](https://docs.unity.com/en-us/engine/current/manual/physics-section/physics-overview/character-control-section/class-character-controller). *Unity 6000.6 Manual*. Unity Technologies. Retrieved December 25, 2026.
8. ["Troubleshooting physics issues"](https://docs.godotengine.org/en/stable/tutorials/physics/troubleshooting_physics_issues.html). *Godot Engine documentation*. Read from its source in the godot-docs repository, branch 4.7. Retrieved December 25, 2026.
9. ["CharacterBase.h"](https://github.com/jrouwe/JoltPhysics/blob/master/Jolt/Physics/Character/CharacterBase.h). *Jolt Physics source code*. Retrieved December 25, 2026.
10. ["character_body_3d.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/scene/3d/physics/character_body_3d.cpp). *Godot Engine source code* (4.7.1). Retrieved December 26, 2026.
11. ["SeparationRayShape3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/SeparationRayShape3D.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.
12. ["PhysicsBody3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/PhysicsBody3D.xml). *Godot Engine class reference* (4.7.1). Retrieved December 25, 2026.

*Categories: Game physics | Collision detection | Game programming*
