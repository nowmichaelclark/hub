# Embedding a scripting language

---

**Embedding a scripting language** means putting the interpreter of a small language inside a larger program, such as a game engine, so that the program can load and run scripts while it keeps control of what those scripts can reach. Lua was designed for this job, and Roblox's Luau, the small language Wren and WebAssembly runtimes are newer choices. A game that runs scripts written by its players cares about three things more than most: how easily the host and the scripts exchange data, how well the scripts are kept away from the rest of the machine, and whether one script gives the same result on every computer.

**Contents**

- 1 Lua and its C interface
- 2 Luau
- 3 Wren
- 4 WebAssembly as a script runtime
- 5 The same result everywhere
- 6 See also
- 7 References

## Lua and its C interface

Roberto Ierusalimschy, one of Lua's designers, calls Lua an embedded language: it is not a program that runs alone but a library that other programs link to, and the host can add its own functions to it.[1] Host and scripts talk through an "omnipresent virtual stack": C code pushes values onto the stack and calls Lua, and reads the results back from the stack.[1] He warns that most functions of this interface do not check their arguments, so the host's C code must call them correctly.[1]

The host can also decide how Lua gets memory. The Lua 5.4 manual describes a custom allocator function that the host gives to Lua; the allocator returns NULL when it cannot fulfill a request.[2] By default Lua 5.4 uses 64-bit integers and double-precision floats, and a build option, LUA_32BITS, changes both to 32 bits.[2]

## Luau

Luau is the language of Roblox. Roblox began to use Lua 5.1 around 2006, and Luau grew from it, with more speed, new features, a linter and gradual types.[3] The Luau team says that Roblox could not make large changes that would break existing scripts, so Luau stays close to Lua 5.1.[3] Over time it became, in its own words, "a safe, secure sandboxed environment" for code that Roblox does not control.[3]

Luau's sandbox page lists what an embedding host gets. Libraries that reach the outside world, such as io and package, are removed, and os keeps only its clock and date functions.[4] Each script has its own global table, and the built-in library tables are read-only.[4] The [[Sandboxing untrusted content|Background/Sandboxing untrusted content]] page describes the rest of this sandbox.

## Wren

Wren is a small, class-based scripting language that its site describes as "Smalltalk in a Lua-sized package".[5] Its virtual machine is under 4,000 semicolons of C, has no dependencies, and is built to be embedded through a simple C interface.[5] Classes and fibers are built into the language.[5] The fantasy console TIC-80 accepts Wren as one of its languages ([[Fantasy consoles|Background/Fantasy consoles]]).

## WebAssembly as a script runtime

A host can also run WebAssembly modules as scripts, so that players write in any language that compiles to WebAssembly. The WebAssembly project describes the format as "a portable sandboxed platform with limited, local, nondeterminism".[6] A runtime such as Wasmtime can count the instructions that a module runs, with a budget of "fuel", or interrupt it when an epoch counter moves on.[7] Wasmtime says fuel is deterministic but somewhat expensive, and that epochs are cheaper but depend on wall-clock time, so they are not deterministic.[7]

## The same result everywhere

A game that replays, shares or checks player scripts needs every machine to compute the same result. WebAssembly is close to this but not exact: the bits of a NaN value can differ between machines, running out of memory or stack is not predictable, threads with shared memory can see loads in different orders, and some SIMD instructions may vary.[6] Wasmtime's guide to deterministic execution lists the steps that close these gaps: give modules only deterministic imports, turn on NaN canonicalization, make the relaxed SIMD instructions deterministic, handle memory and table growth that can fail, and stop long runs with fuel instead of epochs.[8] NaN canonicalization replaces every NaN with one standard value, which costs some speed and is off by default.[7]

For Lua, the size of numbers is a build choice (LUA_32BITS), so a host that wants the same results on every machine has to build Lua the same way on every machine.[2] The [[Floating-point determinism|Background/Floating-point determinism]] page covers the arithmetic side of this problem.

## See also

- [[Sandboxing untrusted content|Background/Sandboxing untrusted content]]
- [[WebAssembly|Background/WebAssembly]]
- [[Floating-point determinism|Background/Floating-point determinism]]
- [[Fantasy consoles|Background/Fantasy consoles]]
- [[User-generated content platforms|Background/User-generated content platforms]]

## References

1. Ierusalimschy, Roberto. ["An Overview of the C API"](https://www.lua.org/pil/24.html). *Programming in Lua* (first edition). Retrieved December 15, 2026.
2. ["Lua 5.4 Reference Manual"](https://www.lua.org/manual/5.4/manual.html). *Lua*. Retrieved December 15, 2026.
3. ["Why Luau?"](https://luau.org/why). *Luau*. Retrieved December 15, 2026.
4. ["Sandboxing"](https://luau.org/sandbox). *Luau*. Retrieved December 15, 2026.
5. ["Wren"](https://wren.io/). *Wren*. Retrieved December 15, 2026.
6. ["Nondeterminism in WebAssembly"](https://webassembly.org/docs/nondeterminism/). *WebAssembly*. Retrieved December 15, 2026.
7. ["Config"](https://docs.wasmtime.dev/api/wasmtime/struct.Config.html). *Wasmtime API documentation*. Retrieved December 15, 2026.
8. ["Deterministic Execution"](https://docs.wasmtime.dev/examples-deterministic-wasm-execution.html). *Wasmtime*. Retrieved December 15, 2026.
