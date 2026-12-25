# Rust compile times

---

**Rust compile times** are the waits between a change to a Rust program and the moment when it runs. A large project can take minutes to build from nothing, and a small change can still cost several seconds. In a survey by the Rust project in 2025, the wait after a small change was the most common complaint.

The time goes to a few separate stages: checks, the making of machine code, and linking, in which all parts are joined into one file. Different settings help each stage. For daily work, less debug information, a fast linker and a sensible split into packages matter most. For a finished build, the settings go the other way and trade a long build for a faster program. A game needs a middle way, because a build without any optimization may run too slowly to play.

**Contents**

- 1 Survey
- 2 Stages
- 3 Measuring
- 4 Profiles
  - 4.1 Optimization level
  - 4.2 Debug information
  - 4.3 Codegen units and link-time optimization
- 5 Overrides for single packages
- 6 Linkers
- 7 Structure of the code
- 8 Unneeded rebuilds
- 9 Experimental options
- 10 See also
- 11 References

## Survey

The survey of 2025 drew more than 3,700 answers. On a scale from 0 to 10, the average mark for build speed was 6. About 55 percent of the people wait more than ten seconds for a rebuild. The Rust team named three causes of slow rebuilds: packages that are compiled again although they did not need it, slow linking, and slow rebuilds of a single package.[1]

On build servers, about a quarter of those who use them called the speed a major problem. Almost 36 percent of that group used no cache.[1] [[Building a Rust GDExtension in CI|Background/Building a Rust GDExtension in CI]] covers caches on such servers.

## Stages

A Rust project consists of crates, the units that the compiler handles one at a time. Cargo, the build tool, compiles crates in parallel where their order allows it. For each crate, the front end reads and checks the code. The LLVM library then turns it into machine code, which can be a large part of the time.[2] At the end, the linker joins all crates.

The command `cargo check` does only the first part and makes no program. The Cargo guide lists it as the usual way to get answers from the compiler while writing.[3]

A second build is shorter because of two stores. Crates that did not change are not built again. Within a changed crate, incremental compilation keeps partial results on disk and reuses them. It is on in development builds, off in release builds, and used only for the crates of the project itself.[4]

## Measuring

`cargo build --timings` writes an HTML page with a chart of all crates over time. It shows how long each one took and which others had to wait for it.[5] A single long bar near the end that everything waits for is a crate worth splitting.[2]

The tool `cargo llvm-lines` lists the functions that produce the most work for LLVM. Generic functions often lead the list, since the compiler makes a new copy for each type that they are used with. An option of the nightly compiler, `-Zmacro-stats`, shows how much code each macro writes.[2]

A fair measurement repeats the case that matters. The Cargo guide advises measuring the work that a team really does, such as a check after a change, a test run or a build on a server, because a setting that helps one of them may slow another.[3]

## Profiles

A profile is a named group of settings in `Cargo.toml`. Cargo reads profiles only from the file at the root of the workspace, and ignores those of dependencies.[6]

*Defaults of the two main profiles in Rust 1.97.[4]*

| Setting | dev | release |
|---|---|---|
| opt-level | 0 | 3 |
| debug | full | none |
| incremental | on | off |
| codegen-units | 256 | 16 |
| overflow-checks | on | off |

### Optimization level

Level 0 builds fastest and runs slowest. The Rust Performance Book says that release builds commonly run 10 to 100 times faster than development builds.[6] Level 1 applies basic optimizations and is a common compromise for games. The Cargo reference advises trying the levels, because a higher one is not always faster.[4]

### Debug information

Development builds carry full information for a debugger, which costs time in both code generation and linking. The Cargo guide recommends `debug = "line-tables-only"` for the project's own crates and none for the dependencies. Error traces then still show file names and line numbers.[3] The Performance Book puts the gain from turning debug information off at as much as 20 to 40 percent of a development build.[6]

### Codegen units and link-time optimization

The compiler splits a crate into codegen units and works on them in parallel. More units mean a shorter build and possibly a slower program. Link-time optimization, or LTO, looks across crates while linking. The "fat" form covers everything. The "thin" form is similar and takes much less time.[4] The Performance Book gives 10 to 20 percent or more as the usual gain in speed from LTO, at the cost of longer builds.[6] Both settings belong in builds for players and not in the daily loop.

## Overrides for single packages

A profile can treat single packages differently. The form `[profile.dev.package."*"]` covers all dependencies but not the crates of the project.[4] Dependencies change rarely, so they can be fully optimized once and then reused, while the game's own code stays quick to build. The same form with a package name can optimize one heavy crate, such as a world generator, in every build.

Generic code is an exception. It is compiled in the crate that uses it, with the settings of that crate. A vector library with generic types may therefore stay slow in a development build, even when the library itself is set to full optimization.[4] A crate at level 2 or 3 also does not share such copies with other crates, so more of them are made.[4] If a hot loop is slow for this reason, it can move into a crate of its own that is optimized.

## Linkers

After a small change, one crate is compiled but the whole program is linked, so linking can take most of the wait. Since version 1.90, released in September 2025, Rust uses the LLD linker by default on 64-bit x86 Linux. In the team's test with the ripgrep program, linking after a small change was about seven times faster, and the whole rebuild took about 40 percent less time.[7] Settings from older guides that select LLD by hand are no longer needed there.

The linkers mold and wild can be faster still on Linux, but they are newer. On Windows, LLD is available but was not the default when the Performance Book was last read for this page.[6] Changing the linker has no effect on the speed of the finished program.

## Structure of the code

A change in one crate makes Cargo build again every crate that depends on it. A large crate at the bottom of the tree is therefore costly to edit, and code that changes daily belongs near the top. A split also lets more crates compile at the same time.[2]

A generic function can be kept small. The usual trick moves the part that does not depend on the type into an ordinary function inside it, which is compiled once. The standard library does this in `std::fs::read`.[2] Unused dependencies and unused features of dependencies add work without any use, and the Cargo guide suggests a regular search for them.[3]

## Unneeded rebuilds

Sometimes Cargo builds everything again although nothing seems to have changed. The Cargo FAQ lists the usual causes. Building one package of a workspace and then the whole workspace can select different features for a shared dependency, which is then built twice. A build script may wait for a file that nobody creates. A second program, such as an editor that checks the code in the background, may touch the same files. The variable `CARGO_LOG=cargo::core::compiler::fingerprint=info` makes Cargo print why it builds a crate again.[8] A setting that keeps the features the same for the whole workspace, `feature-unification`, was still experimental in Rust 1.97.[3]

Development and release builds use separate folders, `target/debug` and `target/release`.[6] A script that uses both pays for both.

## Experimental options

Two options need the nightly compiler. The parallel front end uses several threads within one crate. In the best cases it cuts the time by up to half, and in others it gives nothing.[6] The Cranelift back end makes machine code faster than LLVM, but the result runs more slowly, supports fewer systems, and may lack features such as the unwinding that catches a panic.[3] A program that relies on catching panics, as many libraries loaded by a [[game engine|Background/godot-rust in depth]] do, cannot use it without a test of that case.

## See also

- [[Rust changes for games and WebAssembly|Background/Rust changes for games and WebAssembly]]
- [[Rust inside Godot|Background/Rust inside Godot]]
- [[Property-based testing|Background/Property-based testing]]

## References

1. ["Rust compiler performance survey 2025 results"](https://blog.rust-lang.org/2025/09/10/rust-compiler-performance-survey-2025-results). *Rust Blog*. September 10, 2025. Retrieved December 25, 2026.
2. Nethercote, Nicholas. ["Compile Times"](https://nnethercote.github.io/perf-book/compile-times.html). *The Rust Performance Book*. Read from its source on GitHub. Retrieved December 25, 2026.
3. ["Optimizing Build Performance"](https://github.com/rust-lang/cargo/blob/rust-1.97.0/src/doc/src/guide/build-performance.md). *The Cargo Book* (Rust 1.97). Retrieved December 25, 2026.
4. ["Profiles"](https://github.com/rust-lang/cargo/blob/rust-1.97.0/src/doc/src/reference/profiles.md). *The Cargo Book* (Rust 1.97). Retrieved December 25, 2026.
5. ["Reporting build timings"](https://github.com/rust-lang/cargo/blob/rust-1.97.0/src/doc/src/reference/timings.md). *The Cargo Book* (Rust 1.97). Retrieved December 25, 2026.
6. Nethercote, Nicholas. ["Build Configuration"](https://nnethercote.github.io/perf-book/build-configuration.html). *The Rust Performance Book*. Read from its source on GitHub. Retrieved December 25, 2026.
7. ["Faster linking times with 1.90.0 stable on Linux using the LLD linker"](https://blog.rust-lang.org/2025/09/01/rust-lld-on-1.90.0-stable/). *Rust Blog*. September 1, 2025. Retrieved December 25, 2026.
8. ["Frequently Asked Questions"](https://github.com/rust-lang/cargo/blob/rust-1.97.0/src/doc/src/faq.md). *The Cargo Book* (Rust 1.97). Retrieved December 25, 2026.

*Categories: Rust | Compilers | Programming tools*
