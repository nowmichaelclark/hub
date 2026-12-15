# Non-cryptographic hashing

---

In computer science, a **non-cryptographic hash function** turns data of any length into a number of fixed size, such as 32 or 64 bits, and is built for speed and an even spread of results rather than for security. Hash tables, file fingerprints, symbol tables and other lookups use such functions, and counter-based random number generators compute each number from a counter and a key in a similar stateless way. The best-known families include FNV, MurmurHash and xxHash.

Quality is judged by how evenly the outputs spread and by the avalanche property, in which a change to one input bit changes about half of the output bits. Test suites such as SMHasher check these properties. Because these functions do not resist deliberate attack, an attacker who knows the function can make many inputs collide and slow a hash table down, which is why some languages use a keyed, randomly seeded hash for their standard tables. Some functions promise the same results on every platform and in every release, and others, such as the default hasher of Rust, do not.

**Contents**

- 1 Definition
- 2 History
- 3 Hash quality
- 4 Common functions
  - 4.1 FNV
  - 4.2 MurmurHash
  - 4.3 xxHash
- 5 Applications
  - 5.1 Hash tables and collision attacks
  - 5.2 Stable identifiers
  - 5.3 Hashing in place of random number streams
- 6 References

## Definition

A hash function reads its input piece by piece and mixes each piece into a running value, which becomes the result at the end. A non-cryptographic hash makes no promise that a collision, two inputs with the same result, is hard to find on purpose. The FNV specification states that FNV is not suited to uses that need resistance to collisions or to finding an input from its result.[1] The xxHash documentation makes the same point about xxHash, which it describes as a fast function that is not cryptographic.[2]

## History

The FNV hash began in 1991, in reviewer comments that Glenn Fowler and Phong Vo sent to the IEEE POSIX P1003.2 committee. Landon Curt Noll proposed an improvement in a later ballot round, and the function took its name from the three surnames in alphabetical order.[1] The function was later written up as an Internet-Draft, and in February 2026 it was published as RFC 9923, an Informational document from the Independent Submission stream that is not an Internet Standard.[1] MurmurHash went through several versions, and its third version, MurmurHash3, ships with the SMHasher test suite.[3] xxHash added its XXH3 and XXH128 variants in version 0.8.0.[2]

## Hash quality

The avalanche idea comes from the design of block ciphers. In 1985, A. F. Webster and S. E. Tavares defined the strict avalanche criterion: when any one input bit is flipped, each output bit should change with a probability of one half.[4] A non-cryptographic hash that meets this property spreads similar inputs, such as names that differ in one letter, across the whole range of results.

SMHasher tests non-cryptographic hash functions for the spread of their results, for collisions and for speed.[3] The xxHash documentation says that all xxHash variants pass Austin Appleby's SMHasher suite, which it treats as a baseline of statistical quality.[2] The FNV specification lists weaknesses of FNV itself: a zero state that is hard to leave, weak mixing in the low bits, and a low cost to compute on ordinary processors.[1]

## Common functions

### FNV

FNV keeps a running value that starts at a fixed number called the offset basis. For each byte of input, FNV-1a first combines the byte into the value with an exclusive or (XOR), then multiplies the value by a fixed prime, keeping only the low bits. FNV-1 does the same two steps in the other order, and the specification suggests FNV-1a for general use because it spreads small inputs better.[1] The 32-bit version starts at 2,166,136,261 and multiplies by 16,777,619, and the 64-bit version starts at 14,695,981,039,346,656,037 and multiplies by 1,099,511,628,211.[1]

For a result smaller than a standard size, the specification has the program fold the hash: it XORs the high bits into the low bits and keeps the low bits. It recommends folding for hashes under 32 bits, and also as a way around the weak low bits.[1] The Internet-Draft lists uses that include DNS servers, database indexes, search engines, spam filters, a spell checker, file fingerprints and the hash map of Microsoft's Visual C++.[5]

### MurmurHash

MurmurHash3 has variants that give 32-bit and 128-bit results and run efficiently on both x86 and x64 processors. Its author placed all versions of MurmurHash in the public domain.[3]

### xxHash

xxHash has four variants. XXH32 gives a 32-bit result with 32-bit arithmetic, XXH64 gives a 64-bit result with 64-bit arithmetic, and XXH3 gives a 64-bit or 128-bit result with vector arithmetic, where XXH128 is its 128-bit form.[2] The project recommends XXH3's 64-bit form as the default for new programs. In its own benchmark on an Intel i7-9700K, XXH3 with AVX2 instructions ran at 59.4 GB/s and XXH64 at 19.4 GB/s, against 28.0 GB/s for a plain memory copy from RAM.[2] The library is under the BSD 2-Clause License.[2]

## Applications

### Hash tables and collision attacks

A hash table puts each key in a slot chosen by its hash, so many keys with the same hash pile into one slot and make lookups slow. The FNV specification describes how an attacker can build such keys offline when the offset basis is known, and how a secret offset basis defends against that offline case. It adds that no hash function fully stops an attacker who can submit many inputs and watch for slowdowns.[1]

Rust's standard `HashMap` uses a keyed hash with a random seed for this reason, and each map gets its own seed. As of 2026, the documentation names the function as SipHash 1-3 and says that this can change in a future release.[6] The same documentation says that other functions are faster for small keys such as integers and for long strings, but usually give no protection against these attacks, and a program can swap in another hasher for each map.[6]

### Stable identifiers

A stored hash, such as a save-file key or a content fingerprint, works only if the same input gives the same result on every machine and in every later build. The Rust documentation warns that the algorithm of its `DefaultHasher` is unspecified and that its results should not be relied on across Rust releases.[7] xxHash, in contrast, states that it gives the same results on all platforms, both little-endian and big-endian, and that a finalized variant keeps the same output across xxHash releases.[2] FNV is defined entirely by its published offset basis and prime, so any correct implementation gives the same results.[1]

### Hashing in place of random number streams

A usual [[pseudorandom generator|Background/Seeded randomness]] advances a hidden state, so each number depends on how many came before it. A counter-based generator instead computes each number as a function of a counter and a key, with no state to advance, so the same pair always gives the same number.[8] The Random123 library from D. E. Shaw Research provides such generators for statistics and simulation on processors and GPUs, and states that they are not suitable for cryptography.[8]

## References

1. Noll, L. C.; Vo, K.-P.; Eastlake, D. et al. (February 2026). ["The FNV Non-Cryptographic Hash Algorithm"](https://www.rfc-editor.org/rfc/rfc9923.html). *RFC Editor*. RFC 9923. Retrieved December 13, 2026.
2. ["xxHash - Extremely fast hash algorithm"](https://github.com/Cyan4973/xxHash). *GitHub*. Retrieved December 13, 2026.
3. ["SMHasher"](https://chromium.googlesource.com/external/smhasher). *Chromium Git repositories*. Retrieved December 13, 2026.
4. Webster, A. F.; Tavares, S. E. (1986). ["On the Design of S-Boxes"](https://link.springer.com/content/pdf/10.1007/3-540-39799-X_41.pdf). *Advances in Cryptology: CRYPTO '85*. Lecture Notes in Computer Science 218: 523-534.
5. Fowler, G.; Noll, L. C.; Vo, K.-P. et al. (July 10, 2023). ["The FNV Non-Cryptographic Hash Algorithm"](https://datatracker.ietf.org/doc/html/draft-eastlake-fnv-20). *IETF Datatracker*. Internet-Draft draft-eastlake-fnv-20. Retrieved December 13, 2026.
6. ["Struct HashMap"](https://doc.rust-lang.org/std/collections/struct.HashMap.html). *The Rust Standard Library*. Retrieved December 13, 2026.
7. ["Struct DefaultHasher"](https://doc.rust-lang.org/std/hash/struct.DefaultHasher.html). *The Rust Standard Library*. Retrieved December 13, 2026.
8. Salmon, J.; Moraes, M. ["Random123: a library of counter-based random number generators"](https://github.com/DEShawResearch/random123). *GitHub*. Retrieved December 13, 2026.
