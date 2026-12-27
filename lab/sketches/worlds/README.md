# Sketches behind "New methods for the generator"

Quick tests from December 27, 2026 for the page
[New methods for the generator](../../../wiki/Broken%20Friends/New%20methods%20for%20the%20generator.md).
They are not lab experiments: most have no baseline from the game and no
question that was written down first. They show how each number on that page
was found. Take one as a start for a real experiment.

The Rust files need only `rustc -O file.rs`. The Python files need numpy,
scipy and Pillow, and a few need numba or gudhi. `geo.py`, `geo2.py` and
`fit.py` read the sample map that comes with Matplotlib.

| File | Section on the page |
|---|---|
| `stream_power.rs` | Mountains that rivers made. `NMAX=512 RAWOUT=e.f32` writes the heights, which `trails.rs` and `geo2.py` read |
| `perc.py`, `perc2.py` | Sponge rooms and noise caves that surely connect |
| `mc.py` | What a mesh of 1 m can hold |
| `loops.py` | Counting ways through a cave |
| `sk.py`, `sk2.py`, `sk3.py`, `gibbs_core.py`, `gibbs2.py` | An even scatter with no bald patches (`vac` in `sk2.py` makes the tile of ranks) |
| `dunes.rs` | Dunes that make themselves: `./dunes 256 200 3 out.f32 0` |
| `veg.py` | Plants in bands, spots and mazes |
| `gray_scott.rs` | Spots, stripes and mazes: `./gray_scott 0.037 0.060 256 10000 out.pgm` |
| `spectre.py` | A floor of one stone that never repeats |
| `curl.py` | Dust that swirls and never bunches up |
| `trails.rs` | Trails worn by those who lived here |
| `plants.rs` | Plants that grew up together |
| `geo.py`, `geo2.py` | Landform shares in the audit |
| `fit.py` | A generator that tunes itself |
| `frag.py` | Stones that broke like real ones |
| `soft.py` | Soft floors and walls |
| `gyr.py` | Sponge rooms have a street map |
| `wide.py` | How wide is the narrowest spot |
