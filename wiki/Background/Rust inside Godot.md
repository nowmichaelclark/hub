# Rust inside Godot

---

**Rust inside Godot** covers how code written in the Rust language runs as part of a game made with the Godot 4 engine. Godot loads native code from shared libraries through a mechanism called GDExtension, and the community project godot-rust, also called gdext, provides the Rust bindings for it. A Rust crate built as a dynamic library, together with a small `.gdextension` file that tells Godot where to find it, becomes a set of new classes that scenes and GDScript can use like built-in ones.

The same library must be built separately for every platform that the game exports to. Android needs the Android toolchain and a build for each processor type, and the web needs a nightly Rust compiler, Emscripten and matching thread settings. Threading support in godot-rust is still experimental, and an extension compiled against one Godot version runs only in that version or a newer one.

**Contents**

- 1 GDExtension
- 2 How a Rust library plugs in
- 3 Versions
- 4 Threads
- 5 Building for Android
- 6 Building for the web
- 7 See also
- 8 References

## GDExtension

Godot's documentation describes GDExtension as a technology that lets the engine load and run native code from shared libraries at run time. Unlike a C++ module, which is compiled into the engine itself, an extension does not need the engine to be rebuilt, and the same compiled library works both in the editor and in an exported game. Extensions reach most of the interface that GDScript and C# can use and are easier to share as add-ons, but their access to the engine is less deep than a module's. The documentation still calls GDExtension experimental, so compatibility may break. Only the C++ binding, godot-cpp, is official, and bindings for Rust, D, Go, Nim, Swift and Odin come from the community, not all of them ready for production use.[1]

## How a Rust library plugs in

The godot-rust book describes the project as community-developed and maintained independently of Godot, though in close contact with the engine's developers.[2] A Rust crate for Godot is built with the `cdylib` crate type, a dynamic library with an interface in the C language, rather than an ordinary Rust library or a program. Godot loads it at run time through the GDExtension interface.[3]

A `.gdextension` file in the Godot project names the library and the function that starts it. Its `entry_symbol` key gives that function, which godot-rust calls `gdext_rust_init` by default, and its `compatibility_minimum` key gives the oldest Godot version that may load the extension. A `reloadable` key asks the editor to reload the library when its window regains focus, and the book suggests turning it off if Godot crashes. A `[libraries]` section maps each build target, such as a debug build for one operating system, to the path of the matching compiled library.[3]

## Versions

The book separates two versions: the API version, the version of GDExtension that the extension was compiled against, and the runtime version, the Godot version that runs it. The latest godot-rust needs at least Godot 4.2, and from that release on, an extension runs in any Godot version at least as new as its API version. A 4.2 extension therefore runs in Godot 4.3, but a 4.3 extension does not run in Godot 4.2.1. Older godot-rust releases support Godot 4.1 and 4.0 but receive no more updates.[4] Godot's own documentation gives the same rule for extensions in general and adds that an extension must match the engine's floating-point precision.[1]

## Threads

Godot-rust's crate documentation, for version 0.5.6, lists an `experimental-threads` feature that adds synchronization to access through its `Gd<T>` smart pointer and turns off several checks that assume a single thread. It warns that this carries a high risk of unsoundness for now and that the interface will probably become stricter. A separate feature that loads the engine's function pointers lazily, on first use, saves start-up time and memory but is not yet thread-safe and cannot be combined with threads. The crate's safety checks also have levels: in a release build by default, a conflicting borrow of a Rust object through `Gd<T>` causes a panic rather than undefined behavior.[5]

## Building for Android

The book says that exporting a godot-rust game to Android needs some of the same pieces as building Godot itself for Android, namely the Android SDK command-line tools and the Java Development Kit, at the versions that the Godot release in use expects. The `CLANG_PATH` variable must point to Android's build of the Clang compiler, and a linker variable must name the Android linker for each target. The library is compiled once for each Android target, and the book lists four tested ones: 64-bit ARM, 32-bit ARM, and 64-bit and 32-bit x86. It calls 64-bit ARM probably the most common.[6]

## Building for the web

The book calls web builds a fair bit more difficult than native ones. They need a nightly Rust compiler, because the standard library must be rebuilt with an unstable flag, the `wasm32-unknown-emscripten` target and the Emscripten tools, and the book recommends Emscripten 3.1.74 for Godot 4.3 or later. The compiled WebAssembly file is a side module that Godot's main module loads at run time, much like a dynamic library. A flag that keeps each side module's symbols private is essential when a game loads more than one Rust extension, since without it their global variables can be merged.[7]

Since Godot 4.3, the web export can turn off thread support, so that a game runs in more browsers and on servers without cross-origin isolation. An extension built with threads then breaks. The book recommends two builds, one with threads and one without, listed side by side in the `.gdextension` file, so that Godot picks the right one at export.[7] The crate's documentation adds that its web support is still a work in progress and not well tested, and that its thread setting must match Godot's web export setting.[5]

## See also

- [[Building a Rust GDExtension in CI|Background/Building a Rust GDExtension in CI]]
- [[Rust changes for games and WebAssembly|Background/Rust changes for games and WebAssembly]]
- [[Threads on phones|Background/Threads on phones]]
- [[Android audio|Background/Android audio]]
- [[Unloading native libraries|Background/Unloading native libraries]]
- [[Native crashes|Background/Native crashes]]

## References

1. ["What is GDExtension?"](https://docs.godotengine.org/en/4.4/tutorials/scripting/gdextension/what_is_gdextension.html). *Godot Engine documentation* (4.4). Retrieved December 15, 2026.
2. ["Introduction"](https://godot-rust.github.io/book/). *The godot-rust book*. Retrieved December 15, 2026.
3. ["Hello World"](https://godot-rust.github.io/book/intro/hello-world.html). *The godot-rust book*. Retrieved December 15, 2026.
4. ["Compatibility and stability"](https://godot-rust.github.io/book/toolchain/compatibility.html). *The godot-rust book*. Retrieved December 15, 2026.
5. ["Crate godot"](https://docs.rs/godot/latest/godot/). *godot* (0.5.6). Docs.rs. Retrieved December 15, 2026.
6. ["Export to Android"](https://godot-rust.github.io/book/toolchain/export-android.html). *The godot-rust book*. Retrieved December 15, 2026.
7. ["Export to Web"](https://godot-rust.github.io/book/toolchain/export-web.html). *The godot-rust book*. Retrieved December 15, 2026.
