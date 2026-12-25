# SIMD on ARM and WebAssembly

---

In computer architecture, **SIMD on ARM and WebAssembly** refers to two related forms of single instruction, multiple data (SIMD) processing: Neon, the Advanced SIMD extension of Arm processors, and the fixed-width 128-bit SIMD instructions of [[WebAssembly|Background/WebAssembly]]. Both treat a 128-bit register as a short vector of numbers of one type, called lanes, and apply one instruction to every lane at once. Neon is part of the Armv7-A and Armv8-A architectures. WebAssembly SIMD is a portable subset of SIMD operations that a module can use on any engine that supports it, in browsers and in other runtimes.

Programs use these instructions in two ways. A compiler can vectorize ordinary loops automatically, but it skips many loops, and it does not reorder floating-point sums unless the programmer allows results to change. A programmer can also write SIMD by hand with intrinsics, which in Rust are found in the `std::arch` module. The fixed-width WebAssembly instructions follow the same rounding rules as its scalar arithmetic, while the later relaxed SIMD extension allows results to differ between machines, which matters for programs that need [[floating-point determinism|Background/Floating-point determinism]].

**Contents**

- 1 Definition
- 2 History
- 3 Neon
- 4 WebAssembly SIMD
- 5 Automatic vectorization
- 6 SIMD in Rust
- 7 Floating-point results
- 8 Hand-written SIMD
- 9 See also
- 10 References

## Definition

Neon is Arm's advanced SIMD architecture for its Cortex-A processors. Its instructions do packed SIMD processing: a register holds a vector of elements of one data type, and an instruction applies the same operation to all of these lanes. Arm describes it as a way to speed up media and signal processing, including video coding, graphics, games, image processing, and audio and speech processing.[1] Arm's introductory guide describes Neon as the Advanced SIMD extension of the Armv8-A and Armv8-R architecture profiles, with a set of instructions of its own.[2] On its product page, Arm names both its Cortex-A and its Cortex-R series, and adds signal processing, computer vision and deep learning to the list of uses.[3]

WebAssembly SIMD is a portable subset of SIMD operations, limited to fixed-width 128-bit vectors.[4] It adds a single new value type, `v128`, which stands for 128 bits numbered from 0 to 127. An instruction reads those bits as lanes of a chosen shape: `i8x16` is sixteen 8-bit integers, `i16x8` is eight 16-bit integers, `i32x4` is four 32-bit integers, `i64x2` is two 64-bit integers, `f32x4` is four single-precision floats and `f64x2` is two double-precision floats.[5]

## History

Arm's SIMD support grew in three steps. The Armv6 SIMD extension worked on the 32-bit general-purpose registers and handled up to four 8-bit or two 16-bit operations per instruction. Armv7-A Neon added a separate bank of 32 registers of 64 bits each, with 8-bit to 64-bit integers and single-precision floats. The AArch64 state of Armv8-A widened the bank to 32 registers of 128 bits and added double-precision floats.[1]

The V8 team published its guide to WebAssembly SIMD on January 30, 2020, and updated it on November 6, 2022. By then the proposal had reached its final stage (phase 4), and the guide reported default support from Chrome 91 and Firefox 89.[4] The tracking table of the WebAssembly project lists fixed-width SIMD from Safari 16.4, Node.js 16.4 and Wasmtime 0.33, and relaxed SIMD from Chrome 114, Firefox 145 and Node.js 21.0. As of December 2026, the same table lists relaxed SIMD in Safari only behind a JavaScriptCore flag.[6]

## Neon

On Armv7-A and in the AArch32 state of Armv8-A, the 32 Neon registers of 64 bits (D0 to D31) can also be read as 16 registers of 128 bits (Q0 to Q15), each made from a pair of D registers. In the AArch64 state, the 32 Neon registers V0 to V31 are 128 bits wide, and their low 32 or 64 bits can also be named as S or D registers. Neon handles signed and unsigned integers of 8, 16, 32 and 64 bits, and an instruction can do up to sixteen 8-bit operations at once.[1] Arm's NEON Programmer's Guide of 2013, which covers only Armv7-A and Armv7-R cores, gives the same two views of the register file, as Q0 to Q15 or as D0 to D31.[7] For AArch64, Arm's introductory guide counts 32 registers of 128 bits. Each one holds sixteen 8-bit, eight 16-bit, four 32-bit or two 64-bit elements, and the number of lanes depends on the element size.[2]

Arm names several advantages of the design. Neon handles both integer and floating-point work, so it suits code from codecs to graphics. It is tightly coupled to the main processor, so a program has one instruction stream and one view of memory. Arm's guide states that the single-precision and double-precision floating-point support of AArch64 Neon is IEEE-compliant.[1] The older Armv7 version was more limited. The 2013 guide states that Armv7 Neon works on floating-point vectors only in single precision, with no double precision. It always runs in flush-to-zero mode, which replaces very small (denormal) values with zero, and so it does not fully follow IEEE 754 when inputs or results are denormal or NaN values.[7]

Neon intrinsics give C programs a function interface to these operations, and the compiler then emits the matching Neon instructions.[1] Arm's introductory guide lists four ways to use Neon: open-source libraries such as the Arm Compute Library, the automatic vectorization of the compiler, intrinsics, and assembly code written by hand.[2]

## WebAssembly SIMD

Floating-point lanes hold IEEE 754 numbers, and the floating-point operations are designed to match the scalar WebAssembly operations, including the rules for NaN values. All of them round to the nearest value, with ties going to the even value. A comparison treats a NaN lane as unequal to everything, itself included, and treats +0.0 as equal to -0.0.[5]

A WebAssembly module either contains SIMD instructions or does not, because the format has no way to test for SIMD support while a program runs. A module that uses them can only run on an engine that supports them.[8] The V8 team therefore recommends a check in JavaScript with the wasm-feature-detect library, and two builds of the module, one with SIMD and one without.[4] In the V8 guide's example, a MediaPipe hand-tracking demo ran at about 14 to 15 frames per second without SIMD and 38 to 40 with it in a test build of Chrome.[4]

The relaxed SIMD proposal adds instructions whose results may depend on the hardware. It lists three reasons: some instructions depend on hardware support, some are approximate and loosely specified in hardware, and some are slow on certain architectures. Each runtime chooses one fixed behavior for each relaxed operator.[9] Among the relaxed instructions are a multiply-add that may round once or twice, minimum and maximum operations whose results for NaN or signed zero are defined by the implementation, and a lane select and a byte swizzle with implementation-defined results for some inputs.[9]

## Automatic vectorization

Automatic vectorization is the work a compiler does to turn scalar code into SIMD code without help from the programmer. The LLVM compiler has two vectorizers, and it enables both by default. The loop vectorizer widens the instructions of a loop so that each pass handles several elements. The SLP vectorizer, named for superword-level parallelism, combines similar independent scalar operations into vector operations.[10] For WebAssembly, the V8 guide states that Clang turns on the LLVM vectorizers at the `-O2` and `-O3` levels when SIMD is enabled with `-msimd128`, and that Rust code built with the `simd128` feature is also vectorized automatically when it is optimized.[4]

The loop vectorizer handles several difficult cases. It accepts loops whose trip count is not known in advance and runs the leftover iterations as scalar code, which makes the program larger. When two arrays might overlap, it adds a check at run time and falls back to the scalar loop if they do. It flattens `if` statements in the innermost loop into a single stream of instructions, and it unrolls loops partly to keep more instructions in flight. A cost model chooses the vector width and the amount of unrolling.[10]

Many loops still cannot be vectorized, for example loops with complicated control flow, data types without vector forms, or calls to functions that have no vector version. LLVM can report the loops it skips and the reason, such as a loop that contains a `switch` statement.[10] A sum of floating-point values is a frequent case. A vector sum adds the numbers in a different order, and floating-point addition is not associative, so LLVM on most targets vectorizes such a reduction only when the programmer permits reassociation with options from the `-ffast-math` group. On AArch64 and RISC-V, LLVM can emit ordered reductions that keep the exact result, but these are usually slower.[10]

## SIMD in Rust

Rust exposes SIMD instructions as intrinsics in the `std::arch` module, with one submodule for each architecture. These intrinsics are not portable, and calling one is `unsafe` unless the caller has enabled the target features that it needs.[11] For AArch64, the module defines Neon vector types such as `float32x4_t`, a 128-bit vector of four 32-bit floats.[12] A program can enable a feature for the whole build with a compiler flag such as `-C target-feature`, or for one function with the `#[target_feature(enable = "...")]` attribute. On several architectures, among them x86 and AArch64, macros such as `is_aarch64_feature_detected!` test for a feature while the program runs.[11] Calling a function compiled for a feature that the processor lacks is undefined behavior, except where the platform documents it as safe.[13]

For WebAssembly, the `simd128` feature can be enabled with `-Ctarget-feature=+simd128` for the whole program or with the attribute on single functions. The flag does not cover the standard library unless it is rebuilt, and the standard library uses no SIMD of its own for reasons of compatibility. A program that calls the SIMD intrinsics of `std::arch::wasm32` produces SIMD instructions even without either setting.[8] The Rust Reference states that the `target_feature` attribute cannot cause undefined behavior on WebAssembly, because an engine refuses at load time a module with instructions that it does not support.[13]

Rust also has portable SIMD in `std::simd`, built around the type `Simd<T, N>`, a vector with the shape of an array of `N` values of type `T`. Unlike `std::arch`, it compiles for every target. As of December 2026, it is an experimental API available only in nightly builds of Rust.[14] Since Rust 1.98, the float types also have algebraic operators, such as `algebraic_add`, which allow the compiler to reorder and combine operations as if floats obeyed the rules of real numbers. The documentation states that this may make vectorization possible, and that the results are non-deterministic, so two calls with the same inputs can give different values.[15]

## Floating-point results

The WebAssembly SIMD floating-point operations use a single rounding mode, round to nearest with ties to even, and are designed to match the scalar operations.[5] The relaxed SIMD instructions give up this property: two calls of the same instruction with the same inputs may return different results.[9] The relaxed multiply-add shows the difference. It may round the product before the addition, or compute the whole expression at higher precision and round only once, if the hardware has a fused multiply-add instruction.[9] By contrast, Rust's scalar `mul_add` method is defined as the IEEE 754 fused multiply-add, with exactly one rounding, and its result is guaranteed not to change.[15]

Rust's floating-point operations, including those in `std::arch`, follow Rust's own rules for NaN values, and a program that changes the rounding mode or the floating-point exception settings generally has undefined behavior.[11] On `wasm32`, a NaN result carries no extra payload when every NaN input is quiet and has a payload of zeros; otherwise any payload is possible.[15] A program that uses portable SIMD can expect the same behavior on every target, but on a few older architectures, among them `armv7`, [[subnormal|Background/Real-time audio programming]] `f32` values are replaced with zero.[14]

## Hand-written SIMD

Hand-written SIMD means calling intrinsics, or writing assembly, in place of waiting for the compiler to vectorize a loop. The V8 guide states that intrinsics are available for WebAssembly in the `wasm_simd128.h` header for C and C++ and in `std::arch::wasm32` for Rust, and that SIMD code written by hand is often smaller than the code from automatic vectorization.[4] For Neon, Arm's 2013 guide calls hand-coded assembly the best approach for very high performance, but only for experienced programmers.[7] The limits of the LLVM vectorizers show where the compiler stops: loops with complex control flow, calls without vector versions, and floating-point reductions that it may not reorder without permission.[10]

The Rust documentation describes `std::arch` as a low-level layer on which stable crates can build easier abstractions. The intrinsics in it are not portable, because the set that is available depends on the architecture.[11] For WebAssembly, the choice of SIMD also affects delivery, because a module built with SIMD does not run on an engine without it.[8]

## See also

- [[Rust changes for games and WebAssembly|Background/Rust changes for games and WebAssembly]]
- [[Web Audio API|Background/Web Audio API]]
- [[Android changes for game developers|Background/Android changes for game developers]]
- [[Fast processor code in Rust|Background/Fast processor code in Rust]]

## References

1. Zhang, Yang (March 27, 2015). ["Arm Neon programming quick reference"](https://developer.arm.com/community/arm-community-blogs/b/operating-systems-blog/posts/arm-neon-programming-quick-reference). *Arm Community*. Retrieved December 19, 2026.
2. ["Learn the architecture - Introducing Neon"](https://documentation-service.arm.com/static/65608ec3ee7b9d0d88eb8264). *Arm Developer*. January 1, 2020. Retrieved December 19, 2026.
3. ["Neon"](https://www.arm.com/technologies/neon). *Arm*. Retrieved December 19, 2026.
4. Gandluri, Deepti; Lively, Thomas; Stepanyan, Ingvar (January 30, 2020). ["Fast, parallel applications with WebAssembly SIMD"](https://v8.dev/features/simd). *V8*. Retrieved December 6, 2026.
5. ["WebAssembly 128-bit packed SIMD Extension"](https://github.com/WebAssembly/simd/blob/main/proposals/simd/SIMD.md). *WebAssembly Community Group*. Retrieved December 6, 2026.
6. ["features.json"](https://github.com/WebAssembly/website/blob/main/features.json). *WebAssembly website*. Retrieved December 6, 2026.
7. ["NEON Programmer's Guide, Version 1.0"](https://documentation-service.arm.com/static/63299276e68c6809a6b41308). *Arm Developer*. June 28, 2013. Retrieved December 19, 2026.
8. ["Module wasm32"](https://doc.rust-lang.org/core/arch/wasm32/index.html). *The Rust core library*. Retrieved December 6, 2026.
9. ["Relaxed SIMD proposal"](https://github.com/WebAssembly/relaxed-simd/blob/main/proposals/relaxed-simd/Overview.md). *WebAssembly Community Group*. Retrieved December 6, 2026.
10. ["Auto-Vectorization in LLVM"](https://llvm.org/docs/Vectorizers.html). *LLVM documentation*. Retrieved December 6, 2026.
11. ["Module arch"](https://doc.rust-lang.org/std/arch/index.html). *The Rust standard library*. Retrieved December 6, 2026.
12. ["Module aarch64"](https://doc.rust-lang.org/core/arch/aarch64/index.html). *The Rust core library*. Retrieved December 6, 2026.
13. ["Code generation"](https://doc.rust-lang.org/reference/attributes/codegen.html). *The Rust Reference*. Retrieved December 6, 2026.
14. ["Module simd"](https://doc.rust-lang.org/std/simd/index.html). *The Rust standard library*. Retrieved December 6, 2026.
15. ["Primitive type f32"](https://doc.rust-lang.org/std/primitive.f32.html). *The Rust standard library*. Retrieved December 6, 2026.
