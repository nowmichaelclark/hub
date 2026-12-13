# Data-oriented design

---

In software engineering, **data-oriented design** is an approach that designs a program around the data it reads and writes and the steps that transform that data, rather than around objects that model the problem. Its supporters treat the shape, amount and access pattern of the data, and the hardware that will process it, as the main inputs to a design. The approach is most associated with console and PC game development, where Mike Acton presented it in a keynote at the CppCon conference in 2014.

Much of its practical advice concerns memory. Processors have become much faster than main memory, so a program that touches data scattered across memory spends much of its time waiting. Data-oriented code keeps the data that a loop needs close together, for example by storing each field in its own array instead of storing whole records side by side, and by moving rarely used fields out of the records that a loop reads often. Writers on the approach also note costs: fewer abstractions, code that is harder to change when the data changes, and data that is harder to inspect in a debugger.

**Contents**

- 1 Definition
- 2 History
- 3 Principles
- 4 Memory layout
  - 4.1 Caches and cache lines
  - 4.2 Arrays of structures and structures of arrays
  - 4.3 Hot and cold data
- 5 Use on phones
- 6 Criticism and limits
- 7 See also
- 8 References

## Definition

Richard Fabian defines data-oriented design in his 2018 book of that name as the practice of designing software by writing transformations for well-formed data. In his account, the target hardware and the transforms that will run on the data decide what counts as well formed. He describes the data in terms of its type, frequency, quantity, shape and probability, and he writes that the data is not the problem domain: meaning is attached to the data only where a step needs it.[1]

Fabian sets the approach against object-oriented design, which he describes as centered on the definition of the problem. In his view, designs heavy with abstraction act as if the computer and its data did not exist, and they tie data to the context in which it was first used. He also warns against the common belief that data-oriented design is only about avoiding cache misses, since good cache behavior is one result among several.[1]

## History

Fabian writes that people worked in this way for decades before the approach had a name, and that Noel Llopis named it in an article in September 2009. He links the timing to hardware that was ready for a change, and to a view that the usual way of writing games wasted the speed of the machines.[1]

Mike Acton gave the talk "Data-Oriented Design and C++" at CppCon 2014. Its abstract opens with the claim that transforming data is the only purpose of any program. The talk presents common C++ habits that work against that goal, in the setting of console game development, and limits of C++ compilers that affect how the language can be used to transform data.[2] Lucian Radu Teodorescu, writing in the ACCU journal *Overload* in 2022, called the talk one of the most outstanding C++ talks of the previous decade, and noted that it spread the belief that the approach is chiefly about optimization.[3]

## Principles

Teodorescu summarizes the principles from Acton's talk. Every program, and every part of a program, exists to turn data from one form into another. A programmer who does not understand the data does not understand the problem, and code is secondary to the data it transforms. Understanding the hardware is needed to reason about the cost of a solution.[3]

The same article draws design advice from these principles. Data that is used together belongs together, and data that is not used together belongs apart. A module can be treated as one large function from input data to output data, and the data needed for debugging, maintenance and operation is part of the problem too.[3] Fabian adds the advice to know both the data and the target hardware, including the smallest unit of memory the platform reads and its limits of bandwidth and latency.[1]

## Memory layout

### Caches and cache lines

Robert Nystrom explains the memory problem in the "Data Locality" chapter of his book *Game Programming Patterns*. Processor speed has grown far faster than the speed of main memory, so a read from memory can take hundreds of cycles while the processor stalls. A cache, a small fast memory close to the processor, holds recently used data. Memory moves into the cache in blocks called cache lines, which he gives as usually 64 to 128 bytes. Data used next to data already in the cache is cheap, while a read from elsewhere causes a cache miss.[4]

Following pointers from object to object is slow for this reason. Nystrom calls it pointer chasing: each step can land on memory that is not in the cache. In his test, updating game components stored directly in flat arrays was about fifty times faster than reaching the same components through pointers.[4]

### Arrays of structures and structures of arrays

An array of structures (AoS) stores whole records one after another, so all fields of one record sit together. A structure of arrays (SoA) gives each field its own array. Amanda K. Sharp of Intel explains that a loop over one field of many records needs scattered loads ("gathers") with an array of structures, which wastes vector width, bandwidth and time. With a structure of arrays, the same loop reads one continuous run of memory, which a compiler can turn into SIMD vector loads.[5]

The structure of arrays has its own costs. When a loop reads several fields of one record, it touches several arrays far apart in memory, which lowers locality. Changing the layout must be done wherever the data is used, and Sharp calls the work non-trivial for real programs. A hybrid, the array of structures of arrays (AoSoA), groups records into small blocks, each holding short arrays per field, to keep locality between blocks and continuous access within them.[5]

### Hot and cold data

Fields that a program reads often are called hot, and fields it reads rarely are called cold. Trishul Chilimbi, Bob Davidson and James Larus described splitting a structure into a hot part and a cold part at the PLDI conference in 1999. The hot fields stay in the original object, so more objects fit in each cache block, while the cold fields move to a separate object reached through a reference. They chose the fields by profiling how often each one was used.[6]

In five Java benchmarks, the authors report that splitting lowered level 2 cache miss rates by a further 10 to 27 percent and run times by a further 6 to 18 percent, beyond an earlier technique that placed related objects together. For large C structures, they built a tool that suggests a field order that places fields used close together in time in the same cache block. Reordering the fields of five structures in Microsoft SQL Server 7.0 improved its performance by 2 to 3 percent.[6] Nystrom gives the same idea for game code: keep the fields that the update loop needs in the main structure and move the rest elsewhere.[4]

## Use on phones

In 2015, Shanee Nishry, a game developer advocate at Google, published a benchmark on the Android Developers Blog. A loop that read every 16th byte of an array ran about five times slower than a loop that read each byte in turn, and sometimes up to seven times slower. The results were similar on two computers and on the Nexus 5 and Nexus 6 phones. Nishry gives the Nexus 5's Krait 400 processor a 4 KB level 0 data cache with 64-byte lines.[7]

In the same post, Nishry recommends structures of arrays and memory set aside in advance for the expected data. In the post's physics example, each object in an array of structures used 24 bytes of a 64-byte line, so the loop missed the cache on nearly every object. The structure of arrays version had two misses and then ran about five more iterations before the next two. Nishry adds that the layout also makes multithreading easier, and suggests measuring with profilers such as Arm Streamline.[7]

## Criticism and limits

Teodorescu lists several costs of a strict data-oriented style. When the data changes, the code that transforms it may need new paths, though stable data keeps changes small. Debugging with breakpoints is harder, because the programmer must look at large amounts of data over time. Tests must change when the data changes, although pure functions are easier to test.[3]

Reuse is limited as well. Teodorescu writes that Acton's approach mostly resists reusable libraries, because different problems need different data, and Fabian argues that data-oriented design cannot be packaged as a generic library.[3][1] Nystrom notes that designing for locality means giving up some abstractions, such as interfaces reached through pointers and virtual calls.[4] Teodorescu holds that the approach need not be used everywhere, and that a program can mix data-oriented and other code.[3]

## See also

- [[SIMD on ARM and WebAssembly|Background/SIMD on ARM and WebAssembly]]
- [[Caches on budget ARM chips|Background/Caches on budget ARM chips]]
- [[Real-time audio programming|Background/Real-time audio programming]]
- [[Voice budget|Background/Voice budget]]

## References

1. Fabian, Richard (2018). ["Data-Oriented Design"](https://dataorienteddesign.com/dodbook/node2.html). *Data-Oriented Design*. Retrieved December 13, 2026.
2. ["CppCon 2014 Data-Oriented Design and C++--Mike Acton"](https://isocpp.org/blog/2015/01/cppcon-2014-data-oriented-design-and-c-mike-acton). *Standard C++*. Retrieved December 13, 2026.
3. Teodorescu, Lucian Radu (February 2022). ["Revisiting Data-Oriented Design"](https://accu.org/journals/overload/30/167/teodorescu). *Overload*. 30 (167): 4-8. Retrieved December 13, 2026.
4. Nystrom, Robert. ["Data Locality"](https://gameprogrammingpatterns.com/data-locality.html). *Game Programming Patterns*. Retrieved December 13, 2026.
5. Sharp, Amanda K (March 26, 2019). ["Memory Layout Transformations"](https://www.intel.com/content/www/us/en/developer/articles/technical/memory-layout-transformations.html). *Intel*. Retrieved December 13, 2026.
6. Chilimbi, Trishul M.; Davidson, Bob; Larus, James R. (May 1999). ["Cache-Conscious Structure Definition"](https://ftp1.cs.wisc.edu/wwt/pldi99_cache_def.pdf). *Proceedings of the ACM SIGPLAN '99 Conference on Programming Language Design and Implementation*. Retrieved December 13, 2026.
7. Nishry, Shanee (July 2, 2015). ["Game Performance: Data-Oriented Programming"](https://android-developers.googleblog.com/2015/07/game-performance-data-oriented.html). *Android Developers Blog*. Retrieved December 13, 2026.
