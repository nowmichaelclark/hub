# Engines, frameworks and libraries

A library, a framework and a game engine differ in who is in control and in how much they include. A program calls a library, which does some work and gives control back. A framework calls the program's code at the points where the program plugs into it. Game engines differ in how much they include: Godot aims to be a full package with its own editor and scripting language, while Bevy describes itself as modular. A small library such as raylib leaves the structure of the game to the programmer. An audio library such as miniaudio offers both a high-level interface for common tasks and a low-level one for direct access to raw audio.

**Contents**
- 1 Libraries and frameworks
- 2 Game engines
- 3 Why developers choose one
- 4 A shared audio engine
- 5 See also
- 6 References

## Libraries and frameworks

Martin Fowler writes that the difference between a library and a framework is inversion of control. With a library, the program makes each call, and each call does some work and returns control to the program. A framework "embodies some abstract design, with more behavior built in", and the program plugs its own code into it, so that the framework calls the program's code rather than the other way round. This is sometimes called the Hollywood Principle: "Don't call us, we'll call you."[1]

## Game engines

Godot tries to give its own tools for most common needs: a scripting workspace, an animation editor, a tilemap editor, a shader editor, a debugger, a profiler and hot reloading on local and remote devices. Its documentation says that the goal is a full package for making games, and that this is part of the reason for its own language, GDScript, which is built into the engine and the editor. Other languages, such as C, C++ and Rust, can be added through GDExtension without recompiling the engine. The Godot editor itself runs on the engine and uses the engine's own interface system, so that the same code and scenes can be used to build plugins and extend the editor.[2]

An engine that includes a lot still has to choose what to leave out. Godot's documentation says that it does not add features that add-ons can provide unless they are used very often, and gives reasons: every new feature has to be maintained and tested, a small code base is faster to compile for new contributors, and a small editor and small export templates download and install quickly in countries with slow or capped Internet access, and load quickly on weak phones and on the web.[3]

Bevy, a game engine written in Rust, lists as its design goals a complete 2D and 3D feature set, an entity component system, and modularity: "Use only what you need. Replace what you don't like".[4]

## Why developers choose one

raylib calls itself "a simple and easy-to-use library to enjoy videogames programming", with "no fancy interface, no visual helpers, no debug button". Its README says it is especially well suited to prototyping, tools, graphical applications, embedded systems and education. It is written in C99 with no external dependencies, and it covers graphics with OpenGL, textures, fonts, 3D models and animation, shaders, a math module and audio.[5]

A young engine can change under a game. Bevy's README warns that it is still in the early stages of development, that important features are missing and its documentation is sparse, and that a new version with breaking changes to its interface comes out about every three months. It provides migration guides but cannot promise that moving to a new version will be easy.[4]

## A shared audio engine

miniaudio is an audio playback and capture library in a single C source file, with no dependencies except the standard library, for all major desktop and mobile platforms. It offers two levels of interface. The high-level interface handles sound management, mixing, effects and optional 3D spatialization, so that a program can start an engine and play a sound file in a few lines. The low-level interface gives direct access to raw audio data. It also has a node graph for mixing and effects, resource management for sound files, and decoders for WAV, FLAC and MP3, with a way to plug in custom decoders.[6]

## See also

- [[Entity component systems|Background/Entity component systems]]
- [[Rust inside Godot|Background/Rust inside Godot]]
- [[Godot audio|Background/Godot audio]]
- [[Embedding a scripting language|Background/Embedding a scripting language]]

## References

1. Fowler, Martin (June 26, 2005). ["InversionOfControl"](https://www.martinfowler.com/bliki/InversionOfControl.html). *martinfowler.com*. Retrieved December 18, 2026.
2. ["Godot's design philosophy"](https://docs.godotengine.org/en/4.4/getting_started/introduction/godot_design_philosophy.html). *Godot Engine documentation* (4.4). Retrieved December 18, 2026.
3. ["Frequently asked questions"](https://docs.godotengine.org/en/4.4/about/faq.html), section "Why does Godot aim to keep its core feature set small?". *Godot Engine documentation* (4.4). Retrieved December 18, 2026.
4. ["README"](https://github.com/bevyengine/bevy/blob/main/README.md). *Bevy*. GitHub. Retrieved December 18, 2026.
5. ["README"](https://github.com/raysan5/raylib/blob/master/README.md). *raylib*. GitHub. Retrieved December 18, 2026.
6. ["README"](https://github.com/mackron/miniaudio/blob/master/README.md). *miniaudio*. GitHub. Retrieved December 18, 2026.
