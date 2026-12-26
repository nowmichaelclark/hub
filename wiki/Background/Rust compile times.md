# Rust compile times

---

**Rust compile times** are the waits between a change to a Rust program and the moment when it runs. In a survey by the Rust project in 2025, the wait after a small change was the most common complaint, and more than half of the people waited more than ten seconds for a rebuild of the project that troubled them most.

The time goes to a few separate stages: checks, the making of machine code, and linking, in which all parts are joined into one file. Different settings help each stage. Less debug information, a fast linker and a split into smaller packages can shorten the daily wait. Other settings go the other way and trade a longer build for a faster program. Single packages can also get their own settings, so that a program can be partly optimized and still quick to rebuild.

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

The survey of 2025 drew more than 3,700 answers. On a scale from 0 to 10, the average mark for build speed was 6. The most common complaint was the wait for a rebuild after a small change, and 55 percent of the people wait more than ten seconds for one in the project whose build times trouble them most. The Rust team named three causes of slow rebuilds: packages that are compiled again although they did not need it, slow linking, and slow rebuilds of a single package.[1]

On build servers, about a quarter of those who use them called the speed a big problem. Almost 36 percent of that group used no cache.[1] [[Building a Rust GDExtension in CI|Background/Building a Rust GDExtension in CI]] covers caches on such servers.

## Stages

A Rust project consists of crates, the units that the compiler handles one at a time. Crates that do not depend on each other can be compiled at the same time. For each crate, the front end of the compiler turns the code into an intermediate form, and the LLVM library optimizes this form and makes machine code. The work of LLVM can be a large part of the time.[2] At the end of the build, the linker joins everything.[3]

The command `cargo check` looks for errors without the last step, the making of machine code, so it is faster than a full build. It does not report the errors that appear only in that step.[4]

A second build is shorter because of two stores. Dependencies that did not change are normally not built again.[5] Within a changed crate, incremental compilation keeps partial results on disk and reuses them. It is on in development builds and off in release builds. It is used only for the crates of the project itself and for dependencies that are given by a folder path.[6]

## Measuring

`cargo build --timings` writes an HTML page with a chart of all crates over time. It shows how long each one took and which others had to wait for it.[7] The chart can reveal a large crate that holds up the rest and should be split.[2]

The tool `cargo llvm-lines` lists the functions that produce the most work for LLVM. Generic functions are often the most important ones, since the compiler makes a new copy for each type that they are used with. An option of the nightly compiler, `-Zmacro-stats`, shows how much code macros produce.[2]

The Cargo guide advises measuring the work that a team really does, such as a check after a change, a test run or a build on a server. A setting that helps in general may make the build slower in one of these cases.[3]

## Profiles

A profile is a named group of settings in `Cargo.toml`. Among these files, Cargo reads profiles only from the one at the root of the workspace, and ignores those of dependencies. A Cargo configuration file or an environment variable can override them.[6]

*Defaults of the two main profiles in Rust 1.97.[6]*

| Setting | dev | release |
|---|---|---|
| opt-level | 0 | 3 |
| debug | full | none |
| incremental | on | off |
| codegen-units | 256 | 16 |
| overflow-checks | on | off |

### Optimization level

Level 0 applies no optimization, level 1 basic optimization and level 3 all of it. Higher levels may give faster programs and take longer to compile. The Cargo reference advises trying the levels, because level 3 can turn out slower than level 2.[6] The Rust Performance Book says that release builds commonly run 10 to 100 times faster than development builds. It also suggests a profile halfway between the two for programs that are too slow in a development build.[8]

### Debug information

Development builds carry full information for a debugger. The Cargo guide recommends `debug = "line-tables-only"` for the project's own crates and none for the dependencies, which makes both code generation and linking faster.[3] Error traces then still show file names and line numbers.[6] The Performance Book puts the gain from turning debug information off at as much as 20 to 40 percent of a development build.[8]

### Codegen units and link-time optimization

The compiler splits a crate into codegen units and works on them in parallel. More units can mean a shorter build and possibly a slower program. Link-time optimization, or LTO, looks at the whole program while linking. The "fat" form covers all crates. The "thin" form gives similar gains and takes much less time.[6] The Performance Book says that LTO can make a program 10 to 20 percent faster or more, at the cost of longer builds.[8]

## Overrides for single packages

A profile can treat single packages differently. The form `[profile.dev.package."*"]` covers all dependencies but not the crates of the project. The same form with a package name sets the options of one crate. Neither form can set `panic`, `lto` or `rpath`.[6] In this way, dependencies can be optimized while the game's own code stays quick to build. Since Cargo does not normally build unchanged dependencies again,[5] the longer build is paid once.

Generic code is an exception. It may be compiled in the crate that uses it, with the settings of that crate. The Cargo reference gives a vector library with generic types as an example: full optimization of the library may not make the program faster. A crate at level 2 or 3 also does not share such copies with other crates, so the reference suggests trying level 1 for dependencies.[6]

## Linkers

A big part of the time can go to linking, above all in a rebuild after a small change.[8] Since version 1.90, released in September 2025, Rust uses the LLD linker by default on 64-bit x86 Linux. In the team's test with the ripgrep program, linking after a small change became seven times faster, and the whole rebuild took 40 percent less time.[9]

The linkers mold and wild run on Linux and can be faster still, but they are newer. On Windows, LLD is available but is not the default, according to the Performance Book. The book sees no drawback in another linker as long as it works for the program.[8] The Cargo guide warns that some linkers may not support every case, above all with dependencies in C or C++.[3]

## Structure of the code

A change in one crate makes Cargo build again the crates of the workspace that depend on it. According to the survey, splitting large crates into smaller ones is among the most popular and effective ways to shorten a build.[1]

A generic function can be kept small. One way moves the part that does not depend on the type into an ordinary function inside it, which is compiled once. The standard library does this in `std::fs::read`.[2] Unused dependencies and unused features of dependencies make a build longer, and the Cargo guide recommends looking for them from time to time.[3]

## Unneeded rebuilds

Sometimes Cargo builds crates again although nothing seems to have changed. The Cargo FAQ lists causes that have been seen. A build of the whole workspace and a build of one package can select different features for a shared dependency, which is then built again with everything that depends on it. A build script may wait for a file that nobody creates. A second program that checks the code in the background may touch the same files. The variable `CARGO_LOG=cargo::core::compiler::fingerprint=info` makes Cargo print details that help to find the cause.[5] A setting that keeps the features the same for the whole workspace, `feature-unification`, was still experimental in Rust 1.97.[3]

Development and release builds use separate folders, `target/debug` and `target/release`.[8] A crate that is needed in both is therefore built twice.

## Experimental options

Two options need the nightly compiler. The parallel front end uses several threads.[3] In the best cases it cuts the time by up to half, and for some programs it gives nothing.[8] The Cranelift back end should make machine code faster than LLVM, but the result runs more slowly. It supports only certain systems, and it may lack features such as unwinding, the orderly cleanup after a panic.[3]

## See also

- [[Rust changes for games and WebAssembly|Background/Rust changes for games and WebAssembly]]
- [[Rust inside Godot|Background/Rust inside Godot]]
- [[godot-rust in depth|Background/godot-rust in depth]]
- [[Property-based testing|Background/Property-based testing]]
- [[Fast processor code in Rust|Background/Fast processor code in Rust]]

## References

1. ["Rust compiler performance survey 2025 results"](https://blog.rust-lang.org/2025/09/10/rust-compiler-performance-survey-2025-results). *Rust Blog*. September 10, 2025. Retrieved December 25, 2026.
2. Nethercote, Nicholas. ["Compile Times"](https://nnethercote.github.io/perf-book/compile-times.html). *The Rust Performance Book*. Read from its source on GitHub. Retrieved December 25, 2026.
3. ["Optimizing Build Performance"](https://github.com/rust-lang/cargo/blob/rust-1.97.0/src/doc/src/guide/build-performance.md). *The Cargo Book* (Rust 1.97). Retrieved December 25, 2026.
4. ["cargo check"](https://github.com/rust-lang/cargo/blob/rust-1.97.0/src/doc/src/commands/cargo-check.md). *The Cargo Book* (Rust 1.97). Retrieved December 25, 2026.
5. ["Frequently Asked Questions"](https://github.com/rust-lang/cargo/blob/rust-1.97.0/src/doc/src/faq.md). *The Cargo Book* (Rust 1.97). Retrieved December 25, 2026.
6. ["Profiles"](https://github.com/rust-lang/cargo/blob/rust-1.97.0/src/doc/src/reference/profiles.md). *The Cargo Book* (Rust 1.97). Retrieved December 25, 2026.
7. ["Reporting build timings"](https://github.com/rust-lang/cargo/blob/rust-1.97.0/src/doc/src/reference/timings.md). *The Cargo Book* (Rust 1.97). Retrieved December 25, 2026.
8. Nethercote, Nicholas. ["Build Configuration"](https://nnethercote.github.io/perf-book/build-configuration.html). *The Rust Performance Book*. Read from its source on GitHub. Retrieved December 25, 2026.
9. ["Faster linking times with 1.90.0 stable on Linux using the LLD linker"](https://blog.rust-lang.org/2025/09/01/rust-lld-on-1.90.0-stable/). *Rust Blog*. September 1, 2025. Retrieved December 25, 2026.

*Categories: Rust | Compilers | Programming tools*
