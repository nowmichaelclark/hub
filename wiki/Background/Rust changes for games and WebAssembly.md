# Rust changes for games and WebAssembly

---

**Rust changes for games and WebAssembly** are the changes to the Rust programming language, its compiler targets and its WebAssembly tools from 2024 to 2026 that affect games and other programs built for the browser. The Rust 2024 edition, the largest edition so far, arrived with Rust 1.85 on February 20, 2025. It makes several old patterns into errors, such as references to a `static mut` global and `extern` blocks without the `unsafe` keyword. Crates of different editions still work together, and the `cargo fix` tool migrates most code.

The [[WebAssembly|Background/WebAssembly]] targets changed in the same period. The target `wasm32-wasi` was renamed `wasm32-wasip1`, the browser target `wasm32-unknown-unknown` turned on newer WebAssembly features by default, its C calling convention was corrected to the standard one, and undefined symbols became link errors. The Rust project planned to archive the rustwasm GitHub organization, which held wasm-bindgen and wasm-pack, and as of December 2026 both tools are in a new wasm-bindgen organization. As of December 2026, the newest stable release is Rust 1.100.1, and many features that game code uses, such as let chains and async closures, are stable.

| **Rust changes for games and WebAssembly** | *As of December 2026* |
| :--- | :--- |
| **Newest stable release** | Rust 1.100.1, November 27, 2026 |
| **Newest edition** | Rust 2024, stable in Rust 1.85 (February 20, 2025) |
| **WASI target rename** | `wasm32-wasi` to `wasm32-wasip1`; old name planned to leave stable Rust in Rust 1.84 |
| **Standard C ABI on wasm32-unknown-unknown** | Rust 1.89 (August 7, 2025) |
| **Undefined symbols are link errors** | Rust 1.96 (May 28, 2026) |
| **wasm-bindgen home** | wasm-bindgen organization on GitHub |

**Contents**

- 1 Editions
- 2 The Rust 2024 edition
  - 2.1 Unsafe code
  - 2.2 Mutable statics
  - 2.3 Other language changes
  - 2.4 Cargo resolver
- 3 WebAssembly targets
  - 3.1 The WASI rename
  - 3.2 Default features
  - 3.3 The C ABI of wasm32-unknown-unknown
  - 3.4 Undefined symbols
- 4 wasm-bindgen and wasm-pack
- 5 Newly stable features
- 6 Older code that no longer compiles
- 7 See also
- 8 References

## Editions

Rust makes frequent, small releases, and an edition is its mechanism for keeping stability across them. Each edition keeps a promise of backward compatibility, and a new edition is the only point where changes that break backward compatibility can enter the language. The Rust compiler mixes libraries of different editions in one program, so a project can move to a new edition before or after its dependencies do. To migrate, a developer runs `cargo fix --edition` and then changes the edition in the project's manifest. LWN noted that the automatic migration can leave untidy code or add new `unsafe` blocks.[1]

Rust 1.85, released on February 20, 2025, made the 2024 edition stable. The same release made async closures stable.[2] According to InfoWorld, Rust 2024 is the largest edition that the language has had, and editions let changes that risk backward compatibility be opt-in.[3]

## The Rust 2024 edition

### Unsafe code

An `extern` block declares external functions that are called through the C foreign function interface.[1] From the 2024 edition, such a block must carry the `unsafe` keyword. Each item inside the block can then be marked `safe` or `unsafe`, and an item with neither mark is unsafe. A function marked `safe` can be called without an `unsafe` block.[4]

Three attributes must also be marked unsafe: `no_mangle`, `export_name` and `link_section`. They are now written in the form `#[unsafe(no_mangle)]`. This form has existed in all editions since Rust 1.82, and the 2024 edition makes it required.[5]

The functions `std::env::set_var` and `std::env::remove_var` became unsafe in the 2024 edition, because they can be unsound in a program with more than one thread. The automatic migration wraps each call in an `unsafe` block, and the developer must then check that no other thread can be running.[6] The edition also adds a warning for unsafe operations inside an `unsafe fn` that are not in their own `unsafe` block.[1]

### Mutable statics

A `static mut` is a global variable that can change. In the 2024 edition, the lint `static_mut_refs` is set to deny by default. Code that takes any reference to a `static mut`, shared or mutable, no longer compiles, including references that the code takes without the `&` sign, such as a call to a method on the static or its use in `println!`.[7]

No automatic migration exists for these references. The edition guide suggests other designs: a plain `static` with interior mutability, atomic types such as `AtomicU64`, a `Mutex` or `RwLock`, and `OnceLock` or `LazyLock` for values set up once. Code that still needs the old pattern can take a raw pointer with `&raw const` or `&raw mut` and use it in an `unsafe` block.[7]

### Other language changes

The word `gen` is reserved as a keyword for future generator blocks. Code that uses `gen` as a name must write it as `r#gen`, and the migration makes this change.[8] In the 2024 edition, a function that returns `impl Trait` captures all of its lifetime and generic parameters by default. The new `use<..>` syntax names the captured parameters exactly.[1]

The edition also changes when temporary values are dropped. Temporaries in the condition of an `if let` no longer live until the end of the `else` block, and a block now drops the temporary values of its final expression before its local variables. The traits `Future` and `IntoFuture` join the prelude, so they need no import.[1] In macros, the `expr` fragment specifier now also matches `const` and `_` expressions, and a missing fragment specifier is a hard error.[2] The 2024 edition also changes the fallback of the never type,[2] and Rust 1.100 later brought this change to the older editions.[9]

### Cargo resolver

In the 2024 edition, `edition = "2024"` in `Cargo.toml` implies `resolver = "3"`, a dependency resolver that knows about Rust versions. When a dependency has versions that need a newer Rust compiler than the project declares in its `rust-version`, the resolver prefers a version that works with the declared compiler.[10] A virtual workspace must set the `resolver` field itself, and the setting applies to the whole workspace.[11] Rust 1.84 made this resolver stable on January 9, 2025, as an opt-in for earlier editions.[10]

## WebAssembly targets

A target is the platform that the Rust compiler builds for. From 2024 to 2026, the WebAssembly targets of Rust changed in four ways: a new name for the WASI target, new default features, a new C ABI for the browser target `wasm32-unknown-unknown`, and stricter linking.

### The WASI rename

In April 2024, the Rust project announced that the target `wasm32-wasi` would become `wasm32-wasip1`. Its schedule added the new name in Rust 1.78, on May 2, 2024, began warnings for the old name in Rust 1.81, on September 5, 2024, and stopped shipping `wasm32-wasi` on stable Rust from Rust 1.84, in January 2025. The thread-enabled target `wasm32-wasi-preview1-threads` was to be renamed `wasm32-wasip1-threads` in Rust 1.78, with no period of transition.[12]

Rust 1.78 also added `wasm32-wasip2`, for WASI 0.2, as a target of tier 3.[12] It reached tier 2 in Rust 1.82, and it can be installed with `rustup target add wasm32-wasip2`. Support for WASI 0.2 in the standard library was still limited, and `std::net` came in Rust 1.83.[13]

### Default features

WebAssembly has grown through proposals that add features to its first version. Rust 1.82, released on October 17, 2024, moved to LLVM 19 and turned on two proposals by default for its WebAssembly targets: `multivalue` and `reference-types`. The change to `reference-types` alters how indirect calls are encoded, so an engine without that proposal may fail to load modules that Rust builds. The Rust project expected the effect to be small.[14] Rust 1.87 added `bulk-memory` and `nontrapping-fptoint` to the defaults of `wasm32-unknown-unknown`, together with LLVM 20.[15]

Turning these features off for the browser target needs the flag `-Ctarget-cpu=mvp` and a rebuild of the standard library with `-Zbuild-std`, which works only on nightly Rust. A flag on the project's own crate is not enough, because the prebuilt standard library already uses the features.[14] For code without the standard library, the target `wasm32v1-none` uses only the features of the W3C WebAssembly Core 1.0 standard, which adds mutable globals to the first version. It works on stable Rust and supports `core` and `alloc` but not `std`.[16]

### The C ABI of wasm32-unknown-unknown

An application binary interface (ABI) is the rule for how functions pass arguments and results. For years, `extern "C"` functions on `wasm32-unknown-unknown` did not follow the standard C ABI of WebAssembly's tool conventions. For example, a `#[repr(C)]` struct passed by value was split into separate arguments, where the standard passes it indirectly. The main known user of the old ABI was wasm-bindgen, which fixed its generated bindings in late 2023, and users of old versions of wasm-bindgen began to get a hard error in early 2025. The Rust project planned for a warning about affected code to reach stable Rust in Rust 1.87, on May 15, 2025.[17] From Rust 1.89, released on August 7, 2025, `extern "C"` functions on this target use the standard ABI.[18]

### Undefined symbols

Until 2026, Rust linked all of its WebAssembly targets with the `wasm-ld` flag `--allow-undefined`. With this flag, a function that was declared but never defined became an import of the WebAssembly module, where a native platform gives a link error. The Rust project announced in April 2026 that the flag would be removed. Code that relies on the old behavior, such as an `extern "C"` block that declares a logging function from JavaScript, can add `#[link(wasm_import_module = "env")]` to the block, which works both before and after the change.[19]

The change took effect in Rust 1.96, released on May 28, 2026. Undefined symbols are now link errors instead of WebAssembly imports, and a project can restore the old behavior with `RUSTFLAGS=-Clink-arg=--allow-undefined`.[20]

## wasm-bindgen and wasm-pack

wasm-bindgen is a Rust library and command-line tool that generates the bindings between WebAssembly modules and JavaScript.[21] wasm-pack builds Rust code into WebAssembly packages that can be published to npm, for the browser or Node.js.[22] Both lived in the rustwasm GitHub organization of the Rust and WebAssembly working group. In July 2025, Alex Crichton wrote that the working group had been archived in 2024 after about five years without activity. The post said that wasm-bindgen would get its own GitHub organization, also named wasm-bindgen, and new maintainers, and that the other repositories, such as wasm-pack, gloo, twiggy, walrus and weedle, would be archived in place or moved to their existing maintainers. The rustwasm organization was to be archived in September 2025.[23]

As of December 2026, wasm-bindgen is at `github.com/wasm-bindgen/wasm-bindgen`, and its guide is at `wasm-bindgen.github.io/wasm-bindgen`. Its libraries on crates.io need Rust 1.81 or newer, and its command-line tools need Rust 1.86. The project raised these minimum versions several times: in version 0.2.93 of August 2024 they were Rust 1.57 for the libraries and Rust 1.76 for the tools, and version 0.2.129 of September 23, 2026 set the present values.[21] wasm-pack is also in the wasm-bindgen organization, maintained by drager, with its book at `wasm-bindgen.github.io/wasm-pack/book`.[22] The wasm-bindgen guide states that the older wasm-pack installer addresses at `rustwasm.github.io/wasm-pack/installer/` are deprecated.[24]

## Newly stable features

Rust 1.82 added the syntax `&raw const` and `&raw mut`, which replaces the `addr_of!` macros, and the `unsafe(...)` form of attributes. It also made the relaxed [[SIMD|Background/SIMD on ARM and WebAssembly]] instructions of WebAssembly available in `core::arch::wasm32`, such as `f32x4_relaxed_madd`.[25] Rust 1.85 added async closures, written `async || {}`, which return futures when called, with the traits `AsyncFn`, `AsyncFnMut` and `AsyncFnOnce`.[2] An async closure is like an `async fn` that can also use values from the code around it.[3]

Rust 1.86 allowed a trait object to be upcast to a trait object of one of its supertraits. It added `get_disjoint_mut` on slices and `HashMap`, which returns mutable references to several elements at once, and it allowed `#[target_feature]` on safe functions.[26] Rust 1.88 added let chains, which join `let` patterns with `&&` in the condition of `if` and `while`, only in the 2024 edition. The same release added naked functions, marked `#[unsafe(naked)]`, and the conditions `cfg(true)` and `cfg(false)`.[27] Rust 1.89 allowed `_` as an argument to a const generic parameter, with the value inferred from its context.[18]

Rust 1.95 added the `cfg_select!` macro, which acts like a `match` on configuration options at compile time, and `if let` guards in `match` arms.[28] Rust 1.96 made new range types stable in `core::range`, and the macros `assert_matches!` and `debug_assert_matches!`.[20] Rust 1.100 made the never type `!` stable and made `Infallible` an alias for it. It also made the core of the allocator API stable, so that libraries can define custom allocators that work with some standard library types.[9] A point release, Rust 1.100.1, followed on November 27, 2026.[29]

## Older code that no longer compiles

Older Rust code for games and WebAssembly fails in a few common ways. Under the 2024 edition, references to a `static mut` are errors, an `extern` block without `unsafe` is rejected, and `#[no_mangle]` must be written `#[unsafe(no_mangle)]`.[7][4] Calls to `std::env::set_var` need an `unsafe` block, and a name `gen` must become `r#gen`.[6][8] These rules apply only when a crate moves to the 2024 edition, and crates that stay on an older edition still compile.[1]

Other failures come from the targets and do not depend on the edition. The Rust project scheduled `wasm32-wasi` to leave stable Rust in Rust 1.84, and its replacement is `wasm32-wasip1`.[12] Old versions of wasm-bindgen do not work with the standard C ABI of `wasm32-unknown-unknown`.[17] From Rust 1.96, a declared function with no definition is a link error unless it carries a `wasm_import_module` attribute.[20] Modules built with the default features of Rust 1.82 or later may also fail to load on WebAssembly engines that lack the `reference-types` proposal.[14]

## See also

- [[WebAssembly|Background/WebAssembly]]
- [[SIMD on ARM and WebAssembly|Background/SIMD on ARM and WebAssembly]]
- [[Web Audio API|Background/Web Audio API]]
- [[Android changes for game developers|Background/Android changes for game developers]]
- [[Floating-point determinism|Background/Floating-point determinism]]

## References

1. Alden, Daroc (January 24, 2025). ["The Rust 2024 Edition takes shape"](https://lwn.net/Articles/1002456/). *LWN.net*. Retrieved December 6, 2026.
2. The Rust Release Team (February 20, 2025). ["Announcing Rust 1.85.0 and Rust 2024"](https://blog.rust-lang.org/2025/02/20/Rust-1.85.0/). *Rust Blog*. Retrieved December 6, 2026.
3. Krill, Paul (February 28, 2025). ["Rust 1.85 arrives with long-awaited async closures"](https://www.infoworld.com/article/3835168/rust-1-85-arrives-with-long-awaited-async-closures.html). *InfoWorld*. Retrieved December 6, 2026.
4. ["Unsafe extern blocks"](https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-extern.html). *The Rust Edition Guide*. Retrieved December 6, 2026.
5. ["Unsafe attributes"](https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-attributes.html). *The Rust Edition Guide*. Retrieved December 6, 2026.
6. ["Unsafe functions"](https://doc.rust-lang.org/edition-guide/rust-2024/newly-unsafe-functions.html). *The Rust Edition Guide*. Retrieved December 6, 2026.
7. ["Disallow references to static mut"](https://doc.rust-lang.org/edition-guide/rust-2024/static-mut-references.html). *The Rust Edition Guide*. Retrieved December 6, 2026.
8. ["gen keyword"](https://doc.rust-lang.org/edition-guide/rust-2024/gen-keyword.html). *The Rust Edition Guide*. Retrieved December 6, 2026.
9. The Rust Release Team (November 12, 2026). ["Announcing Rust 1.100.0"](https://blog.rust-lang.org/2026/11/12/Rust-1.100.0/). *Rust Blog*. Retrieved December 6, 2026.
10. The Rust Release Team (January 9, 2025). ["Announcing Rust 1.84.0"](https://blog.rust-lang.org/2025/01/09/Rust-1.84.0/). *Rust Blog*. Retrieved December 6, 2026.
11. ["Cargo: Rust-version aware resolver"](https://doc.rust-lang.org/edition-guide/rust-2024/cargo-resolver.html). *The Rust Edition Guide*. Retrieved December 6, 2026.
12. Wuyts, Yosh (April 9, 2024). ["Changes to Rust's WASI targets"](https://blog.rust-lang.org/2024/04/09/updates-to-rusts-wasi-targets/). *Rust Blog*. Retrieved December 6, 2026.
13. Wuyts, Yosh (November 26, 2024). ["The wasm32-wasip2 Target Has Reached Tier 2 Support"](https://blog.rust-lang.org/2024/11/26/wasip2-tier-2/). *Rust Blog*. Retrieved December 6, 2026.
14. Crichton, Alex (September 24, 2024). ["WebAssembly targets: change in default target-features"](https://blog.rust-lang.org/2024/09/24/webassembly-targets-change-in-default-target-features/). *Rust Blog*. Retrieved December 6, 2026.
15. ["wasm32-unknown-unknown"](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html). *The rustc book*. Retrieved December 6, 2026.
16. ["wasm32v1-none"](https://doc.rust-lang.org/rustc/platform-support/wasm32v1-none.html). *The rustc book*. Retrieved December 6, 2026.
17. Crichton, Alex (April 4, 2025). ["C ABI Changes for wasm32-unknown-unknown"](https://blog.rust-lang.org/2025/04/04/c-abi-changes-for-wasm32-unknown-unknown/). *Rust Blog*. Retrieved December 6, 2026.
18. The Rust Release Team (August 7, 2025). ["Announcing Rust 1.89.0"](https://blog.rust-lang.org/2025/08/07/Rust-1.89.0/). *Rust Blog*. Retrieved December 6, 2026.
19. Crichton, Alex (April 4, 2026). ["Changes to WebAssembly targets and handling undefined symbols"](https://blog.rust-lang.org/2026/04/04/changes-to-webassembly-targets-and-handling-undefined-symbols/). *Rust Blog*. Retrieved December 6, 2026.
20. The Rust Release Team (May 28, 2026). ["Announcing Rust 1.96.0"](https://blog.rust-lang.org/2026/05/28/Rust-1.96.0/). *Rust Blog*. Retrieved December 6, 2026.
21. ["wasm-bindgen"](https://github.com/wasm-bindgen/wasm-bindgen). *GitHub*. Retrieved December 6, 2026.
22. ["wasm-pack"](https://github.com/wasm-bindgen/wasm-pack). *GitHub*. Retrieved December 6, 2026.
23. Crichton, Alex (July 21, 2025). ["Sunsetting the rustwasm GitHub org"](https://blog.rust-lang.org/inside-rust/2025/07/21/sunsetting-the-rustwasm-github-org/). *Inside Rust Blog*. Retrieved December 6, 2026.
24. ["The wasm-bindgen Guide"](https://wasm-bindgen.github.io/wasm-bindgen/). *wasm-bindgen*. Retrieved December 6, 2026.
25. The Rust Release Team (October 17, 2024). ["Announcing Rust 1.82.0"](https://blog.rust-lang.org/2024/10/17/Rust-1.82.0/). *Rust Blog*. Retrieved December 6, 2026.
26. The Rust Release Team (April 3, 2025). ["Announcing Rust 1.86.0"](https://blog.rust-lang.org/2025/04/03/Rust-1.86.0/). *Rust Blog*. Retrieved December 6, 2026.
27. The Rust Release Team (June 26, 2025). ["Announcing Rust 1.88.0"](https://blog.rust-lang.org/2025/06/26/Rust-1.88.0/). *Rust Blog*. Retrieved December 6, 2026.
28. The Rust Release Team (April 16, 2026). ["Announcing Rust 1.95.0"](https://blog.rust-lang.org/2026/04/16/Rust-1.95.0/). *Rust Blog*. Retrieved December 6, 2026.
29. The Rust Release Team (November 27, 2026). ["Announcing Rust 1.100.1"](https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/). *Rust Blog*. Retrieved December 6, 2026.
