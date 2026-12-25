# Ragdolls and dismemberment in 3D

---

In game physics, **ragdolls and dismemberment in 3D** are the methods that let a character's body fall, tumble and come apart under simulation instead of playing a made animation. A ragdoll is a set of rigid bodies, usually one for each main bone of the skeleton, held together by joints whose limits keep the limbs in a natural range. Each body follows either the animation or the physics engine, and a game changes that choice at run time: all bones at once when a character dies, or only some bones in a partial ragdoll, such as a limp arm. A ragdoll can also chase an animated pose through velocities or joint motors, so that it follows the motion and still reacts to hits.

Dismemberment removes a limb by breaking the joint that holds it to its parent and hiding the bone that moved that part of the mesh. After a fall, the engine lets the bodies come to rest and then puts them to sleep, so that they cost little until something wakes them. Unity, Unreal Engine, Godot and Jolt Physics each provide tools for these steps. An early game example is Hitman: Codename 47, whose corpses were stick figures made of particles and distance constraints. Soldier of Fortune split each enemy into many hit locations for its wounds and gore, and Stair Dismount made a game of scoring the injuries of a ragdoll that falls down a flight of stairs.

| **Ragdolls and dismemberment in 3D** | |
|---|---|
| Field | Game physics; character animation |
| Made of | One rigid body per main bone; joints with angle limits |
| Typical joints | Hinge for elbows and knees; cone for shoulders, hips and neck |
| Engine tools | Unity Ragdoll Wizard; Unreal Physics Asset; Godot PhysicalBoneSimulator3D; Jolt RagdollSettings |
| Animation or physics | Kinematic bodies follow the animation; dynamic bodies follow forces |
| Partial ragdoll | Simulate a list of named bones, or the bones below one bone |
| Dismemberment | Break the joint; hide the bone |
| Settling | Sleep when bodies stay slow, for 0.5 seconds by default in Jolt |
| Early example | Hitman: Codename 47, with corpses as particle stick figures |

**Contents**

- 1 Definition
- 2 Building a ragdoll
  - 2.1 Bodies and joints
  - 2.2 Collisions between parts
- 3 Switching between animation and ragdoll
  - 3.1 Turning simulation on
  - 3.2 Driving toward a pose
  - 3.3 Partial ragdolls
- 4 Dismemberment
- 5 Settling and freezing
- 6 Examples in games
- 7 See also
- 8 References

## Definition

Unity's manual defines a ragdoll as a set of colliders, Rigidbody components and joints added to a humanoid character, used for effects such as collisions on impact and the death of a character.[1] Unreal Engine stores the same data in a Physics Asset, which holds the rigid bodies and constraints of one ragdoll for a skeletal mesh. Epic Games notes that the body need not be human, and that each skeletal mesh has only one Physics Asset.[2] The Godot documentation says that ragdolls use physics to give procedural animation, and that many games use them for deaths.[3]

Each rigid body in an engine has a motion type. Jolt Physics lists three: a static body neither moves nor simulates, a kinematic body moves only by the velocities that the program gives it, and a dynamic body moves under forces.[4] Unity has a single switch for this choice, Is Kinematic. When it is on, the physics system can no longer move or rotate the body with forces, and only a change to its transform moves it.[5]

## Building a ragdoll

### Bodies and joints

Unity's Ragdoll Wizard makes a ragdoll from a rigged, skinned character. The user assigns the limbs one by one, or fills them in automatically from the character's Animator if it has a Humanoid avatar, and the wizard then adds a Rigidbody, a Character Joint and a collider to each bone that was assigned.[6] A Character Joint is a ball-and-socket joint with a separate limit on each axis. Its twist limits give a lower and an upper angle for rotation about the bone's own axis, while its two swing limits are symmetric, so that a value of 30 allows rotation from -30 to 30 degrees.[7]

In Godot, a PhysicalBoneSimulator3D node is the parent of the PhysicalBone3D bodies and controls their simulation. The editor can generate the bodies, their collision shapes and their joints from the skeleton, and the tutorial advises deleting utility bones and parts too small to matter, such as single fingers, to lower the cost of the simulation.[3] Each physical bone has a joint type. The tutorial warns that pin joints can make the body crumple, and it suggests hinge joints for elbows and knees and cone joints for shoulders, hips and the neck, with angular limits turned on for the hinges and a swing span of usually 20 to 90 degrees for the cones.[3]

Jolt's RagdollSettings class joins a skeleton, one part for each joint of that skeleton, and a list of extra constraints for bodies that are not parent and child. Each part holds its rigid body and the constraint that links it to its parent. Jolt can give the constraints near the root of the skeleton a higher priority than those near the hands and feet, and it has a function, Stabilize, that makes the [[ragdoll's joints|Background/Ragdoll joints and solver stability]] more stable.[8]

### Collisions between parts

The bodies on either side of a joint usually overlap, so engines turn off some of the collisions inside one ragdoll. Jolt's DisableParentChildCollisions function puts every body of the ragdoll in one collision group, gives each body a sub-group equal to its joint index, and turns off collisions between each joint and its parent. If it is given a pose, it also turns off collisions between parts that overlap by more than a set distance.[8] In Jolt's group filter table, bodies in different groups always collide, while bodies in the same group with matching filters collide only if the table allows that pair of sub-groups.[9]

The character's own movement controller can also hit the ragdoll. Godot's tutorial notes that the capsule of a CharacterBody3D can collide with the inactive bodies of its own ragdoll, which makes the character bounce or get stuck. It avoids this with collision layers and masks, or with collision exceptions set from code.[3]

## Switching between animation and ragdoll

### Turning simulation on

The simplest switch hands every bone to physics at once, as at the death of a character. In Godot, the method physical_bones_start_simulation makes the physical bones respond to the physics world, and physical_bones_stop_simulation turns them off again.[10] The simulator's Influence property sets how strongly the physics result overrides the animation; its default of 1.0 overrides it fully.[3]

In Unreal, the SetSimulatePhysics node turns simulation on or off for a component. On a skeletal mesh it acts on the bodies of the mesh and does not detach the component from its parent.[11] The SetPhysicsBlendWeight node takes a weight in which 1.0 turns simulation on and 0.0 turns it off. It keeps each body's own setup, so bodies that are set as fixed do not simulate.[12]

Jolt's Ragdoll class has a SetPose function that moves every body of the ragdoll to a given pose at once. Jolt suggests calling ResetWarmStart after it, to clear the impulses that the constraints kept from earlier frames.[13]

### Driving toward a pose

A ragdoll can also follow an animation while it stays physical, so that it pushes against the world and reacts to it. Jolt offers two ways. DriveToPoseUsingKinematics sets a velocity on each body so that the body reaches the target pose within the given time. DriveToPoseUsingMotors turns on the motor of each constraint instead, and one form of it also takes the previous pose, so that it can drive both a target position and a target velocity.[13] Jolt's motors push two bodies toward a relative position or orientation. They have four states, Off, Velocity, Position and PositionAndVelocity, and a limit on the force or torque that they may use.[4]

### Partial ragdolls

A partial ragdoll simulates only some bones while the others keep following the animation. Godot's physical_bones_start_simulation takes an optional list of bones, and only the bones in the list then simulate.[10] The tutorial warns that the list holds bone names, not node names, and that a name that does not exist gives no error.[3] Unreal's SetAllBodiesBelowSimulatePhysics node turns simulation on or off for the bodies below a named bone, with an option to include that bone itself.[14]

The bones that follow the animation are moved as kinematic bodies. Jolt's MoveKinematic sets the velocity of a body so that it arrives at a target position and rotation in a given time.[15] Unity warns against moving kinematic Rigidbody components that are joined to other bodies by writing to their Transform directly. That skips the step in which the physics engine works out their velocities, and the solver then gives unwanted results.[16]

## Dismemberment

A limb comes off a ragdoll when the joint that holds it to its parent breaks, and the part of the mesh that it moved is then hidden or replaced. Unity's Character Joint has a Break Force and a Break Torque, the force and the torque that must act on the joint for it to break.[7] Unreal has a BreakConstraint node for a gore mesh. It takes the name of the bone whose constraint should break, an impulse to apply and the location of the hit.[17]

Unreal's HideBoneByName node hides a bone, at present only by giving it a scale of zero. It keeps a list of hidden bones and updates the list when the level of detail changes, and an option sets what happens to the physics bodies of the hidden bones.[18] Jolt does not wake the bodies around a body that is removed from the world. The program can wake them with ActivateBodiesInAABox over the bounds of the removed body.[4]

## Settling and freezing

A fallen ragdoll should come to rest and stop using processor time, and engines do this by putting bodies to sleep. In Jolt, dynamic bodies that touch or share a constraint form an island. If all the bodies of an island are at rest at the end of a step, the whole island sleeps: its bodies still take part in collision detection but do not move, and they wake when an awake body touches them.[4] By default, a Jolt body may sleep after three points on it, the center of mass and the centers of two faces of its bounding box, have all moved slower than 0.03 meters per second (1.2 in/s) for 0.5 seconds.[19] The Ragdoll class has an Activate function that wakes all of its bodies, and an IsActive function that checks whether any of them is awake.[13] Godot's PhysicalBone3D has a can_sleep property. When it is on, a body that has stopped moving is deactivated and takes no part in the simulation.[20]

Freezing goes further than sleep, since the body no longer responds to physics at all. A Unity body with Is Kinematic turned on can no longer be moved by forces.[5] Jolt's static motion type is for bodies that neither move nor simulate.[4]

## Examples in games

Thomas Jakobsen, head of research and development at IO Interactive, described the character physics of Hitman: Codename 47 in an article that Game Developer dates January 21, 2003. The game's corpses were stick figures: [[particles|Background/Verlet and position-based dynamics]] joined by stick constraints that hold a fixed distance. Two bodies that share one particle form a pin joint, and two bodies that share two particles form a hinge.[21] Joint limits came from inequality constraints that stop two particles from getting too close, and similar constraints between the knees kept the legs from crossing. Rotation about the long axis of a limb was not simulated, which Jakobsen says made the simulation much faster. When the player dragged a body, a hand, the neck or a foot was pinned to the player's hand, and a particle with an inverse mass of zero could not move at all.[21]

Raven Software's first-person shooter Soldier of Fortune, which Activision published, ran on a much-changed form of the Quake II engine. A GameSpot preview by Amer Ajami described Raven's GHOUL system, which gave each enemy model 26 hit locations, each with its own pain reaction, and which also produced the game's blood and gore.[22] GameSpot's review says that a shotgun blast could take off limbs and heads, and that the gore could be turned off or avoided with a separate bloodless version. The reviewer also found the death animations repetitive, and said that the reaction to a hit on one part of the body stayed much the same each time.[23]

Stair Dismount, also called Porrasturvat, is a game by Jetro Lauha that came out in August 2002. Lauha's site names the studio Secret Exit as the developer of the newer Dismount games and the owner of the series.[24] His own list of awards gives the game first place in the game development competition at Assembly 2002, and a technical achievement award at IGF Mobile in 2010 for the iOS version. His work history lists the iOS and Android versions of 2009 to 2012 under Secret Exit.[25] In Robert Corra's review of the mobile version for 148Apps, the player aims at one of six staircases and times a power gauge to send a crash test dummy down the steps. When the body stops, the game gives a score and a breakdown of the injuries by body part. The review counts the original series among the earliest games built on ragdoll physics.[26]

Nabi Studios describes Toribash as a fighting game built on a physics sandbox, in which players design the moves themselves. Players control the joints of their character's body to copy the movement of real muscles, and the game's site advertises blood and gore.[27]

## See also

- [[Active ragdolls|Background/Active ragdolls]]
- [[Gaits for a body with missing limbs|Background/Gaits for a body with missing limbs]]
- [[Procedural animation|Background/Procedural animation]]
- [[Cloth, thread and seams|Background/Cloth, thread and seams]]
- [[Plush squish and secondary motion|Background/Plush squish and secondary motion]]
- [[Getting up after a fall|Background/Getting up after a fall]]
- [[Health and injury in games|Background/Health and injury in games]]
- [[Buoyancy and drag in game physics|Background/Buoyancy and drag in game physics]]

## References

1. ["Ragdoll physics"](https://docs.unity.com/en-us/engine/6000.3/manual/physics-section/physics-overview/ragdoll). *Unity 6.3 User Manual*. Unity Technologies. Retrieved December 19, 2026.
2. ["Physics Asset Editor in Unreal Engine"](https://dev.epicgames.com/documentation/en-us/unreal-engine/physics-asset-editor-in-unreal-engine). *Unreal Engine documentation*. Epic Games. Retrieved December 19, 2026.
3. ["Ragdoll system"](https://docs.godotengine.org/en/stable/tutorials/physics/ragdoll_system.html). *Godot Engine (stable) documentation*. Retrieved December 19, 2026.
4. ["Architecture of Jolt Physics"](https://jrouwe.github.io/JoltPhysics/). *Jolt Physics documentation*. Retrieved December 19, 2026.
5. ["Rigidbody component reference"](https://docs.unity.com/en-us/engine/6000.3/manual/physics-section/physics-overview/rigidbody/class-rigidbody). *Unity 6.3 User Manual*. Unity Technologies. Retrieved December 19, 2026.
6. ["Create a ragdoll"](https://docs.unity.com/en-us/engine/6000.6/manual/physics-section/physics-overview/ragdoll/wizard-ragdoll-wizard). *Unity 6.6 User Manual*. Unity Technologies. Retrieved December 19, 2026.
7. ["Character Joint component reference"](https://docs.unity.com/en-us/engine/6000.3/manual/physics-section/physics-overview/joints-section/class-character-joint). *Unity 6.3 User Manual*. Unity Technologies. Retrieved December 19, 2026.
8. ["RagdollSettings class reference"](https://jrouwe.github.io/JoltPhysics/class_ragdoll_settings.html). *Jolt Physics documentation*. Retrieved December 19, 2026.
9. ["GroupFilterTable class reference"](https://jrouwe.github.io/JoltPhysics/class_group_filter_table.html). *Jolt Physics documentation*. Retrieved December 19, 2026.
10. ["PhysicalBoneSimulator3D"](https://docs.godotengine.org/en/stable/classes/class_physicalbonesimulator3d.html). *Godot Engine (stable) documentation*, class reference. Retrieved December 19, 2026.
11. ["Set Simulate Physics"](https://dev.epicgames.com/documentation/en-us/unreal-engine/BlueprintAPI/Physics/SetSimulatePhysics). *Unreal Engine Blueprint API*. Epic Games. Retrieved December 19, 2026.
12. ["Set Physics Blend Weight"](https://dev.epicgames.com/documentation/en-us/unreal-engine/BlueprintAPI/Physics/SetPhysicsBlendWeight). *Unreal Engine Blueprint API*. Epic Games. Retrieved December 19, 2026.
13. ["Ragdoll class reference"](https://jrouwe.github.io/JoltPhysics/class_ragdoll.html). *Jolt Physics documentation*. Retrieved December 19, 2026.
14. ["Set All Bodies Below Simulate Physics"](https://dev.epicgames.com/documentation/en-us/unreal-engine/BlueprintAPI/Physics/SetAllBodiesBelowSimulatePhysics). *Unreal Engine Blueprint API*. Epic Games. Retrieved December 19, 2026.
15. ["BodyInterface class reference"](https://jrouwe.github.io/JoltPhysics/class_body_interface.html). *Jolt Physics documentation*. Retrieved December 19, 2026.
16. ["Joint and Ragdoll stability"](https://docs.unity.com/en-us/engine/6000.3/manual/physics-section/physics-overview/ragdoll/ragdoll-stability). *Unity 6.3 User Manual*. Unity Technologies. Retrieved December 19, 2026.
17. ["Break Constraint"](https://dev.epicgames.com/documentation/en-us/unreal-engine/BlueprintAPI/Physics/BreakConstraint). *Unreal Engine Blueprint API*. Epic Games. Retrieved December 19, 2026.
18. ["Hide Bone by Name"](https://dev.epicgames.com/documentation/en-us/unreal-engine/BlueprintAPI/Components/SkinnedMesh/HideBonebyName). *Unreal Engine Blueprint API*. Epic Games. Retrieved December 19, 2026.
19. ["PhysicsSettings struct reference"](https://jrouwe.github.io/JoltPhysics/struct_physics_settings.html). *Jolt Physics documentation*. Retrieved December 19, 2026.
20. ["PhysicalBone3D"](https://docs.godotengine.org/en/stable/classes/class_physicalbone3d.html). *Godot Engine (stable) documentation*, class reference. Retrieved December 19, 2026.
21. Jakobsen, Thomas (January 21, 2003). ["Advanced Character Physics"](https://www.gamedeveloper.com/programming/advanced-character-physics). *Game Developer*. Retrieved December 19, 2026.
22. Ajami, Amer. ["Soldier of Fortune Shots"](https://www.gamespot.com/articles/soldier-of-fortune-shots/1100-2447358/). *GameSpot*. Retrieved December 19, 2026.
23. ["Soldier of Fortune Review"](https://www.gamespot.com/reviews/soldier-of-fortune-review/1900-2533096/). *GameSpot*. Retrieved December 19, 2026.
24. Lauha, Jetro. ["Dismount"](https://jet.ro/dismount). *jet.ro*. Retrieved December 19, 2026.
25. Lauha, Jetro. ["About"](https://jet.ro/?p=2). *jet.ro*. Retrieved December 19, 2026.
26. Corra, Robert (November 25, 2009). ["Stair Dismount"](https://www.148apps.com/reviews/stair-dismount). *148Apps*. Retrieved December 19, 2026.
27. ["Toribash"](https://www.toribash.com/). *Nabi Studios*. Retrieved December 19, 2026.
