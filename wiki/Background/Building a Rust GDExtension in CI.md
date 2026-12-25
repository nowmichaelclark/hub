# Building a Rust GDExtension in CI

---

**Building a Rust GDExtension in CI** is the practice of compiling a game library written in Rust for the Godot engine on a continuous integration (CI) service, and exporting the finished game in the same automated run. A GDExtension is a native library that Godot loads at run time, and the godot-rust project lets such a library be written in Rust. A CI service such as GitHub Actions runs these steps automatically.

Such a build has several parts that each have their own rules. The Rust toolchain and the Godot version are pinned, so that each run uses the same compiler and engine. Cargo's build profiles set how much the code is optimized. A matrix of jobs builds the library once for each operating system, and a cache keeps compiled dependencies between runs. Finally, the Godot editor runs without a window to export the game with its export templates. Version rules from godot-rust decide which Godot releases can load the finished library.

**Contents**

- 1 GDExtension and godot-rust
- 2 Pinned versions
- 3 Build profiles
- 4 Builds for each system
- 5 Caching
- 6 Exporting the game
- 7 See also
- 8 References

## GDExtension and godot-rust

In godot-rust, the Rust crate is compiled as a dynamic C library by setting its crate type to `cdylib` in `Cargo.toml`. Godot finds the library through a small text file with the `.gdextension` extension. Its configuration section names the entry symbol that Godot calls, the oldest Godot version that the library needs, and whether the editor may reload the library when its window gets focus again. Its libraries section maps each platform and build kind, such as `linux.release.x86_64` or `windows.debug.x86_64`, to the path of the built file. Cargo writes debug builds to `target/debug/` and release builds to `target/release/`, and the file name depends on the system: a `.so` file on Linux, a `.dll` on Windows and a `.dylib` on macOS.[1]

A godot-rust library is compiled against one version of Godot's API, chosen with a Cargo feature such as `api-4-7`. The library loads in that Godot version or any newer one, but not in an older one. Libraries built for Godot 4.0 were the exception and had to match the exact version. As of December 2026, godot-rust 0.4 and later need at least Godot 4.2, and the project says that support for each Godot version usually lasts one to two years after its release.[2]

## Pinned versions

The Rust toolchain for a project can be fixed in a `rust-toolchain.toml` file in the project folder. Its `[toolchain]` section must set at least one field. The `channel` field names the toolchain, which can be `stable`, `beta`, `nightly` or an exact version, while `components` adds tools and `targets` adds platforms for cross-compiling. The `profile` field picks a set of components: minimal, default or complete. A toolchain named on the command line, the `RUSTUP_TOOLCHAIN` environment variable and a directory override all take precedence over the file, and the file takes precedence over the default toolchain.[3]

## Build profiles

Cargo has two built-in profiles. The `dev` profile, used for ordinary builds, turns optimization off and keeps debug information and overflow checks. The `release` profile optimizes at level 3 and leaves out debug information. Link-time optimization (LTO), which optimizes across crates when the program is linked, has a "thin" form that takes much less time than the full form. Fewer codegen units can give faster code but compile more slowly, and the `strip` setting removes symbols or debug information from the output. The `panic` setting chooses whether a panic unwinds the stack, which is the default, or ends the process at once.[4]

Profile overrides set different options for some packages only. An override under `[profile.dev.package."*"]` applies to every dependency but not to the project's own crates, so dependencies can be optimized once while the project's code still builds quickly. Overrides cannot change `panic`, `lto` or `rpath`. Cargo's documentation also warns that generic code is compiled in the crate that uses it, so raising a dependency's optimization level may not speed up generic functions that the project calls.[4]

## Builds for each system

In GitHub Actions, a matrix strategy turns one job definition into many runs, one for each combination of the listed values. A list of operating systems such as `ubuntu-latest` and `windows-latest` therefore gives one build per system. When a job fails and fail-fast is set, the jobs that are still queued or running are cancelled. The `max-parallel` setting limits how many matrix jobs run at the same time.[5]

## Caching

GitHub's cache action can keep files, such as a project's dependencies, from one run to the next. A cache is saved and found by a key. A key that contains the hash of a lock file, made with the `hashFiles` function, changes only when the locked dependencies change, so unchanged dependencies give a cache hit. When no key matches exactly, the action tries the `restore-keys` prefixes in order and restores the newest partial match. A saved cache cannot be changed, so new contents need a new key.[6]

Caches are scoped by branch. A run can restore caches from its own branch and from the default branch, and a pull request can also use its base branch, but caches from sibling or child branches are out of reach. GitHub removes cache entries that have not been used for more than seven days, and a repository has 10 GB of cache by default, with the least recently used entries removed first when the limit is reached.[6]

## Exporting the game

Godot can export a game from the command line with `--export-release` or `--export-debug`, followed by the name of an export preset from the project's `export_presets.cfg` file and the path of the output file. The folder of that path must already exist, and a relative path is taken from the folder of `project.godot`. Export templates must be installed for the editor, unless the preset names a custom template. Both export options also run an import of the project's resources first. On a machine without a graphics card, such as a CI runner, the `--headless` option is required, and it uses a dummy display and a dummy audio driver.[7]

The same command-line options help automated tests. The `--fixed-fps` option forces a fixed frame rate and turns off waiting for real time, so a headless run can step through game time faster than a clock would.[7]

## See also

- [[Rust changes for games and WebAssembly|Background/Rust changes for games and WebAssembly]]
- [[WebAssembly|Background/WebAssembly]]
- [[Rust compile times|Background/Rust compile times]]
- [[Software Vulkan drivers|Background/Software Vulkan drivers]]
- [[Unloading native libraries|Background/Unloading native libraries]]
- [[Parallel work in Git|Background/Parallel work in Git]]

## References

1. ["Hello World"](https://godot-rust.github.io/book/intro/hello-world.html). *The godot-rust book*. Retrieved December 13, 2026.
2. ["Compatibility and stability"](https://godot-rust.github.io/book/toolchain/compatibility.html). *The godot-rust book*. Retrieved December 13, 2026.
3. ["Overrides"](https://rust-lang.github.io/rustup/overrides.html). *The rustup book*. Retrieved December 13, 2026.
4. ["Profiles"](https://doc.rust-lang.org/cargo/reference/profiles.html). *The Cargo Book*. Retrieved December 13, 2026.
5. ["Running variations of jobs in a workflow"](https://docs.github.com/en/actions/writing-workflows/choosing-what-your-workflow-does/running-variations-of-jobs-in-a-workflow). *GitHub Docs*. Retrieved December 13, 2026.
6. ["Dependency caching reference"](https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching). *GitHub Docs*. Retrieved December 13, 2026.
7. ["Command line tutorial"](https://docs.godotengine.org/en/4.4/tutorials/editor/command_line_tutorial.html). *Godot Engine documentation*. Retrieved December 13, 2026.
