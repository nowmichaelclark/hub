# Gyms, sandboxes and debug tools

---

Game developers build test levels and debug tools to measure and tune a game while it runs. A metrics test map is a level that works as a measuring stick for how high, how far and how fast a character can move. A playground or sandbox goes further and puts those measurements into play, so that a team can judge whether the movement is fun. Many of the measured values are settings of an engine's character controller, such as the highest step that a character can climb and the steepest slope that it can walk on, and level designers also fix sizes such as the height of a wall that looks climbable. Debug tools show what the game normally hides: collision shapes, rays and paths can be drawn over the running game, and lines can be drawn for a set time. Engines can pause a game, step it one frame at a time and run it in slow motion, and immediate-mode interface libraries let programmers add small panels that change values while the game runs.

**Contents**
- 1 Gyms and playgrounds
- 2 Step heights and other metrics
- 3 Drawing what the game hides
- 4 Pausing, stepping and slow motion
- 5 Tuning panels
- 6 See also
- 7 References

## Gyms and playgrounds

Andrew Yoder, in an article adapted from his talk at the Level Design Workshop of the 2019 Game Developers Conference, describes the metrics test map as "the 3D equivalent of a meter stick", a map that shows how high, how far and how fast a character can go. He writes that such maps cannot show whether those values are fun, and proposes a "metrics playground" in its place: a test space where the measurements are tied to play.[1]

On one project in early production, his team built a playground for a game with a close third-person camera and moves such as a double jump, mantling, sprinting and crouching. The game had gunplay, so the playground could spawn enemies to shoot and others to avoid, and the team could test the whole game in one place and tune it quickly. Yoder notes that the final levels would probably not look like the playground, because its purpose was to find the basics of the game. He used the game Quake for most of his own playground experiments, with its bunny hopping, circle jumping and rocket jumping.[1]

## Step heights and other metrics

The values that a metrics map measures are often settings of the engine's character controller. Unity's Character Controller has a step offset, the highest stair that the character will step up, and a slope limit, the steepest slope that it will climb. The manual advises a capsule about 2 meters (6.6 ft) tall for a human-like character and a step offset between 0.1 and 0.4 meters (4 and 16 in) for a human of that size, and a step offset larger than the capsule's height causes an error.[2] Unreal Engine's Character Movement Component has a maximum step height and a walkable floor angle, the steepest surface that still counts as walkable.[3] Epic's documentation gives that angle a default of about 45 degrees, and a character on a steeper surface either cannot climb it or loses its footing and slides down.[4] In Godot, the `floor_max_angle` of a `CharacterBody3D` is the steepest slope that still counts as a floor and not as a wall, and its default is also 45 degrees.[5]

Level designers set sizes for the world as well as for the character. In a 2016 article in PC Gamer, Matt West, the level design director of Ubisoft Toronto, said that walls 3 meters (10 ft) high look as if a player can climb them and walls 5 meters (16 ft) high look as if a player cannot, so he never approves a wall 4 meters (13 ft) high, which leaves players unsure.[6] The article's writer, Tyler Wilde, added that a game in which players scale walls would be poor if most of its walls could not be scaled.[6]

## Drawing what the game hides

The Godot engine has a Debug menu with options that draw hidden data in the running game. Visible Collision Shapes shows the collision shapes and raycast nodes of both 2D and 3D scenes. Visible Paths shows the curves that path nodes use, Visible Navigation shows navigation meshes and polygons, and Visible Avoidance shows the shapes, radiuses and velocities of objects that steer around each other.[7]

Unity's `Debug.DrawRay` method draws a line in the Scene view of the editor, and in the Game view as well when the drawing of gizmos is turned on there. A duration sets how long the line stays visible after the frame in which it is drawn; with the default of 0, the line lasts one frame. With depth testing on, objects nearer to the camera hide the line.[8]

## Pausing, stepping and slow motion

Godot's editor can run the game inside the editor, always in a separate process so that a crash in the game does not crash the editor. A bar above the game has a Pause button (F9), which stops physics and idle frames but still renders the game and takes input, so that a developer can select nodes and inspect their properties. While the game is paused, Frame advance (F10) moves the game on by one frame. The documentation suggests this for short events such as collisions, which are hard to inspect at full speed.[9]

The same bar has a game speed menu, for slow motion or for speeding up mechanics that normally take a long time. The chosen speed multiplies any `Engine.time_scale` that the game sets, and it also multiplies the physics tick rate, so that a speed of 0.5 halves the tick rate and a speed of 4.0 makes it four times as fast. In its 2D and 3D interaction modes, the bar turns off game input and lets the developer select nodes in the running game and change their properties. Those changes are lost when the game stops, unless the developer edits the nodes in the editor's own scene tree with Synchronize Scene Changes turned on.[9][7]

## Tuning panels

Dear ImGui is a C++ library for building user interfaces that is designed for content creation tools and visualization and debug tools rather than for the average user. Its README names game engines as a good fit, for their tools. With the hot code reload of modern compilers, a programmer can add a few widgets to change variables while a program runs and remove the code a minute later, and the library can also be used for loggers, inspection tools, profilers and debuggers. Adding it to an engine mainly means passing it mouse, keyboard and gamepad input, uploading a texture to the graphics processor and drawing textured triangles.[10]

## See also

- [[Automated testing of 3D games|Background/Automated testing of 3D games]]
- [[Profiling Godot on a laptop GPU|Background/Profiling Godot on a laptop GPU]]
- [[Active ragdolls|Background/Active ragdolls]]
- [[Deterministic replays|Background/Deterministic replays]]
- [[Playtesting|Background/Playtesting]]
- [[Tuning games from feedback|Background/Tuning games from feedback]]

## References

1. Yoder, Andrew (April 4, 2019). ["Playgrounds & Level Design"](https://gamedeveloper.com/design/playgrounds-level-design). *Game Developer*. Retrieved December 18, 2026.
2. ["Character Controller component reference"](https://docs.unity.com/en-us/engine/6000.7/manual/physics-section/physics-overview/character-control-section/class-character-controller). *Unity Manual* (6000.7). Unity Technologies. Retrieved December 19, 2026.
3. ["CharacterMovementComponent"](https://dev.epicgames.com/documentation/en-us/unreal-engine/python-api/class/CharacterMovementComponent). *Unreal Engine Python API documentation*. Epic Games. Retrieved December 19, 2026.
4. ["Walkable Slope in Unreal Engine"](https://dev.epicgames.com/documentation/en-us/unreal-engine/walkable-slope-in-unreal-engine). *Unreal Engine documentation*. Epic Games. Retrieved December 19, 2026.
5. ["CharacterBody3D"](https://docs.godotengine.org/en/stable/classes/class_characterbody3d.html). *Godot Engine documentation*. Read from its source in the godot repository. Retrieved December 19, 2026.
6. Wilde, Tyler (September 23, 2016). ["How level designers make us feel smart"](https://www.pcgamer.com/how-level-designers-make-us-feel-smart). *PC Gamer*. Retrieved December 19, 2026.
7. ["Overview of debugging tools"](https://docs.godotengine.org/en/4.4/tutorials/scripting/debug/overview_of_debugging_tools.html). *Godot Engine documentation* (4.4). Retrieved December 18, 2026.
8. ["Debug.DrawRay"](https://docs.unity3d.com/kr/6000.0/ScriptReference/Debug.DrawRay.html). *Unity Scripting API* (6000.0). Retrieved December 18, 2026.
9. ["Game embedding"](https://docs.godotengine.org/en/stable/tutorials/editor/game_embedding.html). *Godot Engine documentation* (stable). Retrieved December 18, 2026.
10. ["Dear ImGui README"](https://github.com/ocornut/imgui/blob/master/docs/README.md). *Dear ImGui*. GitHub. Retrieved December 18, 2026.
