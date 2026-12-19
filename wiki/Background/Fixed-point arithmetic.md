# Fixed-point arithmetic

---

In computing, **fixed-point arithmetic** is a way to store and compute numbers with a fractional part by using plain integers and an agreed position for the binary point. The program treats a set number of the low bits as the fraction, so an integer register can hold values such as 0.75 or 3.5. Unlike floating point, the position of the point never moves, which gives a fixed range and a fixed step between neighboring values.

The common notation is the Q format, which names how many bits sit before and after the point. Addition works as ordinary integer addition, while multiplication and division need a shift to bring the result back to the agreed format. When a result is too large for its format, the hardware either wraps around to the opposite sign or saturates at the largest value. The game Doom stored its numbers in fixed point, games for the Game Boy Advance and the original PlayStation use it because neither console has a floating-point unit, Sony's PlayStation libraries express scales and matrices in it, and game servers use it because the same integer operations give the same results on every machine.

| | |
|---|---|
| **Field** | Computer arithmetic |
| **Storage** | Ordinary signed or unsigned integers |
| **Notation** | Qn.m, with n integer bits and m fractional bits |
| **Step size** | 2^-m for m fractional bits |
| **Overflow** | Wraparound or saturation |
| **Uses** | Digital signal processing, games on hardware without a floating-point unit, deterministic game logic |

**Contents**

- 1 Definition
- 2 Q format
- 3 Operations
  - 3.1 Addition and subtraction
  - 3.2 Multiplication and division
  - 3.3 Overflow and saturation
- 4 Use in games
  - 4.1 Doom
  - 4.2 Game Boy Advance
  - 4.3 PlayStation
  - 4.4 Determinism
- 5 Software libraries
- 6 See also
- 7 References

## Definition

A fixed-point number is an integer whose bits carry fixed weights, with some of those weights below one. In Microchip's description of fractional formats, the same 16-bit two's complement pattern that means 24576 as an integer means 0.75 when the bits after the sign bit are given the weights 2^-1, 2^-2 and so on. An integer format has a resolution of one, while a fractional format has a resolution equal to the weight of its lowest bit.[1]

Two's complement is the usual way to store the sign. Julius O. Smith III of Stanford University describes it as the format in which a number is negated by inverting all its bits and adding one. With three bits, the patterns 000 to 011 stand for 0 to 3 and the patterns 100 to 111 stand for -4 to -1.[2]

## Q format

The Q format names a fixed-point layout by its bit counts. In the notation `Qn.m`, the letter `n` is the number of integer bits and `m` is the number of fractional bits, and a sign bit comes before them, so the word holds `n + m + 1` bits. The step between neighboring values is `2^-m`.[1]

The 16-bit format Q15, also written 1.15, has a sign bit and 15 fractional bits. Its point sits just after the sign bit, so it covers values from -1.0 to about 0.99997, in steps of about 0.0000305. A 32-bit format with 15 integer bits and 16 fractional bits covers about -32768 to 32767.99998, in steps of `2^-16`.[1] Game code often names such a layout by its two bit counts instead, as in "16.16" for a 32-bit word with 16 bits on each side of the point.[3][4]

## Operations

### Addition and subtraction

Two fixed-point numbers in the same format add and subtract as plain integers, because their bits have the same weights. Smith notes that two's complement addition stays correct even when a partial sum overflows, as long as the final sum lies within the range of the format. In his three-bit example, 3 + 1 wraps to -4, and adding -1 to that result returns 3.[2]

### Multiplication and division

A product has more fractional bits than either factor. Steve Arar of All About Circuits shows that multiplying a number with `m1` fractional bits by one with `m2` fractional bits gives a product with `m1 + m2` fractional bits. The raw bit patterns are multiplied as integers, and the point is then placed that many bits from the right. To avoid overflow, the product needs as many bits as the two factors together.[5]

A program that keeps one format throughout must shift the wide product back. The Doom source code released by id Software stores numbers in a 32-bit integer type with 16 fractional bits and defines one unit as `1 << 16`, which is 65536.[3] In the version of its fixed-point file kept in the 9front operating system, the multiply function forms a 64-bit product of the two inputs and shifts it right by 16 bits. The divide function shifts the dividend left by 16 bits before dividing. It first tests whether the quotient would be too large, and in that case returns the largest positive or negative value, depending on the signs of the inputs.[6]

### Overflow and saturation

When a result does not fit its format, two behaviors are common. Plain two's complement arithmetic wraps around, so a sum just above the largest positive value becomes a large negative value.[2] Smith writes that general-purpose computers often treat overflow as an exception, and that handling it in software slows processing a great deal. Digital signal processing chips instead saturate: they replace an overflowing result with the largest positive or negative value and may set a flag that the program can read and clear.[2]

Saturation matters most in audio and signal code. Arm's guide to its CMSIS-DSP library warns that a Q15 signal can saturate and suggests checking intermediate values for saturation. The same guide moves an energy calculation from Q15 to Q31, because many small values would round to zero in Q15.[7]

## Use in games

### Doom

The source code of Doom, a game by id Software, defines the type `fixed_t` as a 32-bit integer in a 16.16 layout, with `FRACBITS` set to 16 and `FRACUNIT` set to 65536. The header declares the two functions `FixedMul` and `FixedDiv` for multiplication and division.[3] The released files carry an id Software copyright notice for 1993 to 1996 and the DOOM Source Code License.[3][6]

### Game Boy Advance

The Game Boy Advance uses an ARM7TDMI processor, which has no floating-point unit. Floating-point numbers on it are emulated in software, so fixed point is the usual choice for game logic, camera transforms and values written to hardware registers. The documentation of stdgba, a C++ standard library for the console, lists several layouts in use: 8.8 for small ranges, 16.16 for precise world positions, 24.8 as a common choice in the style of the tonclib library, and 12.4 for small ranges with a step of one sixteenth.[8]

### PlayStation

Sony's original PlayStation drew its 3D graphics with help from a transformation coprocessor that, according to *Microprocessor Report* in 1994, had its own multiply-accumulate hardware beside the console's 34 MHz R3000 processor.[9] Maya Posch of Hackaday writes that the console had no floating-point unit, and that a Geometry Transformation Engine (GTE) inside the main processor did the transformation math with integers instead of floating-point values.[10] Sony's 1997 library reference for the Net Yaroze, its hobbyist development kit for the console, shows fixed point throughout the graphics libraries. Scale factors and ambient light are given in units of 4096, which the reference calls equivalent to a fixed-point value of 1.0, and a constant named `ONE` is defined as 4096. Sprite and view rotations use an integer in which 4096 stands for one degree, and the reference lists the elements of transformation matrices in the format it writes as (1,3,12). The same reference says that a program must load the light matrix into the GTE before it calculates light sources.[11]

### Determinism

Fixed point is also used to make a simulation give the same results on every machine, a goal described in the article on [[floating-point determinism|Background/Floating-point determinism]]. The documentation of Metaplay, a game server framework, says that its fixed-point types give identical results on client and server, while floating-point results can differ slightly between processors and compilers. It warns that a value converted from a double-precision float loses this guarantee. Metaplay offers a 16.16 type stored in a 32-bit integer and a 32.32 type stored in a 64-bit integer, with functions such as square root, sine, logarithm and power in three versions that trade precision for speed.[4]

## Software libraries

Many languages have libraries for fixed-point types. The Rust crate `fixed`, version 1.31, provides signed and unsigned binary fixed-point types from 8 to 128 bits wide. A type such as `FixedI32<U12>`, also named `I20F12`, has 12 fractional bits and 20 integer bits. The crate stores binary fractions only, so a decimal value such as 0.001 cannot be held exactly.[12]

The same crate leaves the overflow behavior to the programmer through wrapper types. Its `Wrapping` type wraps on overflow, its `Saturating` type saturates, and its `Strict` type panics on overflow even in a build without debug checks. It also offers checked conversions that report a value out of range.[12]

## See also

- [[Seeded randomness|Background/Seeded randomness]]
- [[SIMD on ARM and WebAssembly|Background/SIMD on ARM and WebAssembly]]
- [[Dynamics processing|Background/Dynamics processing]]

## References

1. ["Overview of Fixed-Point Data Formats"](https://onlinedocs.microchip.com/pr/GUID-70ACD6B0-A33F-4653-B192-8465EAD1FD98-en-US-7/GUID-F570D80C-0827-4207-B3E8-4D5A6720124B.html). *Microchip Online Docs*. Retrieved December 13, 2026.
2. Smith, Julius O. III (2007). ["Two's Complement Fixed-Point Format"](https://ccrma.stanford.edu/~jos/log/Two_s_Complement_Fixed_Point_Format.html). *Mathematics of the Discrete Fourier Transform (DFT), with Audio Applications*, second edition. W3K Publishing. Retrieved December 13, 2026.
3. id Software. ["m_fixed.h"](https://git.9front.org/plan9front/9front/dacb1c9471af951b1a582c265c7bd8c1ae88866f/sys/src/games/doom/m_fixed.h/f.html). *9front git*. Retrieved December 13, 2026.
4. ["Fixed-Point Math"](https://docs.metaplay.io/game-logic/utilities/fixed-point-math). *Metaplay Docs*. Retrieved December 13, 2026.
5. Arar, Steve (December 15, 2017). ["Multiplication Examples Using the Fixed-Point Representation"](https://www.allaboutcircuits.com/technical-articles/multiplication-examples-using-the-fixed-point-representation/). *All About Circuits*. Retrieved December 13, 2026.
6. id Software. ["m_fixed.c"](https://git.9front.org/plan9front/9front/ee1040d8e9e9dbd905a7b604a683a25d3e8bf2ba/sys/src/games/doom/m_fixed.c/f.html). *9front git*. Retrieved December 13, 2026.
7. ["Write the CMSIS-DSP Q15 implementation"](https://learn.arm.com/learning-paths/embedded-and-microcontrollers/cmsisdsp-dev-with-python/how-to-6/). *Arm Learning Paths*. Retrieved December 13, 2026.
8. ["Fixed-Point Math"](https://felixjones.github.io/stdgba/concepts/fixed-point.html). *stdgba*. Retrieved December 13, 2026.
9. Gwennap, Linley (July 11, 1994). ["LSI Builds Custom CPU for Sony PlayStation"](https://www.cecs.uci.edu/~papers/mpr/MPR/ARTICLES/080902.pdf) (PDF). *Microprocessor Report*. 8 (9). MicroDesign Resources. Retrieved December 15, 2026.
10. Posch, Maya (February 6, 2026). ["Why PlayStation Graphics Wobble, Flicker And Twitch"](https://hackaday.com/2026/02/06/why-playstation-graphics-wobble-flicker-and-twitch). *Hackaday*. Retrieved December 19, 2026.
11. *Net Yaroze Library Reference*. Sony Computer Entertainment. February 1997. [Online](https://archive.org/stream/net-yaroze-documents/030-1997-libraryref_djvu.txt). Retrieved December 15, 2026.
12. ["Crate fixed"](https://docs.rs/fixed/1.31.0). *docs.rs*. Retrieved December 13, 2026.
