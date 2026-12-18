# Game file formats and share codes

---

**Game file formats and share codes** are the ways a game writes its levels, saves and settings to bytes, and turns them into short text or pictures that players can pass to each other. A format can be text, such as JSON, or binary, such as MessagePack or FlatBuffers, and it must keep working when the game changes. A share code turns a level or its ID into characters that people can type, and a QR code turns data into a picture that a phone camera can read.

**Contents**

- 1 Text or binary
- 2 Formats that change over time
- 3 Share codes
- 4 QR codes
- 5 See also
- 6 References

## Text or binary

JSON is easy to read and debug, but Godot's guide to saving games notes that its text files are much larger than binary ones and that it cannot hold engine types such as Vector2, Color or Quaternion without code to convert them.[1] MessagePack is a binary format that describes itself as "like JSON. but fast and small": it exchanges data between languages as JSON does, encodes small integers in a single byte, and adds only one byte to most short strings.[2]

FlatBuffers goes further. Google made it "for game development and other performance-critical applications", and a program reads a FlatBuffer in place, without a step that parses or unpacks it and without allocating memory.[3]

## Formats that change over time

A game's format changes as the game grows, and old files must still load. FlatBuffers lets a schema change while it stays compatible both forwards and backwards.[3] The best practices of Protocol Buffers, Google's other binary format, give rules that fit any versioned format: never reuse the number of a field, reserve the numbers of deleted fields, and almost never change the type of a field, because old data would then be read wrongly.[4] The [[Save systems|Background/Save systems]] page covers the same problem for saves.

## Share codes

Binary data must become text before people can type it or paste it into a chat. RFC 4648 defines the standard encodings. Base64 uses 64 characters, so each character carries six bits and three bytes become four characters; base64url swaps two of the characters so that the result is safe in addresses and file names; and base32 uses the letters A to Z and the digits 2 to 7, so each character carries five bits and case does not matter.[5]

Codes that people read aloud or type by hand need more care. Douglas Crockford's Base32 for Humans, an Internet-Draft of 2026, leaves out the letters I and L, which look like the digit 1, the letter O, which looks like 0, and the letter U, to avoid rude words by accident.[6] Its decoder accepts both upper and lower case, reads I and L as 1 and O as 0, ignores hyphens that group the characters for reading, and allows an extra check symbol that catches a mistyped or swapped character.[6] Super Mario Maker 2 shares courses and makers by IDs such as GC0-BJM-HBG, three groups of three characters, which players type into the game's "Search with ID" screen.[7]

## QR codes

DENSO WAVE developed the QR code in 1994.[8] The largest standard QR code holds 7,089 digits, 4,296 alphanumeric characters or 2,953 bytes of binary data.[8] It has four levels of error correction, L, M, Q and H, which can recover a code when 7, 15, 25 or 30 percent of it is damaged.[8]

## See also

- [[Save systems|Background/Save systems]]
- [[Compression for small games|Background/Compression for small games]]
- [[User-generated content platforms|Background/User-generated content platforms]]
- [[Seeded variety that stays good|Background/Seeded variety that stays good]]

## References

1. ["Saving games"](https://docs.godotengine.org/uk/4.4/_sources/tutorials/io/saving_games.rst.txt) (Godot 4.4). *Godot Engine documentation*. Retrieved December 18, 2026.
2. ["MessagePack"](https://msgpack.org/). *MessagePack*. Retrieved December 18, 2026.
3. ["FlatBuffers"](https://flatbuffers.dev). *FlatBuffers*. Retrieved December 18, 2026.
4. ["Proto Best Practices"](https://protobuf.dev/best-practices/dos-donts/). *Protocol Buffers Documentation*. Retrieved December 18, 2026.
5. Josefsson, Simon (October 2006). ["The Base16, Base32, and Base64 Data Encodings"](https://www.rfc-editor.org/rfc/rfc4648.html). *RFC Editor*. RFC 4648. Retrieved December 18, 2026.
6. Crockford, Douglas; Davis, Kyzer R. (April 10, 2026). ["Base32 for Humans"](https://www.ietf.org/archive/id/draft-crockford-davis-base32-for-humans-01.html). *IETF*. Internet-Draft. Retrieved December 18, 2026.
7. ["Course World tips"](https://supermariomaker.nintendo.com/news/course-world-tips). *Super Mario Maker 2*. Nintendo. Retrieved December 18, 2026.
8. ["What is a QR code?"](https://www.keyence.com/ss/products/auto_id/codereader/basic_2d/qr.jsp). *KEYENCE*. Retrieved December 18, 2026.
