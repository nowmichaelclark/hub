# Native crashes

---

In software, a **native crash** happens when the operating system stops a program because its machine code did something that is not allowed, such as reading memory that does not belong to it. The program ends at once. No error message of its own appears, and a log may simply stop in the middle.

A crash like this leaves other traces. The exit code names the signal, the system can save the memory of the program in a file, and a debugger can read from that file which thread was running and what code called it. This works well only if the names of the functions were kept when the program was built. Crashes that depend on timing need one more step, a way to run the program many times under load.

*Exit codes after a crash on Linux, as a shell shows them*

| Code | Signal | Usual meaning |
|---|---|---|
| 132 | 4, SIGILL | An instruction that the processor does not know |
| 134 | 6, SIGABRT | The program stopped itself with the function `abort` |
| 137 | 9, SIGKILL | The system or another program ended it by force |
| 139 | 11, SIGSEGV | Access to memory that is not allowed |

**Contents**

- 1 Exit codes
- 2 Crash dumps
  - 2.1 Linux
  - 2.2 Windows
- 3 Names in the call stack
- 4 Godot's crash handler
- 5 Crashes that appear rarely
- 6 Sanitizers
- 7 See also
- 8 References

## Exit codes

When a program on Linux ends because of a signal, the Bash shell reports 128 plus the number of the signal as the exit status.[1] The common signals are 4 for an illegal instruction, 6 for a call of the function `abort`, 9 for a forced end and 11 for an invalid use of memory, also called a segmentation fault.[2] A value of 139 is thus signal 11. On Windows, the matching code is 0xC0000005, an access violation, whose message names the instruction and the memory address.[3]

An exit code can hide a crash or invent a success. A script that pipes the output of a game into another command gets the status of the last command in the pipe, unless the shell option `pipefail` is set.[4] A test that reads "all checks passed" in the log can still have crashed afterwards, while the program was closing. A test script therefore has to look at both the text and the status.

## Crash dumps

### Linux

Linux can write the memory of a crashed program to a core dump. The file `/proc/sys/kernel/core_pattern` sets its name, or names a program that receives it. No file is written when the limit `RLIMIT_CORE` is zero or the folder cannot be written to. On systems with systemd, the dump usually goes to a store of its own, where the tool `coredumpctl` lists it and takes it out.[5]

A debugger such as GDB opens the dump together with the program and shows the call stack of each thread. If the address of a frame belongs to no loaded file at all, the code itself may have been removed. [[Unloading native libraries|Background/Unloading native libraries]] describes that case.

### Windows

Windows Error Reporting can save dumps on the user's own computer. The feature is off by default, and an administrator turns it on with a registry key named `LocalDumps`. A subkey with the name of the program limits the settings to that program. By default, the files go to the folder `%LOCALAPPDATA%\CrashDumps`, at most ten are kept, and each is a small dump rather than a full copy of the memory. The feature does not support programs that do their own crash reporting.[6]

## Names in the call stack

A call stack is only a list of addresses. Turning them into function names and line numbers needs data that a release build often leaves out. Rust's documentation says that a backtrace with file names and line numbers requires debug information on most platforms.[7]

In Cargo, the setting `debug = "line-tables-only"` makes the smallest amount of data that gives file names and lines. The setting `strip` works against it. The value `true` means the same as `"symbols"`, which also removes the names of functions. The default is `"none"`.[8] A game that is built with `strip = true` therefore crashes with little more than bare addresses. A common way out is to keep an unstripped copy of every build that is given to players, stored under the identifier of the build, and to look up the addresses there. The copy must come from the same build, because the addresses move with each change.

## Godot's crash handler

Godot catches some crashes itself. In version 4.7.1 on Linux, the handler covers the signals SIGSEGV, SIGFPE and SIGILL. It exists only in the editor and in debug builds, not in a release build of a game. It prints the number of the signal, the engine version and a call stack, and it runs the tool `addr2line` to find names. For each entry it names the module, so an entry from an extension library can be told apart from the engine. If a file with the ending `.debugsymbols` lies next to the program, it reads the names from there. At the end it calls `abort`, so the exit code names signal 6 and not the first signal.[9] The option `--disable-crash-handler` turns the handler off,[10] which leaves the signal to the system or to a debugger.

The handler has a limit at the end of a run. If the engine's central object is already gone, it stops the program without a call stack.[9] A crash while the program is closing can thus leave only an exit code, and a core dump is the better source.

A panic in Rust is a different event. It is a controlled stop with a message, and it can be caught, as [[godot-rust in depth|Background/godot-rust in depth]] explains.

## Crashes that appear rarely

A crash that shows in one of six runs is hard to connect with a change. After a fix, five clean runs prove little: at that rate, five runs in a row are clean in 40 percent of all cases even without a fix. About 17 clean runs are needed before chance explains them in less than 5 percent.

Faults of timing can appear more often on a busy computer. Researchers at the Federal University of Pernambuco ran tests that fail only sometimes while other tasks competed for the processor and the memory. The average failure rate rose from 0.09 to 0.37. Their tool then found 95 percent of 40 unreliable tests from Android apps, while plain repeats found 37.5 percent.[11] Once the cause is known, a test that checks the cause directly is better than many runs. If a library must stay loaded, for example, a test can close it and then call `dlopen` with the flag `RTLD_NOLOAD`, which loads nothing and tells whether the library is still in memory.[12]

## Sanitizers

Sanitizers are additions by the compiler that check a program while it runs. The address sanitizer finds reads outside an array and the use of memory that was already freed. The thread sanitizer finds data races, where two threads use the same memory without an agreed order.[13] The Godot documentation says that an engine build with the address sanitizer runs at about half the speed, that the engine must be compiled again for it, and that the address, memory and thread sanitizers cannot be combined.[14]

Rust offers the same tools as unstable compiler options. Its documentation strongly recommends rebuilding the standard library with them, and it warns that the thread sanitizer can report races that are not there when parts of the program were built without it.[13] For an extension inside the ordinary engine, this limits its use. The logic of a game that sits in a library without the engine can be tested with it more easily.

## See also

- [[Building a Rust GDExtension in CI|Background/Building a Rust GDExtension in CI]]
- [[Automated testing of 3D games|Background/Automated testing of 3D games]]
- [[Software Vulkan drivers|Background/Software Vulkan drivers]]
- [[Deterministic replays|Background/Deterministic replays]]

## References

1. ["Exit Status"](https://www.gnu.org/software/bash/manual/html_node/Exit-Status.html). *Bash Reference Manual*. GNU Project. Retrieved December 26, 2026.
2. ["signal(7)"](https://man7.org/linux/man-pages/man7/signal.7.html). *Linux manual page*. man7.org. Retrieved December 26, 2026.
3. ["NTSTATUS Values"](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-erref/596a1078-e883-4972-9bbc-49e60bebca55). *Windows Error Codes*. Microsoft. Retrieved December 26, 2026.
4. ["Pipelines"](https://www.gnu.org/software/bash/manual/html_node/Pipelines.html). *Bash Reference Manual*. GNU Project. Retrieved December 26, 2026.
5. ["core(5)"](https://man7.org/linux/man-pages/man5/core.5.html). *Linux manual page*. man7.org. Retrieved December 26, 2026.
6. ["Collecting User-Mode Dumps"](https://learn.microsoft.com/en-us/windows/win32/wer/collecting-user-mode-dumps). *Win32 documentation*. Microsoft. Retrieved December 26, 2026.
7. ["Module backtrace"](https://doc.rust-lang.org/std/backtrace/index.html). *The Rust Standard Library*. Retrieved December 26, 2026.
8. ["Profiles"](https://doc.rust-lang.org/cargo/reference/profiles.html). *The Cargo Book*. Retrieved December 26, 2026.
9. ["crash_handler_linuxbsd.cpp"](https://github.com/godotengine/godot/blob/4.7.1-stable/platform/linuxbsd/crash_handler_linuxbsd.cpp). *Godot* source (4.7.1-stable). GitHub. Retrieved December 26, 2026.
10. ["Command line tutorial"](https://docs.godotengine.org/en/4.6/tutorials/editor/command_line_tutorial.html). *Godot Engine documentation* (4.6). Retrieved December 26, 2026.
11. Silva, Denini; Teixeira, Leopoldo; d'Amorim, Marcelo (2020). ["Shake It! Detecting Flaky Tests Caused by Concurrency with Shaker"](https://cin.ufpe.br/~damorim/publications/Silva_ETAL_ICSME20.pdf). *2020 IEEE International Conference on Software Maintenance and Evolution (ICSME)*. Copy at the Federal University of Pernambuco. Retrieved December 26, 2026.
12. ["dlopen(3)"](https://man7.org/linux/man-pages/man3/dlopen.3.html). *Linux manual page*. man7.org. Retrieved December 26, 2026.
13. ["sanitizer"](https://doc.rust-lang.org/beta/unstable-book/compiler-flags/sanitizer.html). *The Rust Unstable Book*. Retrieved December 26, 2026.
14. ["Using sanitizers"](https://docs.godotengine.org/en/latest/engine_details/development/debugging/using_sanitizers.html). *Godot Engine documentation*. Retrieved December 26, 2026.
