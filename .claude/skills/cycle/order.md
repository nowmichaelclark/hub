# The order of the wiki's run

The conductor takes the jobs from the top. It removes a job when its
page is on `main` (or its PR is open, for a tools job). Mikey can name
other topics at any time. Then they go first. The numbers are the lines
of `wiki/Background/Wanted articles.md`.

The order puts first what serves live project work, then the subjects
that changed after Claude's training. A link pass follows every three
articles (`SKILL.md`, step 6).

## Started on 2026-12-06

- The first link pass, which also writes `wiki/Map.md`
- D15 FM synthesis (Ballad Falls' FM attack, item 128)
- D46 Listening tests (Mikey heard no difference twice in the mix items)

## Next

1. Tools: **the idea map on the site.** A page that draws the wiki as a
   graph of its links (pages as dots, colored by group, links as lines),
   and a "What links here" list at the foot of each page. Build it in
   `_tools/` at build time, as static SVG and HTML. Mikey asked for it
   on 2026-12-06.
2. D19 Reverb and delay (Ballad Falls' mid reverb, item 129)
3. D43 Loudness perception (the LUFS and LU checks)
4. G9 SIMD on ARM and WebAssembly (the SIMD line in Ballad Falls' inbox)
5. G2 Android changes for game developers (F-Droid in February 2027)
6. D16 Plucked strings (the kalimba)
7. D34 Ambient music and kankyo ongaku
8. G3 Rust changes for games and WebAssembly
9. D21 Dynamics (the master's compressor and limiter)
10. D14 Aliasing
11. G17 Shader compilation stutter (Broken Friends)
12. B48 Art without imported files in 3D (Broken Friends)
13. D13 Subtractive synthesis

After these, take the open lines of Wanted articles from the top.
