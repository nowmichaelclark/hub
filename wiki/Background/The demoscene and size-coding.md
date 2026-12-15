# The demoscene and size-coding

---

**The demoscene** is an international community of programmers, artists and musicians who make demos, real-time audiovisual works in which software computes the graphics and sound as they play. **Size-coding** is the part of that craft that fits such a work into a fixed and very small file size, such as 64 or 4 kilobytes, or even 256 bytes. Size-limited works, called intros, grew out of the crack screens that software pirates added to games in the 1980s, and they rely on procedural content: images, models and music made by mathematics and random numbers when the program runs, instead of being stored.

Intros also compress their own code with special packers, so that a small stub unpacks a much larger program into memory. The demo group Farbrausch built tools for this, including the werkkzeug engine, the kkrunchy packer and the V2 synthesizer, and used them for .kkrieger, a first-person shooter of 96 kilobytes. In 2020 Finland added the demoscene to its national inventory of living heritage.

**Contents**

- 1 History
- 2 Size categories
- 3 Procedural content
- 4 Executable compression
- 5 Farbrausch and .kkrieger
- 6 See also
- 7 References

## History

Markku Reunanen of Aalto University traces size optimization to the cracker scene. The short screens that crackers put in front of pirated games grew in the mid-1980s into crack intros, which served as a group's business card, and the intros of bulletin board systems were also tiny.[1] He argues that saving size has been central to the demoscene from the start.[1] Demo parties, from small meetings to events with thousands of visitors, hold competitions that are a core part of the culture, and works were first passed around free on floppy disks and later online.[2] Assembly, a festival of digital culture in Helsinki, began in 1992 as a demo party.[2]

In May 2020 the Finnish Ministry of Education and Culture added the demoscene to the national inventory of living heritage, the first branch of digital culture to be included; the inventory then had 64 entries.[2] A working group led by the Finnish Museum of Games coordinated the application, which belongs to the Art of Coding project, whose aim is recognition of the demoscene by UNESCO as intangible cultural heritage.[2]

## Size categories

Over the years full demos grew larger while intros went the other way. Competitions have categories of 64 kilobytes, 40 kilobytes, 4 kilobytes and 1 kilobyte, and the Pouet.net archive lists intros of 512, 256, 128, 64 and 32 bytes; the smallest of these usually show a single effect that seems impossible at that size.[1] A 3.5-kilobyte programming competition was held at the STNICC party in 1990, the first 4-kilobyte competition for PCs took place at the Bush Party in 1994, and the Assembly party of 1994 made the category prominent.[1] Music was banned from 4-kilobyte intros in the rules of Assembly 1998, and it became a normal part of them only after 2000, when programming moved from direct hardware access to working within Windows.[1] As of 2013, about 100 new 4-kilobyte intros came out each year.[1]

## Procedural content

An intro cannot store pictures, models or recordings, so it computes its visuals and sound from mathematical functions, random numbers and fractals.[1] Reunanen describes how intros reuse the same content with changing palettes, camera angles and filters to suggest more effects than they contain, and names the landscape intro Elevated from 2009 as an example.[1] Music tools for 4-kilobyte intros, such as Syna and 4klang, build sound from small synthesis blocks.[1]

Fabian Giesen, one of the programmers of .kkrieger, said in 2005 that everything in it was generated procedurally when the program started.[3] For that reason the team avoided costly processing steps such as light maps, mesh optimization and texture compression, and Giesen said that this cost either some graphic quality or higher hardware requirements.[3]

## Executable compression

An intro is usually a small decompression stub followed by the packed main code, so the program in memory can be much larger than its file. Reunanen gives the example of Yellow Rose of Texas, whose code is 7,632 bytes before compression.[1] Packers such as PKLITE and Crinkler, released in 2005, are central tools, and a small change in the code can change the packed size in ways that are hard to predict.[1]

The .kkrieger team used its own packer, kkrunchy, a compressor for x86 programs that, according to the GitHub Blog, nearly every demo group used for its 64-kilobyte intros.[4] Giesen said its main feature was a report of how well each part of the code compressed, which showed where cutting size would pay off.[3] About a week before the competition, the team made lekktor, which records which parts of a C++ program actually run and removes the rest; he said it saved about 4 kilobytes of compressed code.[3]

## Farbrausch and .kkrieger

Farbrausch is a demo group whose programmers included Giesen. In 2012 Giesen published the source code of its work from 2001 to 2011 on GitHub.[4] The release includes werkkzeug3, a 3D engine for procedural content on which several of the group's best-known works were built; kkrunchy; lekktor; and V2, a software synthesizer that makes music and sound in very little space.[4] It also holds the data for productions such as the demo debris, 180 kilobytes, which won at the Breakpoint party in 2007.[4]

.kkrieger is a first-person shooter in 96 kilobytes, with graphics comparable to Doom 3, built on werkkzeug3.[4] Development began in the middle of 2002, and a beta version won the 96-kilobyte category at Breakpoint 2004.[3] Its editor and the game came from the same source code, which reduced the work of keeping them up, and its sound synthesizer and the inner loops of its texture generation were written in assembly language.[3]

## See also

- [[Seeded randomness|Background/Seeded randomness]]
- [[Noise for terrain and placement|Background/Noise for terrain and placement]]
- [[Procedural sound effects|Background/Procedural sound effects]]
- [[Subtractive synthesis|Background/Subtractive synthesis]]

## References

1. Reunanen, Markku (April 15, 2014). ["Four Kilobyte Art"](https://widerscreen.fi/?p=1503). *WiderScreen*. 17 (1–2). Retrieved December 15, 2026.
2. ["The demoscene accepted to the national inventory of living heritage"](https://aalto.fi/en/news/the-demoscene-accepted-to-the-national-inventory-of-living-heritage). *Aalto University*. May 7, 2020. Retrieved December 15, 2026.
3. Wen, Howard (April 12, 2005). ["Interview: Frugal Fragging with .kkrieger"](https://www.gamedeveloper.com/design/interview-frugal-fragging-with-i-kkrieger-i-). *Game Developer*. Retrieved December 15, 2026.
4. Martí, Vicent (April 15, 2012). ["Ten Years of farbrausch Productions on GitHub"](https://blog.github.com/news-insights/the-library/ten-years-of-farbrausch-productions-on-github/). *The GitHub Blog*. Retrieved December 15, 2026.
