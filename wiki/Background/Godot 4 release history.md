# Godot 4 release history

Godot 4.0 came out in March 2023, and Godot has released a new minor version about twice a year since then, up to Godot 4.8 in December 2026. Godot 4.0 renamed many nodes from Godot 3 and dropped the old GLES2 renderer, and the Compatibility renderer took its place for devices without Vulkan. Later releases brought back single-threaded web export, added the TileMapLayer node, physics interpolation, typed dictionaries and Jolt Physics, and made Android a place to build and export games as well as run them. Each release also renamed or removed some APIs, and Godot's upgrade guides list these changes.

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
- 10 See also
- 11 References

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

Godot 4 has no GLES2 renderer and will not get one. It renders with GLES3 in the new Compatibility renderer, so devices without Vulkan can still run Godot 4.[3] An exported Godot 4 project is larger than a Godot 3 project with the same modules, and on the web this slows the engine's start, whatever the download speed.[3] Godot 4.0 replaced Mono with .NET 6, so C# projects could not be exported to Android, iOS or the web. Godot 4.2 added experimental C# export to mobile platforms.[3]

The project upgrade tool renames many nodes automatically. For example, `KinematicBody2D` became `CharacterBody2D`, `Position2D` became `Marker2D` and `Spatial` became `Node3D`.[3] Some changes need work by hand:[3]
- **Lifecycle functions:** `_ready()` and `_process()` no longer call the parent class's function of the same name. A child class must call `super()`.
- **Setters and getters:** the GDScript syntax changed, and the tool converts it only in part.
- **Signals:** the tool keeps the string-based connection syntax, but Godot recommends the new `Signal`-based syntax.
- **Tween:** the Tween node was removed in favor of Tweeners.
- **Shapes:** `RectangleShape2D`'s `extents` became `size`.

## Godot 4.1 and 4.2

Godot 4.1 removed the `lookahead` property of `PathFollow2D`, and changed the `priority` of `Area2D` and `Area3D` from a float to an integer.[4] Godot 4.2 moved most of `AnimationPlayer`'s members to a new base class, `AnimationMixer`, and renamed some of them, such as `playback_active` to `active`. It also renamed the `TileMap` property `cell_quadrant_size` to `rendering_quadrant_size`.[4]

## Godot 4.3

Godot 4.3 was released on August 15, 2024.[5] It brought back the option to export single-threaded web games. Godot says that this improves browser support and removes the need for complicated server setup. To fix audio in single-threaded web builds, Godot 4.3 plays audio samples on the web.[5] New resources, `AudioStreamInteractive`, `AudioStreamPlaylist` and `AudioStreamSynchronized`, make layered music and transitions.[5]

For 2D, a new `TileMapLayer` node replaced the layers of the old `TileMap` node, which is deprecated but still works.[5] 2D physics interpolation separates the physics tick from the display frame rate, which reduces jitter.[5] Godot called the Compatibility renderer "feature complete", with MSAA, resolution scaling, glow, reflection probes and LightmapGI.[5] GDScript gained the `is not` operator and binary tokenization of scripts on export.[5]

Android permissions are no longer requested automatically. A game must request them with `OS.request_permission`.[4]

## Godot 4.4

Godot 4.4 came out in March 2025.[1] It added Jolt Physics as an experimental alternative to Godot Physics for 3D, which a project must turn on in its settings, and 3D physics interpolation.[6] 2D batching, which only the Compatibility renderer had before, now works in all renderers. If a device cannot run the Forward+ or Mobile renderer, the engine now falls back to the Compatibility renderer.[6] Games can load WAV files at runtime, and GDScript has typed dictionaries.[6] UIDs, stored in `.uid` files beside scripts, keep references working when files move.[6]

On Android, export templates can be downloaded to the device to finish projects there.[6] Sensor events are no longer on by default, and a project must turn them on in its settings.[4]

## Godot 4.5

Godot 4.5 came out in September 2025.[1][7] `TileMapLayer` now combines neighboring cells into larger collision shapes where it can, in place of one body for each tile.[8] So `TileMapLayer.get_coords_for_body_rid()` returns different values than in 4.4, unless the physics quadrant size is set to 1.[4]

Godot 4.5 supports Android's 16 KB memory pages, which Google Play requires for new apps that target Android 15 from November 1, 2025. A new export option draws the game edge to edge, under the system bars.[8] Web exports use WebAssembly SIMD automatically.[8] GDScript gained abstract classes, functions with a variable number of arguments, and script backtraces in release builds.[8] The Shader Baker compiles shaders during export to reduce stutter.[7]

## Godot 4.6

Godot 4.6 was released in January 2026.[9] Jolt Physics is now the default 3D physics engine for new projects, and existing projects keep their settings.[10] Direct3D 12 is the new default rendering driver on Windows, also for new projects only.[4]

On Android, an exported game can run through scrcpy, which shows the device on a computer. The Android editor can build projects with Gradle through a companion app, so it can now export apps that use Android plugins. Games can load and save files through the system file picker without broad storage permissions.[10] Godot 4.6 also fixed crashes of the Mobile renderer on Mali and Adreno GPUs.[10] The Android export template's folders now follow the default Android Studio layout.[4] In 2D, scene tiles in a TileMap can turn in steps of 90 degrees.[10]

## Godot 4.7

Godot 4.7 was released in June 2026.[11] For 2D platformers, a `CollisionShape2D` can now have a one-way collision in any direction.[12] A new `VirtualJoystick` node gives on-screen joysticks.[12] On Android, the Godot Android Build Environment companion app lets developers export and publish games from the Android editor, and GDScript can implement Java interfaces.[12] Godot says that the Mobile renderer now matches or beats the Compatibility renderer in a number of benchmarks.[12]

Some changes need work in existing projects:[4]
- **Lines:** `CanvasItem` no longer adds an antialiasing feather to lines, so lines that relied on it look thinner.
- **Audio areas:** the default `area_mask` of `AudioStreamPlayer` changed from 1 to 0, so a game that uses an `Area2D` or `Area3D` bus override must set the mask again.
- **GDScript:** a method that overrides a method with a typed return value now needs an explicit `return`.
- **Input:** the device IDs of the mouse and keyboard changed from 0 to `InputEvent.DEVICE_ID_MOUSE` and `InputEvent.DEVICE_ID_KEYBOARD`.
- **New projects:** the default stretch mode is now `canvas_items`, and the default aspect is `expand`.

## Godot 4.8

Godot 4.8 was released on December 10, 2026, with improvements to the editor, 3D rendering, Android and scripting, and a new `Trail3D` class for effects.[13] It changed these things:[4]
- **Android:** the folders of `res://android/build` moved again, and `GodotApp.java` is now under `dataLib/src/main/java`.
- **GDScript:** a script can no longer inherit from its own inner class.
- **Fullscreen:** a built-in shortcut, Alt+Enter, now toggles fullscreen.
- **C#:** the minimum .NET version is now 10.0.

## See also

- [[Godot audio|Background/Godot audio]]
- [[Godot's Mobile renderer and draw calls|Background/Godot's Mobile renderer and draw calls]]
- [[Android changes for game developers|Background/Android changes for game developers]]
- [[Rust changes for games and WebAssembly|Background/Rust changes for games and WebAssembly]]

## References

1. ["Godot release policy"](https://docs.godotengine.org/en/latest/about/release_policy.html). *Godot Engine documentation*. Read from its source in the godot-docs repository. Retrieved December 18, 2026.
2. ["Migrating to a new version"](https://docs.godotengine.org/en/latest/tutorials/migrating/index.html). *Godot Engine documentation*. Read from its source in the godot-docs repository. Retrieved December 18, 2026.
3. ["Upgrading from Godot 3 to Godot 4"](https://docs.godotengine.org/en/latest/tutorials/migrating/upgrading_to_godot_4.html). *Godot Engine documentation*. Read from its source in the godot-docs repository. Retrieved December 18, 2026.
4. ["Upgrading from Godot 4.0 to Godot 4.1"](https://docs.godotengine.org/en/latest/tutorials/migrating/upgrading_to_godot_4.1.html) and the later guides up to "Upgrading from Godot 4.7 to Godot 4.8". *Godot Engine documentation*. Read from their sources in the godot-docs repository. Retrieved December 18, 2026.
5. ["Godot 4.3"](https://godotengine.org/releases/4.3/). *Godot Engine*. Retrieved December 18, 2026.
6. ["Godot 4.4"](https://godotengine.org/releases/4.4/). *Godot Engine*. Retrieved December 18, 2026.
7. Rudra, Sourav. ["Godot 4.5 Release Brings Accessibility Features, Shader Baker, and Stencil Buffer Support"](https://itsfoss.com/news/godot-4-5-release/). *It's FOSS*. September 17, 2025. Retrieved December 18, 2026.
8. ["Godot 4.5"](https://godotengine.org/releases/4.5/). *Godot Engine*. Retrieved December 18, 2026.
9. Larabel, Michael. ["Godot 4.6 Ships Many Improvements For This Leading Open-Source Game Engine"](https://phoronix.com/news/godot-4.6-released). *Phoronix*. January 26, 2026. Retrieved December 18, 2026.
10. ["Godot 4.6"](https://godotengine.org/releases/4.6/). *Godot Engine*. Retrieved December 18, 2026.
11. ["Godot 4.7 Released With HDR Output Support"](https://phoronix.com/news/godot-4.7-released). *Phoronix*. June 18, 2026. Retrieved December 18, 2026.
12. ["Godot 4.7"](https://godotengine.org/releases/4.7/). *Godot Engine*. Retrieved December 18, 2026.
13. ["Godot 4.8 Continues Advancing This Leading Open-Source Game Engine"](https://phoronix.com/news/Godot-4.8-Released). *Phoronix*. December 10, 2026. Retrieved December 18, 2026.
