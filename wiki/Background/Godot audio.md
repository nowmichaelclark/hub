# Godot audio

---

**Godot audio** covers the sound system of the Godot 4 game engine: the buses through which sound flows, the effects applied on them, the player nodes that start sounds, the generator stream for sound made by code, and the settings for mix rate and latency. Sound in Godot leaves a player node, passes through one or more buses that can change it, and reaches the speakers through the master bus. An audio stream generator lets a script or compiled code write raw sample frames for procedural sound.

The web needs special care. Since Godot 4.3, web exports play sounds by default as samples handed to the browser's Web Audio API, which keeps latency low and works without threads but does not support bus effects. Godot's settings also give the web a higher output latency than other platforms.

**Contents**

- 1 Buses and effects
- 2 Players and playback types
- 3 Generated sound
- 4 Mix rate and latency
- 5 The web
- 6 See also
- 7 References

## Buses and effects

Godot's documentation describes audio buses as channels that sound passes through on its way to the speakers. A bus can change the sound and send it on, and each bus has its own level meter. A game may have any number of buses, each with any number of effects, which are applied in order, though the device's hardware limits how many can run before performance suffers. The leftmost bus is the master bus, which outputs the final mix, and its output should stay below 0 dB to avoid clipping. Every other bus sends its output to a bus further to the left, so sound only flows from right to left, which rules out routing loops.[1]

Buses that stay silent for a few seconds are disabled automatically, together with their effects, so a game does not have to switch them off itself. Volumes use the decibel scale, on which each change of 6 dB doubles or halves the amplitude, and the documentation gives about -60 dB to 0 dB as the useful working range. The layout of buses is saved in the project as `default_bus_layout.tres`. Players name their bus by its name, so renaming a bus breaks the link and the player falls back to the master bus.[1]

## Players and playback types

A sound plays when an AudioStreamPlayer node, given an audio stream and a target bus, has its playing property turned on.[1] Godot 4.3 added a playback type setting to the AudioStreamPlayer, AudioStreamPlayer2D and AudioStreamPlayer3D nodes, with the values Stream, Sample and Default, where Default follows a project setting. In Stream mode, Godot mixes the sound itself. In Sample mode, the sound is handed to the platform as a sample, and only static formats, WAV, Ogg Vorbis and MP3, can be used this way. At first, Sample mode was offered only on the web.[2] The project setting's default is Stream on other platforms, because most of them have no trouble mixing streams.[3]

## Generated sound

An AudioStreamGenerator is an audio stream that plays nothing by itself but expects a script to supply its audio data, for example frame by frame for a sine wave. Its class reference notes that, because of performance limits, it is best used from C# or from a compiled language through GDExtension, and that GDScript users should consider a lower mix rate such as 11,025 or 22,050 Hz.[4]

The generator's buffer length, half a second by default, sets how much audio is prepared ahead. A shorter buffer lowers latency but forces the code to produce data faster, which costs more CPU time and risks crackling if the processor cannot keep up. Its mix rate defaults to 44,100 Hz. The reference lists 11,025, 16,000, 22,050, 32,000, 44,100 and 48,000 Hz as rates common in games, and says that lower-pitched sounds such as voices may use 32,000 or 22,050 Hz with no loss of quality. The generator does not resample its input, so the mix rate must match the rate of the data.[4]

Code writes into the generator through its playback object. One method pushes a single frame and another pushes a whole buffer of frames. The reference says that pushing whole buffers is usually more efficient from C# and compiled languages, but may be less efficient from GDScript. Another method reports how many frames can be pushed without overflowing the buffer, and a counter reports how many times playback skipped because the buffer ran empty.[5]

## Mix rate and latency

The project's mix rate defaults to 44,100 Hz, and the setting's description advises leaving it alone and letting the operating system decide. On iOS and macOS, the audio driver chooses the rate and the setting is ignored. The preferred output latency defaults to 15 milliseconds. Lower values cut latency at the cost of more CPU time and can crackle on slower hardware. If the operating system cannot give the requested latency, Godot uses the nearest one it allows, so the description advises always asking the AudioServer for the actual latency.[3]

Godot mixes audio in chunks whose size follows the latency setting, and mixed chunks are not played at once. To time gameplay to music, the documentation suggests adding the time until the next mix to the reported output latency, and warns that the sound hardware's clock drifts away from the system clock over long songs.[6]

## The web

Adam Scott of the Godot team explained in 2024 why web exports needed a new approach. Godot 4 was built around threads, which on the web rely on a browser feature that is available only to sites set up for cross-origin isolation. Godot 4.3 therefore brought back single-threaded web builds, but in those builds audio is mixed on the main thread and tied to the frame rate, so it garbled whenever the frame rate dropped. The fix was Sample playback, in which sounds are played through chains of Web Audio nodes that mirror Godot's buses, so the browser does the mixing. Scott called it experimental and said that it did not yet support effects on buses.[2]

Godot's project settings reflect this. On the web, the default playback type is Sample, which the setting's description says gives lower latency at the cost of flexibility, since audio effects are not supported. It warns that forcing Stream mode on the web may cause high latency and crackling. The web also gets its own output latency of 50 milliseconds, to avoid audio problems, especially on mobile devices, and its mix rate is left to the browser by default, since some browsers do not like a forced rate.[3] The documentation on buses repeats that effects do not work in Sample mode on the web, while Stream mode supports them with higher latency unless threads are enabled.[1]

## See also

- [[Android audio|Background/Android audio]]
- [[Web Audio API|Background/Web Audio API]]
- [[Real-time audio programming|Background/Real-time audio programming]]
- [[Rust inside Godot|Background/Rust inside Godot]]

## References

1. ["Audio buses"](https://docs.godotengine.org/en/4.4/tutorials/audio/audio_buses.html). *Godot Engine documentation* (4.4). Retrieved December 15, 2026.
2. Scott, Adam (May 15, 2024). ["Web Export in 4.3"](https://godotengine.org/article/progress-report-web-export-in-4-3/). *Godot Engine*. Retrieved December 15, 2026.
3. ["ProjectSettings.xml"](https://github.com/godotengine/godot/blob/4.4-stable/doc/classes/ProjectSettings.xml). *Godot* class reference source (4.4-stable). GitHub. Retrieved December 15, 2026.
4. ["AudioStreamGenerator.xml"](https://github.com/godotengine/godot/blob/4.4-stable/doc/classes/AudioStreamGenerator.xml). *Godot* class reference source (4.4-stable). GitHub. Retrieved December 15, 2026.
5. ["AudioStreamGeneratorPlayback.xml"](https://github.com/godotengine/godot/blob/4.4-stable/doc/classes/AudioStreamGeneratorPlayback.xml). *Godot* class reference source (4.4-stable). GitHub. Retrieved December 15, 2026.
6. ["Sync the gameplay with audio and music"](https://docs.godotengine.org/en/4.4/tutorials/audio/sync_with_audio.html). *Godot Engine documentation* (4.4). Retrieved December 15, 2026.
