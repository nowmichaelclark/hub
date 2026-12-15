# Caches on budget ARM chips

---

In computer architecture, the **caches of budget ARM chips** are the small, fast memories between the processor cores and main memory in low-cost phones and boards, which commonly use small in-order cores such as Arm's Cortex-A53. A cache keeps recently used data close to the core in blocks called cache lines, so a program that uses data stored close together runs much faster than one that jumps around memory. The gap between core speed and memory speed makes this matter on every modern processor.

On a small in-order core the gap shows more plainly. The Cortex-A53 runs instructions in program order and stops when an instruction needs data that is still on its way from a lower level of memory. On one tested chip, it also sits behind a small level 2 cache and a narrow memory bus. Hardware prefetchers fetch data ahead of time for regular access patterns, but they cannot predict the scattered reads of linked lists and other pointer-based structures, which is why such code runs slowly on these chips.

| | |
|---|---|
| **Example core** | Arm Cortex-A53 |
| **Pipeline** | Eight stages, in order, dual issue |
| **L1 caches** | 32 KB instruction and 32 KB data per core in common designs |
| **Cache line** | 64 bytes, the usual size in Drepper's 2007 account |
| **Weak case** | Pointer chasing, such as walking a linked list |

**Contents**

- 1 Caches and cache lines
- 2 The Cortex-A53
- 3 The Cortex-A55
- 4 In-order cores and cache misses
- 5 Memory bandwidth
- 6 Prefetching
- 7 Linked lists and pointer-heavy code
- 8 See also
- 9 References

## Caches and cache lines

Ulrich Drepper explains in his 2007 series "What every programmer should know about memory" that processors have become much faster than main memory, and that they must wait for memory even with caches. A cache stores data in lines of several neighboring words rather than in single words. Early caches used lines of 32 bytes, and Drepper gives 64 bytes as the usual size. Loading a whole line pays off because programs tend to use data near the data they just used, and to reuse data soon after first using it.[1]

The cost of a miss is large. Drepper quotes Intel's figures for the Pentium M: about 3 cycles to read the level 1 data cache, about 14 cycles for the level 2 cache, and about 240 cycles for main memory. Caches are also divided into sets, and each address can live only in a few places within its set; Drepper notes that level 2 caches use up to 16 ways or more.[1]

## The Cortex-A53

Arm introduced the Cortex-A53 in October 2012 for low-cost smartphones, among other uses. Brian Jeff of Arm describes it as a simple core with an eight-stage pipeline that runs instructions in order. It can pair with a faster core such as the Cortex-A57 in a big.LITTLE system, in which a cluster of small cores and a cluster of large ones share memory through a coherent interconnect.[2] Texas Instruments' documentation for one chip that uses it lists a pipeline that can issue most instructions two at a time, and 32 KB each of level 1 instruction and data cache per core.[3]

Chester Lam of the hardware site Chips and Cheese measured the Cortex-A53 in the Amlogic S922X chip in 2023. On that chip, the cores share a 256 KB level 2 cache and there is no level 3 cache. A load that hits the level 1 data cache is ready after 3 cycles, a level 2 hit takes about 17 cycles, and a read from main memory takes more than 129 nanoseconds. Lam calls the 256 KB level 2 cache far too small to be the last level of cache.[4]

## The Cortex-A55

Arm's successor for budget designs, the Cortex-A55, changes the cache layout. Govind Wathan of Arm wrote in 2017 that each Cortex-A55 core can have a private level 2 cache configured from 64 KB to 256 KB, and that a level 3 cache, part of the DynamIQ Shared Unit, is shared by the cores in a cluster and can range from none at all to 4 MB. He gave the time to reach the level 2 cache as more than 50% shorter than on the Cortex-A53, and the memory performance as up to twice that of the Cortex-A53 at the same clock speed and manufacturing process.[7] Since chip makers choose these sizes, two phones that both use Cortex-A55 cores can have quite different caches. Lam's measurements in this article come from one chip with Cortex-A53 cores.

## In-order cores and cache misses

Lam found that the Cortex-A53 can keep only a few loads outstanding: it stalls as soon as an instruction uses the result of a load that missed the cache, and execution stops until the data arrives from a lower level. In the 7-Zip compression benchmark, he reports that the core spent a large share of its cycles waiting on a pending load miss.[4]

Lam compares its level 1 miss rate, five to ten misses per thousand instructions, with figures that would be ordinary on a larger AMD Zen 2 core. The difference is that Zen 2 has larger and faster level 2 and level 3 caches behind its level 1 cache, while the Cortex-A53 on the S922X goes from a small level 2 cache straight to slow memory.[4]

## Memory bandwidth

The narrow memory systems of cheap chips also limit how fast data can stream in. On the S922X board that Lam tested, a 32-bit DDR4 memory setup gave about 8.3 GB/s for writes, and reads reached a little more than half of that. A single Cortex-A53 core read from its level 2 cache at just under 5 bytes per cycle. The four larger Cortex-A73 cores on the same chip read memory at about 8 GB/s, which Lam takes to mean that the memory setup, not the cores, sets the limit.[4]

## Prefetching

A prefetcher loads cache lines before the program asks for them. Drepper describes hardware prefetchers that start after they see a pattern in cache misses, such as neighboring lines or lines a fixed distance apart, and that need at least two misses before they begin so that random reads do not waste bandwidth. Hardware prefetching cannot cross the boundary of a memory page, so a program takes a miss at each new page.[5]

Programs can also ask for data early with software prefetch instructions. Drepper warns that needless prefetches push useful data out of the cache and use up memory bandwidth, and he advises checking the processor's performance counters to see whether a prefetch helps.[5] Lam's measurements of the Cortex-A53 describe only a basic prefetcher for instructions, which does not follow the branch predictor and loses track when the program branches far.[4]

## Linked lists and pointer-heavy code

Structures built from pointers, such as linked lists and trees of separately allocated nodes, spread their data across memory. Drepper writes that prefetch units do not recognize access patterns that are not linear, and walking a linked list in random order is such a pattern. In his test, prefetching by hand about five list elements ahead gave a gain of up to about 8 percent once the list no longer fit in the last level of cache.[5]

Robert Nystrom calls this pattern pointer chasing in his book *Game Programming Patterns*: each step can land on memory that is not in the cache. In his test, game components kept in flat arrays updated about fifty times faster than the same components reached through pointers.[6] On a core that stops at each miss and has a small level 2 cache, each such step can cost a full trip to main memory.[4] The article [[Data-oriented design|Background/Data-oriented design]] covers the layouts that games use to avoid it.

## See also

- [[SIMD on ARM and WebAssembly|Background/SIMD on ARM and WebAssembly]]
- [[Memory allocation for games|Background/Memory allocation for games]]
- [[Android changes for game developers|Background/Android changes for game developers]]

## References

1. Drepper, Ulrich (October 1, 2007). ["Memory part 2: CPU caches"](https://lwn.net/Articles/252125/). *LWN.net*. Retrieved December 13, 2026.
2. Jeff, Brian (October 28, 2013). ["The Top 5 Things to Know about Cortex-A53"](https://developer.arm.com/community/arm-community-blogs/b/architectures-and-processors-blog/posts/the-top-5-things-to-know-about-cortex-a53). *Arm Community*. Retrieved December 13, 2026.
3. ["The integrated 64-bit Arm Cortex-A53"](https://www.ti.com/document-viewer/lit/html/SPRUJB3/GUID-C3991D82-7021-4B80-89A0-8271E91F1BB1). *Texas Instruments*. Retrieved December 13, 2026.
4. Lam, Chester (May 28, 2023). ["ARM's Cortex A53: Tiny But Important"](https://chipsandcheese.com/p/arms-cortex-a53-tiny-but-important). *Chips and Cheese*. Retrieved December 13, 2026.
5. Drepper, Ulrich (October 23, 2007). ["Memory part 5: What programmers can do"](https://lwn.net/Articles/254983/). *LWN.net*. Retrieved December 13, 2026.
6. Nystrom, Robert. ["Data Locality"](https://gameprogrammingpatterns.com/data-locality.html). *Game Programming Patterns*. Retrieved December 13, 2026.
7. Wathan, Govind (May 29, 2017). ["Arm Cortex-A55: Efficient performance from edge to cloud"](https://developer.arm.com/community/arm-community-blogs/b/architectures-and-processors-blog/posts/arm-cortex-a55-efficient-performance-from-edge-to-cloud). *Arm Community*. Retrieved December 15, 2026.
