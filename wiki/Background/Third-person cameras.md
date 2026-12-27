# Third-person cameras

---

**Third-person cameras** are the virtual cameras of games that show the player's character from outside its body, usually from behind and above, and that move during play to keep the character and its surroundings in view. A third-person camera has to follow the character without jerky motion, keep walls, trees and the ground from coming between the camera and the character, and give the player a view that helps them judge distance and aim. John Nesky, the camera designer of Journey, summed up the stakes in his GDC 2014 talk "50 Camera Mistakes": cameras are noticed most when they fail.

Common methods include a dead zone in which the character can move without the camera reacting, damped springs instead of hard limits, ray and sphere casts that detect obstacles, and making objects near the camera transparent. Each game balances automatic framing against control by the player, often through the right stick of a gamepad.

**Contents**

- 1 Design goals
- 2 Following and smoothing
- 3 Collision and occlusion
  - 3.1 Casts in Godot
- 4 Framing and automatic cameras
- 5 See also
- 6 References

## Design goals

Nesky, who designed the dynamic camera of Journey at thatgamecompany, gave the talk "50 Camera Mistakes" at GDC 2014. It covered the ways that cameras fail players: disorienting them, distorting their judgment of depth, blocking their line of sight, causing motion sickness or simply not helping.[1] He argued that a camera can be a strong tool for telling a story, but that it must first serve the player.[1] Game Developer reported his main point as the observation that cameras are most noticeable when they fail, and described his title at the studio as "feel engineer".[2]

Andreas Buehler, writing in 2019, gathered common camera problems in recent games. In Final Fantasy XV, trees, leaves and plants often hide the view; in Dark Souls 3 the camera sits close to the character and can cling to the legs of huge enemies; and in Gears of War 4, camera shake together with sideways turning and vertical movement can make players feel sick.[3] He names Super Mario 64 as a reference point: its camera is a visible character, Lakitu, which the player can control to look around the world.[3]

## Following and smoothing

Mark Haigh-Hutchinson of Retro Studios advises in his book Real-Time Cameras against hard limits on the camera's motion, because they tend to cause unwanted jerks. He recommends damped springs, or forces that pull the camera toward good places and push it away from bad ones, so that it responds smoothly when it reaches a limit of distance.[4] Such forces must act only when they are needed, or the camera can swing back and forth.[4] Buehler notes that a camera that follows with a delay, steadied like a camera on a boom, reduces nausea, and that its speed matters too.[3]

Yoann Pignole described a free move zone for a third-person camera in 2015. The zone is an invisible upright cylinder that moves with the camera and stays at the center of the screen, and the character can move inside it without any reaction from the camera, which gives a sense of freedom.[5] When the character leaves the cylinder, the camera moves and turns to bring it back inside, with one smoothing value that sets whether the camera responds at once or more elastically.[5] For jumps, the camera first tilts up to a maximum angle and only then moves up, and after a landing it eases back to its normal position. Pignole wrote that players usually want the camera back quickly in the air, because they need to see where they will land, and that the method suits platform and exploration games better than shooters.[5]

Unity's Cinemachine package builds the same ideas into its Rotation Composer. Its dead zone is an area of the screen, sized as a fraction of the screen's width and height, in which the target can move with no reaction from the camera.[6] Around it is a soft zone: when the target enters it, the camera turns to bring the target back into the dead zone, at a speed set by a damping value, and larger values make the camera slower and heavier.[6] Hard limits mark an outer area that the target can never enter.[6] A lookahead time turns the camera toward where the target will be that many seconds later, but it can amplify noise in the animation and make the camera jitter.[6]

## Collision and occlusion

The simplest way for a camera to sense the world is a ray cast, a line traced from one point to another to find what it hits. Haigh-Hutchinson notes that a ray can pass through small openings without registering a hit, and that more rays or a separate collision mesh made only for the camera can help.[4] Rays that fail to reach the character can push the camera away from the side where they were blocked.[4] A volume cast sweeps a sphere, a capsule or a box through the world instead, and it can test whether the camera fits in a narrow space; it can be approximated with several rays around the edge of the shape.[4] The camera itself is often treated as a sphere, whose radius should be larger than the distance to the near clipping plane, so that walls do not cut into the picture.[4]

To test whether the character can be seen, a game can draw the scene from a possible camera position with the character in a unique color and check whether that color appears, or it can examine the depth buffer.[4] Haigh-Hutchinson writes that cameras that predict the character's movement are more likely than purely reactive ones to avoid being blocked, at some cost in speed, and that doorways need a fail-safe, because a closing door can leave the camera on the wrong side.[4]

Games also hide what blocks the view instead of moving around it. The Witcher 3 makes objects close to the camera transparent with dithering, Super Mario Sunshine shows a dark outline of the character through walls, For Honor lets the camera pass through objects and marks the edge of the screen when it is inside one, and A Hat in Time uses short feelers around the camera to detect nearby objects and steer around them.[3] Buehler reports that sphere colliders often cause the camera of Assassin's Creed Syndicate to bounce off the walls of narrow London alleys.[3]

### Casts in Godot

Godot has a ready node for this task. `SpringArm3D` casts a ray, or a shape when one is set, along its own Z axis, and moves its children to the place of the hit. A margin, 0.01 meters by default, keeps the children from sitting exactly on the surface. The character's own body may have to be left out of the check.[7] The source code of Godot 4.7.1 subtracts the margin only after a ray cast. When a shape is set, the margin has no effect. Without a shape, but with a `Camera3D` as a direct child, the node casts a small pyramid made from the camera's near plane instead of a ray, again without the margin.[8]

A game that makes its own casts meets a rule that is easy to miss. `cast_motion`, which moves a shape along a line and returns how far it can go, ignores every body that the shape already touches at the start. The class reference points to `collide_shape` for finding those bodies.[9] When a character hangs on a wall or stands under an overhang, a camera sphere that starts at the character's head can touch the rock at once. The cast then reports that the way is free, and the camera goes through the wall. A complete check therefore tests for overlap at the start point before it trusts the cast, and starts the cast from a clear point if there is one. The mirror of this rule is that a cast also says nothing about a body that is left out of the physics world, such as ground whose [[collision is made only near the player|Background/Cheap physics in a large 3D world]].

## Framing and automatic cameras

An automatic camera can help or get in the way. In The Last Guardian, the camera often turns to the second character when the player stands still, which hinders exploring, while Batman: Arkham Asylum keeps the camera to one side during exploration and centers it and zooms out during fights and sprints.[3] In Elder Scrolls Online, the camera is not centered on the character, so the targeting marker misses where the character aims.[3]

Pignole's camera has a separate free mode that starts when the player moves the right stick. In that mode the camera only moves and does not turn, and it goes back to its normal setup when the character leaves the zone at the front and the player has let go of the stick.[5] Haigh-Hutchinson describes paths laid down by designers as another way to frame a scene. They give full control of the camera's position but can feel restrictive, so a camera can instead treat the path as a place that it moves toward more freely.[4]

## See also

- [[Gamepad-first controls|Background/Gamepad-first controls]]
- [[Platformer controllers|Background/Platformer controllers]]
- [[Spatial partitioning|Background/Spatial partitioning]]
- [[Game feel and juice|Background/Game feel and juice]]
- [[Climbing in games|Background/Climbing in games]]
- [[Character controllers|Background/Character controllers]]
- [[Springs and smoothing|Background/Springs and smoothing]]
- [[Hysteresis|Background/Hysteresis]]
- [[Motion sickness in games|Background/Motion sickness in games]]
- [[Height queries on terrain|Background/Height queries on terrain]]

## References

1. Nesky, John (2014). ["50 Camera Mistakes"](https://gdcvault.com/play/1020460/50-Camera). *GDC Vault*. Retrieved December 15, 2026.
2. ["Video: 50 common game camera mistakes, and how to fix them"](https://gamedeveloper.com/design/video-50-common-game-camera-mistakes----and-how-to-fix-them). *Game Developer*. November 17, 2015. Retrieved December 15, 2026.
3. Buehler, Andreas (November 11, 2019). ["Third Person Camera View in Games - a record of the most common problems in modern games, solutions taken from new and retro games"](https://www.gamedeveloper.com/design/third-person-camera-view-in-games-a-record-of-the-most-common-problems-in-modern-games-solutions-taken-from-new-and-retro-games). *Game Developer*. Retrieved December 15, 2026.
4. Haigh-Hutchinson, Mark (July 1, 2009). ["Real-Time Cameras: Navigation and Occlusion"](https://gamedeveloper.com/design/real-time-cameras---navigation-and-occlusion). *Game Developer*. Retrieved December 15, 2026.
5. Pignole, Yoann (September 28, 2015). ["Third person camera design with free move zone"](https://gamedeveloper.com/design/third-person-camera-design-with-free-move-zone). *Game Developer*. Retrieved December 15, 2026.
6. ["Rotation Composer"](https://docs.unity3d.com/Packages/com.unity.cinemachine@3.1/manual/CinemachineRotationComposer.html). *Cinemachine* (3.1). Unity Technologies. Retrieved December 15, 2026.
7. ["SpringArm3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/SpringArm3D.xml). *Godot* class reference source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
8. ["scene/3d/physics/spring_arm_3d.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/scene/3d/physics/spring_arm_3d.cpp). *Godot* source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
9. ["PhysicsDirectSpaceState3D.xml"](https://github.com/godotengine/godot/blob/4.7.1-stable/doc/classes/PhysicsDirectSpaceState3D.xml). *Godot* class reference source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
