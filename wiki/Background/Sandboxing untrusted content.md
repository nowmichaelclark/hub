# Sandboxing untrusted content

---

**Sandboxing untrusted content** means running code that a program did not write and cannot trust, such as scripts made by players, so that the code can do its job but cannot harm the host, read private data, or use up the machine. A sandbox has two halves. It takes away dangerous abilities, such as files and the network, and it limits resources, such as CPU time and memory. Roblox's Luau and WebAssembly runtimes such as Wasmtime show both halves, and they also show that some limits cost speed or break determinism.

**Contents**

- 1 What a sandbox must stop
- 2 Taking away abilities
- 3 Limiting CPU time
- 4 Limiting memory
- 5 See also
- 6 References

## What a sandbox must stop

The Luau team lists the threats that its sandbox is built against.[1] A script must not reach the host's files, processes or network. It must not use a memory-safety bug in the virtual machine to escape, which is why the team fuzzes the VM. It must not escape through the standard library. The host's own functions must not leak data or let a script fingerprint the user. And a script must not use up the CPU with a loop that never ends, use up all the memory, or run bytecode that was changed by hand.[1]

## Taking away abilities

In Luau, the io and package libraries are removed, os keeps only clock, date, difftime and time, and most of the debug library is gone, together with dofile and loadfile.[1] Functions that load or dump bytecode are removed, because the VM assumes that the Luau compiler made every piece of bytecode that it runs; the team advises a host that stores bytecode to sign or encrypt it.[1] collectgarbage accepts only "count", and the built-in library tables, the string metatable and the global table are read-only.[1] Each script gets its own global table that reaches the built-ins through a lookup.[1] Luau has no __gc metamethod for scripts; only the host can attach destructors to its own objects.[1]

The WebAssembly project calls its format "a portable sandboxed platform".[2] Wasmtime's guide to deterministic execution begins with the functions that the host imports into a module, which must be deterministic as well.[3]

## Limiting CPU time

A sandbox must be able to stop a script that runs too long. Luau lets the host set an interrupt handler that the VM calls "eventually" while a script runs, and the host can stop the script from there.[1] Roblox uses this for a watchdog that stops a Studio script after 10 seconds, and that interrupts scripts one second after the client starts to shut down.[1]

Wasmtime gives two ways to do the same.[4] Fuel counts the work that a module does: a store starts with no fuel, the host adds a budget, and the module traps when the budget runs out.[5] Wasmtime says that fuel is "completely deterministic", but that it slows modules more than epochs do.[4] Epoch interruption checks a counter that the host moves forward on a timer, which costs little, but it depends on wall-clock time and so is not deterministic.[4] Wasmtime's configuration notes say that epochs can be two to three times cheaper than fuel in some measurements.[5] A game that must give the same result on every machine, as in [[Embedding a scripting language|Background/Embedding a scripting language]], uses fuel; Wasmtime's guide to deterministic execution says to use deterministic interruption, if any.[3]

## Limiting memory

Luau sets no memory limit by default, but the host can configure one.[1] In standard Lua, the host passes its own allocator function to the VM, and the allocator returns NULL when it will not or cannot give more memory.[6] In WebAssembly, running out of memory or stack is one of the few places where results are not predictable, so a host that needs determinism must handle memory growth that can fail.[2][3]

## See also

- [[Embedding a scripting language|Background/Embedding a scripting language]]
- [[WebAssembly|Background/WebAssembly]]
- [[User-generated content platforms|Background/User-generated content platforms]]
- [[Memory allocation for games|Background/Memory allocation for games]]

## References

1. ["Sandboxing"](https://luau.org/sandbox). *Luau*. Retrieved December 15, 2026.
2. ["Nondeterminism in WebAssembly"](https://webassembly.org/docs/nondeterminism/). *WebAssembly*. Retrieved December 15, 2026.
3. ["Deterministic Execution"](https://docs.wasmtime.dev/examples-deterministic-wasm-execution.html). *Wasmtime*. Retrieved December 15, 2026.
4. ["Interrupting Wasm Execution"](https://docs.wasmtime.dev/examples-interrupting-wasm.html). *Wasmtime*. Retrieved December 15, 2026.
5. ["Config"](https://docs.wasmtime.dev/api/wasmtime/struct.Config.html). *Wasmtime API documentation*. Retrieved December 15, 2026.
6. ["Lua 5.4 Reference Manual"](https://www.lua.org/manual/5.4/manual.html). *Lua*. Retrieved December 15, 2026.
