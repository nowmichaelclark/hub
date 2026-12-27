# Gyroids

---

In geometry, the **gyroid** is a curved surface that repeats in all three directions and divides space into two separate, winding networks of tunnels. It never crosses itself, and it is a minimal surface, which bends equally in opposite ways at every point, as a soap film does. Alan Schoen described it at NASA around 1970.

Structures close to the gyroid occur in butterfly wing scales and in cell membranes, and the shape is stiff enough to serve as a filling for 3D prints. A simple formula with sines and cosines comes close to the surface. A program can therefore produce the shape without storing a model.

**Contents**

- 1 Discovery
- 2 Geometry
- 3 The formula
  - 3.1 Networks and sheets
  - 3.2 Rooms and doors
- 4 Occurrence in nature
- 5 Uses
- 6 See also
- 7 References

## Discovery

Alan Schoen found the gyroid between 1968 and 1970, while he worked at NASA's Electronics Research Center in Cambridge, Massachusetts.[1] He announced it in 1968 and described it in a NASA technical note of May 1970, *Infinite Periodic Minimal Surfaces Without Self-Intersections*.[1][2] The note deals with surfaces that divide space into interpenetrating labyrinths.[2] Mathematicians of the 19th century, who studied surfaces of this kind, had not found the gyroid, and pure geometers accepted its existence only more than 25 years after Schoen's work.[1]

## Geometry

The two networks on the sides of the gyroid are mirror images of each other, one winding to the left and the other to the right.[1] The channels are the most uniform in width among surfaces of this family.[1]

## The formula

The surface is approximated by the points where the following sum is zero:[3][4]

```text
G = sin(X) cos(Y) + sin(Y) cos(Z) + sin(Z) cos(X)
with X = 2 pi x / a,  Y = 2 pi y / a,  Z = 2 pi z / a
```

The length `a` is the size of the cell that repeats. A different length for each axis stretches the pattern.[4]

### Networks and sheets

Setting the sum equal to a number `t` other than zero makes one network wider and the other narrower. If the side where `G` is less than `t` is filled, the solid part takes up about `0.5 + 0.33 * t` of the volume.[4] This kind is called a network. The other kind is a sheet, a wall around the surface, made by filling the space between two values `t1` and `t2`. Its share of the volume is about `0.33 * |t1 - t2|`, and it leaves two separate, intertwined pores open.[4]

### Rooms and doors

Each of the two networks is a set of rooms joined by straight ways, and the formula gives their places. The sum reaches its highest value, 1.5, at eight points in each cell. In steps of `a / 8` they are:

```text
(1,1,1) (1,7,3) (3,1,7) (3,7,5) (5,3,7) (5,5,5) (7,3,1) (7,5,3)
```

The rooms of the other network, where the sum is -1.5, are the same points with all signs changed. Every room has exactly three nearest neighbors, at a distance of `a / sqrt(8)`, or 0.354 of the cell. Along the straight line to a neighbor the sum is lowest in the middle, where it is the square root of 2. A network that is cut at a level above about 1.414 therefore falls apart into closed bubbles. All of this can be checked by putting the points into the formula.

The rooms are also cells of space. If each point of one network is given to its nearest room, the network is divided into equal pieces. Gábor Domokos and others showed in 2026 that such pieces of the gyroid and of the related surfaces of Hermann Schwarz have no sharp corners, and call them [[soft cells|Background/Cracks, fragments and soft cells]].[5] In the surface called Schwarz P, `cos(X) + cos(Y) + cos(Z) = 0`, the rooms sit on a cubic grid, and each has six doors.

## Occurrence in nature

Kristel Michielsen and Doekele Stavenga showed in 2008 that models of the gyroid match electron microscope pictures of the wing scales of several butterflies, such as *Callophrys rubi*.[3] The hard material fills about 17 to 40 percent of the volume.[3] The structure works as a photonic crystal, a material whose fine pattern reflects some colors of light, and it gives some butterflies their green.[1][3] Gyroid forms also appear in membranes inside living cells and in mixtures of lipids and water.[1]

## Uses

Solid gyroid structures are stiff, which is partly explained by the even size of their parts.[1] The gyroid is used as an infill pattern in 3D printing, and gyroid phases of liquid crystals serve as carriers that release medicine slowly.[1] Yuan Jin and others described in 2020 how to grade the thickness of a sheet gyroid through a part by letting the two values change with the position.[4]

## See also

- [[Art without imported files in 3D|Background/Art without imported files in 3D]]
- [[Procedural caves|Background/Procedural caves]]
- [[Procedural rock formations|Background/Procedural rock formations]]
- [[Percolation in random fields|Background/Percolation in random fields]]
- [[Cracks, fragments and soft cells|Background/Cracks, fragments and soft cells]]

## References

1. Hyde, Stephen T.; Schroeder-Turk, Gerd E. (January 25, 2024). ["Alan Hugh Schoen"](https://physicstoday.aip.org/obituaries/alan-hugh-schoen). *Physics Today*. Retrieved December 26, 2026.
2. Schoen, Alan H. (May 1, 1970). ["Infinite periodic minimal surfaces without self-intersections"](https://ntrs.nasa.gov/citations/19700020472). *NASA Technical Note D-5541*. NASA.
3. Michielsen, K.; Stavenga, D. G. (2008). ["Gyroid cuticular structures in butterfly wing scales: biological photonic crystals"](https://pmc.ncbi.nlm.nih.gov/articles/PMC2709202). *Journal of the Royal Society Interface*. 5 (18): 85–94. doi:10.1098/rsif.2007.1065.
4. Jin, Y.; Kong, H.; Zhou, X.; et al. (2020). ["Design and Characterization of Sheet-Based Gyroid Porous Structures with Bioinspired Functional Gradients"](https://pmc.ncbi.nlm.nih.gov/articles/PMC7504448). *Materials*. 13 (17): 3844. doi:10.3390/ma13173844.
5. Domokos, Gábor; Goriely, Alain; Horváth, Ákos G.; Regős, Krisztina (2026). ["Soft cells, Kelvin's foam and the minimal surfaces of Schwarz"](https://arxiv.org/abs/2412.04491). *Proceedings of the Royal Society A*. 482: 20250322. doi:10.1098/rspa.2025.0322. Read as the authors' version, arXiv:2412.04491.

*Categories: Geometry | Implicit surfaces | Procedural generation*
