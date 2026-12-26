# Fast processor code in Rust

---

**Fast processor code in Rust** is code that does a heavy calculation, such as making noise for a landscape, in as little processor time as possible. Two steps matter most. A profiler shows where the time goes, and the few loops that it points to are then written so that the compiler can work on several numbers at once.

The compiler does the second step by itself when a loop is simple enough. This is called automatic vectorization, and it uses the processor's vector registers, which hold several numbers side by side. Function calls, complicated branches and data that are spread over memory often prevent it. For a generator that has to give the same world on every computer, a third concern comes in: the faster version must give exactly the same bits.

**Contents**

- 1 Finding the slow part
- 2 Doing less work
- 3 Automatic vectorization
  - 3.1 What prevents it
  - 3.2 Batches of numbers
  - 3.3 Checking the result
- 4 The same bits
- 5 Build settings
- 6 See also
- 7 References

## Finding the slow part

A sampling profiler stops the program many times each second and notes which functions are running. The profiler samply does this on Linux, macOS and Windows, 1,000 times per second by default, and it shows the result in the Firefox Profiler. On macOS and Windows it also records threads that wait. On Linux it sees only the time when a thread runs.[1] The Rust Performance Book, by Nicholas Nethercote and others, lists more tools with their systems, such as perf for Linux, Instruments for macOS, and Intel VTune and AMD μProf.[2]

A release build may need some debug information for this, so that the profiler can show source lines. The book gives `debug = "line-tables-only"` in the release profile, which adds them without the full data. The compiler may also leave out frame pointers, which can spoil the recorded call stacks, and `-C force-frame-pointers=yes` keeps them.[2] The code of a Godot extension runs inside the process of the game, so that process is the one to record, with the release build of the library.

## Doing less work

Work that is left out costs nothing, and a compiler seldom finds such savings by itself. A pass over a whole map may matter only near an edge, so it can run on the tiles that touch one. A placement rule that is cheap, such as a test for free room, can run before one that is expensive. A slow noise that changes little between neighbors can be computed on a coarse grid and blended. A search in a hash map can become a read from a flat table when the keys are grid positions. [[Data-oriented design|Background/Data-oriented design]] describes how the layout of data in memory adds to this.

Work can also be shared between processor cores, which [[Threads on phones|Background/Threads on phones]] covers. The passes that need the results of their neighbors in order are the hard part. Often only a small part of such a pass needs the order, and the rest can be computed for all cells first.

## Automatic vectorization

Rust uses the LLVM compiler, whose loop vectorizer turns a loop over single numbers into one over groups of numbers. It accepts loops with an unknown number of rounds and handles the rest at the end one by one. It can turn simple conditions into code without branches. When it cannot prove that two arrays do not overlap, it adds a test that runs first and falls back to the plain loop.[3]

### What prevents it

Calls to functions can stop the vectorizer. LLVM can vectorize a list of mathematical functions, among them the square root, rounding, the sine and the power, but many of these only with a special library that has vector versions of them.[3] A sine from the standard library inside a loop over noise values can therefore keep the whole loop slow.

Sums of floating-point numbers are another. A group of numbers adds up in another order than the plain loop, and the rounding then differs. On most targets LLVM therefore needs permission to change the order, which C compilers give with parts of the fast-math setting. On some, such as 64-bit ARM, it can keep the order in a vector loop, but usually with a smaller gain.[3] Since version 1.98, stable Rust has special algebraic operators for such permission. Its documentation says that they may unlock vectorization, and that their results can differ from one call to the next.[4]

Checks that an index is inside its array can also be in the way. The Rust Performance Book says that they matter less often than expected. Its safe cures are to go over the elements with an iterator, to take a slice of the right length before the loop, or to assert the range of the index first.[5]

### Batches of numbers

A function can be written to take an array of four or eight numbers and to return as many. Inside, a loop with a fixed count does the same steps for each number, with no call and no branch. The caller collects its inputs into such batches. The standard library helps with `chunks_exact`, which cuts a slice into parts of one size. Its documentation says that the compiler can often optimize it better than `chunks`, because every part has exactly the same length.[6]

Conditions inside the batch become arithmetic. Both results are computed, and the right one is chosen by a mask made of bits. This is extra work for one number alone, but it can pay off for a group.

### Checking the result

Whether a loop was vectorized does not show in the source. LLVM can report it: its remarks name the loops that were vectorized, the ones that were not, and the reason.[3] The Rust compiler passes such remarks on with the option `-C remark`.[7] The surest test is still a measurement, as [[Measuring small speed changes|Background/Measuring small speed changes]] describes, since vector code can also be slower when the groups are small or the data has to be collected first.

## The same bits

The documentation of Rust says that the precision of functions such as `sin` and `exp` is not deterministic. It can change with the platform and the Rust version, and even between two calls in one run.[4] Addition, subtraction, multiplication, division and the square root are different: each result is rounded in the way that the IEEE 754 standard sets.[4] A generator that must give the same result everywhere therefore computes its own sine from these basic operations. Such a function also needs no library, so it suits the vectorizer.

A vector version of that function gives the same bits if it does the same operations in the same order for each number. In Rust, a multiplication and an addition are each rounded. `mul_add` joins them into one fused step with a single rounding. The standard fixes its result as well, but it can differ from that of two separate steps.[4] A test over many thousands of inputs can compare the bits of the old and the new function. [[Floating-point determinism|Background/Floating-point determinism]] covers the wider subject.

## Build settings

The Rust Performance Book names several settings of the release profile. Link-time optimization can improve speed by 10 to 20 percent or more, in the book's words. A single codegen unit may help too, at the price of a longer build. The option `-C target-cpu=native` lets the compiler use every feature of the processor that it runs on, and it helps mostly with vector code. The book advises measuring each change.[8]

The last option does not fit a game that is given to others. The book reserves it for programs that need not run on older or other processors.[8] It also takes the processor of the computer that builds the program, not the player's. Without it, each target has a default processor type with its own set of features.[7] [[Rust compile times|Background/Rust compile times]] covers what such settings do to the build.

## See also

- [[SIMD on ARM and WebAssembly|Background/SIMD on ARM and WebAssembly]]
- [[Loading worlds in the background|Background/Loading worlds in the background]]
- [[Noise for terrain and placement|Background/Noise for terrain and placement]]
- [[Memory allocation for games|Background/Memory allocation for games]]
- [[Profiling Godot on a laptop GPU|Background/Profiling Godot on a laptop GPU]]

## References

1. ["samply"](https://github.com/mstange/samply). GitHub. Retrieved December 26, 2026.
2. Nethercote, Nicholas. ["Profiling"](https://nnethercote.github.io/perf-book/profiling.html). *The Rust Performance Book*. Retrieved December 26, 2026.
3. ["Auto-Vectorization in LLVM"](https://llvm.org/docs/Vectorizers.html). *LLVM documentation*. Retrieved December 26, 2026.
4. ["Primitive Type f32"](https://doc.rust-lang.org/std/primitive.f32.html). *The Rust Standard Library*. Retrieved December 26, 2026.
5. Nethercote, Nicholas. ["Bounds Checks"](https://nnethercote.github.io/perf-book/bounds-checks.html). *The Rust Performance Book*. Retrieved December 26, 2026.
6. ["library/core/src/slice/mod.rs"](https://github.com/rust-lang/rust/blob/1.90.0/library/core/src/slice/mod.rs). *Rust* source (1.90.0). GitHub. Retrieved December 26, 2026.
7. ["Codegen Options"](https://doc.rust-lang.org/rustc/codegen-options/index.html). *The rustc book*. Retrieved December 26, 2026.
8. Nethercote, Nicholas. ["Build Configuration"](https://nnethercote.github.io/perf-book/build-configuration.html). *The Rust Performance Book*. Retrieved December 26, 2026.
