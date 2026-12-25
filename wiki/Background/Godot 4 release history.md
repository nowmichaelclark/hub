# Godot 4 release history

---

Godot 4.0 came out in March 2023, and Godot has released a new minor version about twice a year since then, up to Godot 4.8 in December 2026. Godot 4.0 renamed many nodes from Godot 3 and dropped the old GLES2 renderer, and the Compatibility renderer took its place for devices without Vulkan. Later releases brought back single-threaded web export, added the TileMapLayer node, physics interpolation, typed dictionaries, Jolt Physics and HDR output, and made Android a place to build and export games as well as run them. Each release also renamed or removed some APIs, and Godot's upgrade guides list these changes.

Use of Godot grew after Unity announced a runtime fee in 2023. The studio behind Terraria gave money to the project, and in 2026 Game Developer reported a rising share of Godot users in surveys and game jams. In December 2026 the Godot Foundation said that it would offer console porting tools free to authorized developers from 2027.

**Contents**

- 1 Release dates
- 2 Godot 4.0
- 3 Godot 4.1 and 4.2
- 4 Godot 4.3
- 5 Godot 4.4
- 6 Godot 4.5
- 7 Godot 4.6
- 8 Godot 4.7
- 9 Godot 4.8
- 10 Reception and adoption
- 11 See also
- 12 References

## Release dates

Godot's release policy gives these release months:[1]

| Version | Released | Support in December 2026 |
|---|---|---|
| 4.0 | March 2023 | Ended (last update 4.0.4) |
| 4.1 | July 2023 | Ended (last update 4.1.4) |
| 4.2 | November 2023 | Ended (last update 4.2.2) |
| 4.3 | August 2024 | Ended (last update 4.3) |
| 4.4 | March 2025 | Ended (last update 4.4.1) |
| 4.5 | September 2025 | Ended (last update 4.5.2) |
| 4.6 | January 2026 | Security and platform fixes only |
| 4.7 | June 2026 | Bug, security and platform fixes |
| 4.8 | December 2026 | Bug, security and platform fixes |

The policy gives Godot 4.9 an estimated release in the second or third quarter of 2027.[1] Godot loosely follows semantic versioning: it assumes compatibility between minor and patch releases, while a major release can break it.[2]

## Godot 4.0

CG Channel called Godot 4.0 the largest update to the engine since 2018, and noted that its release date had moved several times. The release added Vulkan renderers for desktop and mobile and replaced the Bullet physics engine with a reworked Godot Physics. Because it broke compatibility with Godot 3, Godot 3.6 was to continue as a long-term support release.[3]

Godot 4 has no GLES2 renderer and will not get one. It renders with GLES3 in the new Compatibility renderer, so devices without Vulkan can still run Godot 4.[4] An exported Godot 4 project is larger than a Godot 3 project with the same modules, and on the web this slows the engine's start, whatever the download speed.[4] Godot 4.0 replaced Mono with .NET 6, so C# projects could not be exported to Android, iOS or the web. Godot 4.2 added experimental C# export to mobile platforms.[4]

The project upgrade tool renames many nodes automatically. For example, `KinematicBody2D` became `CharacterBody2D`, `Position2D` became `Marker2D` and `Spatial` became `Node3D`.[4] Some changes need work by hand. `_ready()` and `_process()` no longer call the parent class's function of the same name, so a child class must call `super()`. The GDScript syntax for setters and getters changed, and the tool converts it only in part. The tool keeps the string-based syntax for connecting signals, but Godot recommends the new `Signal`-based syntax. The Tween node was removed in favor of Tweeners, and the `extents` of `RectangleShape2D` became `size`.[4]

## Godot 4.1 and 4.2

Godot 4.1 removed the `lookahead` property of `PathFollow2D`, and changed the `priority` of `Area2D` and `Area3D` from a float to an integer.[5] Godot 4.2 moved most of `AnimationPlayer`'s members to a new base class, `AnimationMixer`, and renamed some of them, such as `playback_active` to `active`. It also renamed the `TileMap` property `cell_quadrant_size` to `rendering_quadrant_size`.[5]

## Godot 4.3

Godot 4.3 was released on August 15, 2024.[6] Game World Observer reported that it had more than 3,500 commits from 521 contributors, against 1,876 commits for Godot 4.2, and that it added a Direct3D 12 rendering driver, which had before needed a custom build of Godot, and that it brought back the option to export single-threaded web games.[7] Godot says that this improves browser support and removes the need for complicated server setup. To fix audio in single-threaded web builds, Godot 4.3 plays audio samples on the web.[6] Game World Observer and 80 Level reported three new audio stream types for interactive music.[7][8] Godot names them `AudioStreamInteractive`, `AudioStreamPlaylist` and `AudioStreamSynchronized`, and says that they make layered music and transitions.[6]

For 2D, a new `TileMapLayer` node replaced the layers of the old `TileMap` node,[8] which is deprecated but still works.[6] 2D physics interpolation separates the physics tick from the display frame rate,[8] which Godot says reduces jitter.[6] Godot called the Compatibility renderer "feature complete", with MSAA, resolution scaling, glow, reflection probes and LightmapGI.[6] GDScript gained the `is not` operator and binary tokenization of scripts on export.[6]

Android permissions are no longer requested automatically. A game must request them with `OS.request_permission`.[5]

## Godot 4.4

Godot 4.4 came out in March 2025.[1] It added Jolt Physics as an experimental alternative to Godot Physics for 3D, which a project must turn on in its settings, and 3D physics interpolation.[9] 2D batching, which only the Compatibility renderer had before, now works in all renderers. If a device cannot run the Forward+ or Mobile renderer, the engine now falls back to the Compatibility renderer.[10] Games can load WAV files at runtime.[10] GDScript has typed dictionaries.[10][11] CG Channel described the built-in Jolt module as experimental and not yet as complete as Godot Physics. It also reported that the editor now embeds the running game window, so objects can be selected in the game.[11] UIDs, stored in `.uid` files beside scripts, keep references working when files move.[10]

On Android, export templates can be downloaded to the device to finish projects there.[10] CG Channel reported that the Android editor could now build and export games directly.[11] Sensor events are no longer on by default, and a project must turn them on in its settings.[5]

## Godot 4.5

Godot 4.5 came out in September 2025.[1][12] `TileMapLayer` now combines neighboring cells into larger collision shapes where it can, in place of one body for each tile.[13] It's FOSS reported that this cuts the physics work on large maps.[12] So `TileMapLayer.get_coords_for_body_rid()` returns different values than in 4.4, unless the physics quadrant size is set to 1.[5]

Godot 4.5 supports Android's 16 KB memory pages and edge-to-edge display.[12][13] Google Play requires the 16 KB pages for new apps that target Android 15 from November 1, 2025, and the new edge-to-edge export option draws the game under the system bars.[13] Web exports use WebAssembly SIMD automatically,[13] which CG Channel and Phoronix say improves the performance of browser games.[14][15] GDScript gained abstract classes, functions with a variable number of arguments, and script backtraces in release builds.[13] The Shader Baker compiles shaders during export to reduce stutter.[12] Phoronix reported that it shortens long start-up times.[15] CG Channel reported that it made load times 20 times shorter in Godot's third-person shooter demo, and that a new stencil buffer allows effects such as cutaways and X-ray shading.[14] It's FOSS reported partial screen reader support, through the AccessKit library, for the editor and for standard interface nodes.[12]

## Godot 4.6

Godot 4.6 was released in January 2026.[16] Jolt Physics is now the default 3D physics engine[16][17] for new 3D projects,[30] and existing projects keep their settings.[18] Direct3D 12 is the new default rendering driver on Windows,[16][17] also for new projects only.[5]

On Android, an exported game can run through scrcpy, which shows the device on a computer.[18] The Android editor can build projects with Gradle, so it can now export apps that use Android plugins.[17] It runs these builds through a companion app, and games can load and save files through the system file picker without broad storage permissions.[18] Godot 4.6 also fixed crashes of the Mobile renderer on Mali and Adreno GPUs.[18] The Android export template's folders now follow the default Android Studio layout.[5] In 2D, scene tiles in a TileMap can turn in steps of 90 degrees.[18]

## Godot 4.7

Godot 4.7 was released in June 2026.[19] It added HDR output, which on Linux works only under Wayland.[19][20] For 2D platformers, a `CollisionShape2D` can now have a one-way collision in any direction.[21][22] A new `VirtualJoystick` node gives on-screen joysticks.[19][21] On Android, the Godot Android Build Environment companion app lets developers export and publish games from the Android editor,[19][21] and GDScript can implement Java interfaces.[22] Godot says that the Mobile renderer now matches or beats the Compatibility renderer in a number of benchmarks.[22]

Some changes need work in existing projects. `CanvasItem` no longer adds an antialiasing feather to lines, so lines that relied on it look thinner. The default `area_mask` of `AudioStreamPlayer` changed from 1 to 0, so a game that uses an `Area2D` or `Area3D` bus override must set the mask again. In GDScript, a method that overrides a method with a typed return value now needs an explicit `return`. The device IDs of the mouse and keyboard changed from 0 to `InputEvent.DEVICE_ID_MOUSE` and `InputEvent.DEVICE_ID_KEYBOARD`. In new projects, the default stretch mode is now `canvas_items`, and the default aspect is `expand`.[5]

## Godot 4.8

Godot 4.8 was released on December 10, 2026, with improvements to the editor, 3D rendering, Android and scripting, and a new `Trail3D` class for effects.[23] On Android, the folders of `res://android/build` moved again, and `GodotApp.java` is now under `dataLib/src/main/java`. A GDScript script can no longer inherit from its own inner class. A built-in shortcut, Alt+Enter, now toggles fullscreen, and the minimum .NET version for C# is now 10.0.[5]

## Reception and adoption

Use of Godot grew after Unity announced a runtime fee in 2023, which it later canceled.[24] Re-Logic, the studio behind Terraria, answered Unity's proposed fee for each install with a gift of $100,000 to Godot and the same to the FNA framework, with $1,000 a month to each after that.[25] Adam Scott, a programmer at the Godot Foundation, told the newsletter Game File that Godot's user base doubled in a month after the controversy, growth that had taken about a year before. Game World Observer, which reported his words, noted that the Foundation started the Godot Development Fund shortly after.[26] In an interview with Game Developer in 2024, the project leaders Rémi Verschelde and Juan Linietsky said that they had hoped Unity would not fail. They saw Godot 4.0 as the first version that was ready for a sudden rush of new users, and Verschelde said that the developers who left Unity were patient with Godot's gaps.[27]

In August 2026 Game Developer reported that 12 percent of the people in its Game Developer Collective survey, run with Omdia, used Godot as their main engine, 8 percent more than a year before. It also cited Game Maker's Toolkit, which found Godot to be the engine of 47 percent of its game jam entrants, ahead of Unity after nine years in the lead.[24] Developers at GodotCon 2026 told the outlet that they liked the engine's light weight and fast iteration, and one asked for 2D shaders with more than one pass.[24]

In December 2026 W4 Games, a company that Verschelde and Linietsky co-founded,[27] gave its console porting technology to the Godot Foundation.[28] The Foundation said that it would offer console porting tools free to authorized developers, with PlayStation 5 and Xbox Series X and S planned first and Nintendo Switch support in the works, and with a transition in 2027.[28] Windows Central noted that native ports to these consoles had carried licensing costs before.[29]

## See also

- [[Godot audio|Background/Godot audio]]
- [[Godot's Mobile renderer and draw calls|Background/Godot's Mobile renderer and draw calls]]
- [[Android changes for game developers|Background/Android changes for game developers]]
- [[Rust changes for games and WebAssembly|Background/Rust changes for games and WebAssembly]]

## References

1. ["Godot release policy"](https://docs.godotengine.org/en/latest/about/release_policy.html). *Godot Engine documentation*. Read from its source in the godot-docs repository. Retrieved December 18, 2026.
2. ["Migrating to a new version"](https://docs.godotengine.org/en/latest/tutorials/migrating/index.html). *Godot Engine documentation*. Read from its source in the godot-docs repository. Retrieved December 18, 2026.
3. Thacker, Jim (March 2, 2023). ["Godot 4.0 ships"](https://www.cgchannel.com/2023/03/godot-4-0-ships). *CG Channel*. Retrieved December 19, 2026.
4. ["Upgrading from Godot 3 to Godot 4"](https://docs.godotengine.org/en/latest/tutorials/migrating/upgrading_to_godot_4.html). *Godot Engine documentation*. Read from its source in the godot-docs repository. Retrieved December 18, 2026.
5. ["Upgrading from Godot 4.0 to Godot 4.1"](https://docs.godotengine.org/en/latest/tutorials/migrating/upgrading_to_godot_4.1.html) and the later guides up to "Upgrading from Godot 4.7 to Godot 4.8". *Godot Engine documentation*. Read from their sources in the godot-docs repository. Retrieved December 18, 2026.
6. ["Godot 4.3"](https://godotengine.org/releases/4.3/). *Godot Engine*. Retrieved December 18, 2026.
7. Obedkov, Evgeny (August 19, 2024). ["Godot 4.3 released with over 3,500 commits, including 2D physics interpolation, Direct3D 12 support, and revamped shader editor"](https://gameworldobserver.com/2024/08/19/godot-4-3-release-2d-physics-interpolation-direct3d-12). *Game World Observer*. Retrieved December 19, 2026.
8. Rutherford, Amber (August 16, 2024). ["Godot 4.3 Has Been Released"](https://80.lv/articles/godot-4-3-has-been-released/). *80 Level*. Retrieved December 20, 2026.
9. Rutherford, Amber (March 4, 2025). ["Godot Engine 4.4 Is Here"](https://80.lv/articles/godot-engine-4-4-is-here). *80 Level*. Retrieved December 20, 2026.
10. ["Godot 4.4"](https://godotengine.org/releases/4.4/). *Godot Engine*. Retrieved December 18, 2026.
11. ["5 key features for CG artists in Godot 4.4"](https://www.cgchannel.com/2025/03/5-key-features-for-cg-artists-in-godot-4-4). *CG Channel*. Retrieved December 19, 2026.
12. Rudra, Sourav (September 17, 2025). ["Godot 4.5 Release Brings Accessibility Features, Shader Baker, and Stencil Buffer Support"](https://itsfoss.com/news/godot-4-5-release/). *It's FOSS*. Retrieved December 19, 2026.
13. ["Godot 4.5"](https://godotengine.org/releases/4.5/). *Godot Engine*. Retrieved December 18, 2026.
14. Thacker, Jim (September 16, 2025). ["Discover 5 key features for CG artists in Godot 4.5"](https://www.cgchannel.com/2025/09/discover-5-key-features-for-cg-artists-in-godot-4-5/). *CG Channel*. Retrieved December 19, 2026.
15. Larabel, Michael (September 15, 2025). ["Godot 4.5 Open-Source Game Engine Released With A Multitude Of Improvements"](https://www.phoronix.com/news/Godot-4.5-Released). *Phoronix*. Retrieved December 20, 2026.
16. Larabel, Michael (January 26, 2026). ["Godot 4.6 Ships Many Improvements For This Leading Open-Source Game Engine"](https://www.phoronix.com/news/godot-4.6-released). *Phoronix*. Retrieved December 19, 2026.
17. Thacker, Jim (January 27, 2026). ["Discover 5 key features for CG artists in Godot 4.6"](https://www.cgchannel.com/2026/01/discover-5-key-features-for-cg-artists-in-godot-4-6/). *CG Channel*. Retrieved December 19, 2026.
18. ["Godot 4.6"](https://godotengine.org/releases/4.6/). *Godot Engine*. Retrieved December 18, 2026.
19. Larabel, Michael (June 18, 2026). ["Godot 4.7 Released With HDR Output Support"](https://www.phoronix.com/news/godot-4.7-released). *Phoronix*. Retrieved December 19, 2026.
20. Thacker, Jim (June 23, 2026). ["Discover 5 key features for CG artists in Godot 4.7"](https://www.cgchannel.com/2026/06/discover-5-key-features-for-cg-artists-in-godot-4-7/). *CG Channel*. Retrieved December 20, 2026.
21. Beier, Bela (June 23, 2026). ["Godot 4.7 turns up HDR"](https://digitalproduction.com/2026/06/23/godot-4-7-turns-up-hdr/). *Digital Production*. Retrieved December 20, 2026.
22. ["Godot 4.7"](https://godotengine.org/releases/4.7/). *Godot Engine*. Retrieved December 18, 2026.
23. Larabel, Michael (December 10, 2026). ["Godot 4.8 Continues Advancing This Leading Open-Source Game Engine"](https://www.phoronix.com/news/Godot-4.8-Released). *Phoronix*. Retrieved December 19, 2026.
24. Francis, Bryant (August 18, 2026). ["Godot adoption is rising: what are devs getting out of the engine?"](https://www.gamedeveloper.com/programming/godot-adoption-is-rising-what-are-devs-enjoying-about-the-engine-). *Game Developer*. Retrieved December 19, 2026.
25. Wilde, Tyler (September 20, 2023). ["Terraria developer sticks it to Unity with $200K donation to open-source competitors, doesn't even use Unity itself"](https://www.pcgamer.com/terraria-developer-sticks-it-to-unity-with-dollar200k-donation-to-open-source-competitors-doesnt-even-use-unity-itself). *PC Gamer*. Retrieved December 19, 2026.
26. Obedkov, Evgeny (March 27, 2024). ["Godot doubled its user base in month after Unity rolled out its controversial pricing update"](https://gameworldobserver.com/2024/03/27/godot-doubled-user-base-after-unity-controversy). *Game World Observer*. Retrieved December 19, 2026.
27. Francis, Bryant (September 5, 2024). ["Godot founders had desperately hoped Unity wouldn't 'blow up'"](https://www.gamedeveloper.com/programming/godot-founders-had-desperately-hoped-unity-wouldn-t-blow-up-). *Game Developer*. Retrieved December 19, 2026.
28. Khan, Imran (December 4, 2026). ["Developers using Godot Engine can now port to console without going through W4 Games"](https://www.gamedeveloper.com/programming/godot-foundation-can-now-do-console-porting-without-going-through-w4). *Game Developer*. Retrieved December 19, 2026.
29. Hales, Adam (December 7, 2026). ["Godot removes a barrier to publishing games on Xbox with free console porting tools for 2027 — a huge boost for indie devs"](https://www.windowscentral.com/gaming/xbox/godot-xbox-free-console-porting-tools-for-2027). *Windows Central*. Retrieved December 19, 2026.
30. Muhammad, Isa (January 28, 2026). ["Godot 4.6 launches with focus on performance and workflow polish"](https://www.pocketgamer.biz/godot-46-launches-with-focus-on-performance-and-workflow-polish). *PocketGamer.biz*. Retrieved December 25, 2026.
