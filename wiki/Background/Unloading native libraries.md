# Unloading native libraries

---

In software, **unloading a native library** means taking a shared library, such as a DLL file on Windows or an .so file on Linux, out of the memory of a program that is still running. After that, the addresses where its code stood hold nothing. A thread that still runs that code, or that calls into it later, crashes the program.

The fault is common in plug-ins that start threads of their own. It can appear when the host program quits, because the host closes its plug-ins while the threads still live. It depends on timing, so it can show in only some of the runs. There are two cures. The plug-in can stop all of its threads before it is closed, or it can ask the system to keep it in memory until the process ends. The second cure stops hot reloading, which needs the old copy to leave.

*Ways to keep a library in memory*

| System | Way | Where it is set |
|---|---|---|
| Linux (glibc) | `RTLD_NODELETE` flag of `dlopen` | in the program that opens it |
| Linux (glibc) | one more `dlopen`, never closed | in the library or the program |
| Linux (GNU linker) | `-z nodelete` | when the library is linked |
| Linux (musl) | nothing to do | libraries always stay |
| Windows | `GetModuleHandleEx` with the PIN flag | in the library or the program |

**Contents**

- 1 Reference counts
- 2 Threads that outlive the library
- 3 Thread pools in Rust
- 4 Thread-local values
- 5 Keeping a library loaded
- 6 Extensions in Godot
- 7 See also
- 8 References

## Reference counts

A program opens a library with `dlopen` on Linux or `LoadLibrary` on Windows, and closes it with `dlclose` or `FreeLibrary`. On Linux with the glibc C library, the system counts how many times each library was opened. Each `dlclose` takes one from the count. At zero, and when no other library needs its symbols, the library's destructor functions run and it is unloaded. The manual adds that a successful `dlclose` does not promise that the symbols are gone from memory.[1]

The C library musl, used by some Linux systems, works in another way. Its `dlclose` does nothing, and each library stays until the process ends. The project gives a reason: under glibc's approach, a library that was not designed for `dlclose` may leave references to itself behind, and taking it out of memory then causes a crash later on.[2] A program that never crashes on one system can therefore crash on another.

## Threads that outlive the library

Raymond Chen of Microsoft described the usual case in 2013. A program loads a DLL and calls a function that starts a background thread. It then frees the DLL while the thread is running. The thread goes on at an address where there is no longer any code, and the program crashes. Chen called this a very common class of error. In his work on compatibility, most of the Internet Explorer crashes that he looked at came from a plug-in that was unloaded while it still had a thread.[3]

His cure is for the DLL to take one more reference to itself before it starts the thread. The thread gives the reference back when it ends. It cannot do this with a plain `FreeLibrary`, because the call would return into code that is gone. Windows has `FreeLibraryAndExitThread` for this purpose, which frees the library and ends the thread from code that stays in memory.[3][4]

Waiting for the threads at the last moment is dangerous on Windows. Microsoft's guide to DLLs says that waiting for a thread inside `DllMain`, the function that the system calls when a DLL is unloaded, can cause a deadlock: the ending thread needs a lock that the waiting thread holds. The guide says that there is no straightforward way to solve the problem completely.[5] When the whole process ends, by contrast, the system has already stopped the other threads, and the guide calls an empty handler ideal.[5]

## Thread pools in Rust

A thread pool is a group of threads that wait for work. The Rust library Rayon starts a global pool the first time that it is needed. Its documentation says that this pool does not end until the entire process exits.[6] The source code explains that the global pool holds a reference that is never given back.[7] A pool that the program makes itself is different. When its `ThreadPool` value is dropped, the threads get a signal to stop, and they finish the work that was already given to them first.[8] The program itself has to wait until they have ended, if that matters to it.[6]

A plug-in that uses the global pool thus always has threads that are alive when the host closes it. Waiting for its own jobs to finish is not enough, because an idle thread still runs the pool's code while it looks for work or goes to sleep. [[Threads on phones|Background/Threads on phones]] describes how such pools share work.

## Thread-local values

A thread-local value has one copy for each thread, and it can have a destructor that runs when the thread ends. If the library with that destructor is gone, the thread jumps to missing code as it ends. A report to the Rust project from 2021 describes such a crash with a Rust library that was loaded at run time. It crashed with glibc 2.17 but not with later versions. The author of the report suggested a reason: later versions seem never to unload a library fully once it has registered such destructors.[9] The same report names the linker option that keeps the library in memory as a workaround.[9]

This has a side effect for hot reloading. On such a system, `dlclose` can succeed while the old library stays, and opening the same file again can give the old code.

## Keeping a library loaded

On Linux, the `RTLD_NODELETE` flag tells `dlopen` not to unload the library during `dlclose`.[1] The GNU linker can write the same wish into the library itself with `-z nodelete`.[10] A library that is already loaded can also open itself once more and never close it. The count then never comes down to zero.[1]

On Windows, `GetModuleHandleEx` has a flag named `GET_MODULE_HANDLE_EX_FLAG_PIN`. The module then stays loaded until the process ends, no matter how many times `FreeLibrary` is called. A second flag, `GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS`, lets the caller name the module by any address inside it, so a library can pin itself without knowing its own file name.[11]

The cost is small when a program loads a fixed set of libraries. The musl project notes that the memory of closed libraries is only a problem for a program that opens an endless series of different ones.[2]

## Extensions in Godot

Godot loads a native extension, or GDExtension, as a shared library. The source code of Godot 4.7.1 closes it through the same two system calls: `dlclose` on Unix systems[12] and `FreeLibrary` on Windows.[13] The engine does not wait there for threads that an extension started itself. A Rust extension that uses Rayon's global pool is thus exposed to the fault each time that the game quits. [[Rust inside Godot|Background/Rust inside Godot]] describes how such libraries plug in.

The editor needs the opposite. An extension file can set `reloadable`, and the library is then loaded again after each new build. The documentation promises this for C++ extensions and says that bindings for other languages may or may not support it.[14] A library that pins itself in the editor would keep its old code. [[godot-rust in depth|Background/godot-rust in depth]] covers what else limits hot reloading.

## See also

- [[Loading worlds in the background|Background/Loading worlds in the background]]
- [[Building a Rust GDExtension in CI|Background/Building a Rust GDExtension in CI]]
- [[Rust compile times|Background/Rust compile times]]

## References

1. ["dlopen(3)"](https://man7.org/linux/man-pages/man3/dlopen.3.html). *Linux manual page*. man7.org. Retrieved December 26, 2026.
2. ["Functional differences from glibc"](https://wiki.musl-libc.org/functional-differences-from-glibc.html). *musl libc*. Retrieved December 26, 2026.
3. Chen, Raymond (November 5, 2013). ["What is the point of FreeLibraryAndExitThread?"](https://devblogs.microsoft.com/oldnewthing/20131105-00/?p=2733). *The Old New Thing*. Microsoft. Retrieved December 26, 2026.
4. ["FreeLibraryAndExitThread function"](https://learn.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-freelibraryandexitthread). *Win32 API documentation*. Microsoft. Retrieved December 26, 2026.
5. ["Dynamic-Link Library Best Practices"](https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-best-practices). *Win32 documentation*. Microsoft. Retrieved December 26, 2026.
6. ["rayon-core/src/lib.rs"](https://github.com/rayon-rs/rayon/blob/main/rayon-core/src/lib.rs). *Rayon* source. GitHub. Retrieved December 26, 2026.
7. ["rayon-core/src/registry.rs"](https://github.com/rayon-rs/rayon/blob/main/rayon-core/src/registry.rs). *Rayon* source. GitHub. Retrieved December 26, 2026.
8. ["Struct ThreadPool"](https://docs.rs/rayon/latest/rayon/struct.ThreadPool.html). *Rayon documentation*. Docs.rs. Retrieved December 26, 2026.
9. ["Segmentation fault when thread using dynamically loaded Rust library exits"](https://github.com/rust-lang/rust/issues/91979). *Rust* issue tracker. GitHub. Retrieved December 26, 2026.
10. ["Command-line Options"](https://sourceware.org/binutils/docs/ld/Options.html). *GNU linker manual*. Sourceware. Retrieved December 26, 2026.
11. ["GetModuleHandleExW function"](https://learn.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-getmodulehandleexw). *Win32 API documentation*. Microsoft. Retrieved December 26, 2026.
12. ["drivers/unix/os_unix.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/drivers/unix/os_unix.cpp). *Godot* source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
13. ["platform/windows/os_windows.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/platform/windows/os_windows.cpp). *Godot* source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
14. ["The .gdextension file"](https://docs.godotengine.org/en/stable/engine_details/engine_api/gdextension/gdextension_file.html). *Godot Engine documentation*. Retrieved December 26, 2026.
