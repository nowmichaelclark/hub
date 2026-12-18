# Compression for small games

---

**Compression for small games** is the choice of how to shrink game data, save files and updates, trading the size of the result against the time that it takes to pack and unpack. LZ4 is built for speed, Zstandard covers a wide range from fast to small, and Brotli aims for small results. Small files compress badly on their own, so Zstandard and LZ4 can share a dictionary of typical data, and updates can send only the difference from the version that a player already has.

**Contents**

- 1 Speed against size
- 2 Brotli
- 3 Small files and dictionaries
- 4 Sending only the difference
- 5 See also
- 6 References

## Speed against size

LZ4 is a lossless compressor that packs at more than 500 MB/s on one processor core and unpacks at several GB/s per core.[1] A setting called acceleration makes packing faster at the cost of size, and the LZ4_HC variant spends more time packing to get a smaller result; both unpack as fast as the default mode.[1]

Zstandard, or zstd, is a compressor from Meta that offers a wide range of trade-offs between speed and size, in small steps, and its negative levels give up some size for more speed.[2] Its site compares compressors with the lzbench tool on the Silesia test files, on a Core i7-9700K desktop processor:[2]

- **zstd 1.5.7, level 1:** ratio 2.896, packs at 510 MB/s, unpacks at 1,550 MB/s.
- **zlib 1.3.1, level 1:** ratio 2.743, packs at 105 MB/s, unpacks at 390 MB/s.
- **Brotli 1.1.0, level 0:** ratio 2.702, packs at 400 MB/s, unpacks at 425 MB/s.
- **LZ4 1.10.0:** ratio 2.101, packs at 675 MB/s, unpacks at 3,850 MB/s.

LZ4's own table, on the same processor, gives its default mode a ratio of 2.113 and LZ4_HC at level 9 a ratio of 2.721, with both unpacking at about 5,000 MB/s.[1] Both tables were measured on a desktop processor, not on a phone.[1][2]

## Brotli

Brotli is a format from Google, published as RFC 7932 in 2016 by J. Alakuijala and Z. Szabadka.[3] It combines the LZ77 method with Huffman coding, and the RFC says that its compression is roughly as good as the best general-purpose methods of that time.[3] It chooses how to code each literal byte by the two bytes before it, and it carries a built-in dictionary of words from four to 24 bytes long, each of which can appear in 121 changed forms.[3]

## Small files and dictionaries

A compressor learns from the data that it has already seen, so the start of a small file compresses badly because there is nothing to learn from yet.[2] Zstandard can train a dictionary from a few sample files; the same dictionary must then be loaded to pack and to unpack.[2] Its site shows better ratios and faster speeds for records of about one kilobyte each, and says that the gain is mostly in the first few kilobytes and that one dictionary for each kind of data works best.[2] LZ4 also accepts a dictionary, but it uses only the last 64 KB of the dictionary file.[1]

## Sending only the difference

An update can send the changes from the old version instead of the whole new file. The Chromium team reported that a full update of the Chrome browser was 10,385,920 bytes, a difference made with the bsdiff tool was 704,512 bytes, and one made with their own tool, Courgette, was 78,848 bytes.[4] Courgette does better on programs because a small change to source code moves many addresses inside the compiled code; it disassembles the program first, so that the difference holds the real change and not every moved address.[4]

## See also

- [[Game file formats and share codes|Background/Game file formats and share codes]]
- [[Save systems|Background/Save systems]]
- [[The demoscene and size-coding|Background/The demoscene and size-coding]]
- [[Caches on budget ARM chips|Background/Caches on budget ARM chips]]

## References

1. ["lz4/lz4"](https://github.com/lz4/lz4). *GitHub*. Retrieved December 18, 2026.
2. ["Zstandard"](https://meta.github.io/zstd/). *Meta*. Retrieved December 18, 2026.
3. Alakuijala, J.; Szabadka, Z. (July 2016). ["Brotli Compressed Data Format"](https://www.rfc-editor.org/rfc/rfc7932). *RFC Editor*. RFC 7932. Retrieved December 18, 2026.
4. ["Software Updates: Courgette"](https://www.chromium.org/developers/design-documents/software-updates-courgette). *The Chromium Projects*. Retrieved December 18, 2026.
