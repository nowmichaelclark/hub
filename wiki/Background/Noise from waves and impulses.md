# Noise from waves and impulses

---

**Noise from waves and impulses** is made by adding many simple pieces and not by blending random values at the corners of a grid. Wave methods add plane waves that run in many directions. Impulse methods, called sparse convolution, scatter small blobs or wavelets and add those that reach a point. Both give control that [[lattice noise|Background/Noise for terrain and placement]] lacks: the maker can choose which sizes occur, how strongly, and in which direction.

Newer members of the family make crisp stripes, cells and ridges directly. A method of 2025 reads its waves from a small table and, with few directions, costs less than layered Perlin noise. All of them give the same value at a point whatever else is computed, so they suit worlds made in pieces from a seed.

**Contents**

- 1 Why choose the frequencies
- 2 Sums of waves
  - 2.1 Random phases
  - 2.2 Wave noise
- 3 Sums of impulses
  - 3.1 Sparse convolution
  - 3.2 Surfaces with a chosen character
- 4 Phasor noise
- 5 Cost and choice
- 6 See also
- 7 References

## Why choose the frequencies

Two useful descriptions of a random field are how strongly each frequency occurs and how its values are distributed. In general they do not fix the field, because the waves may be lined up in special ways. If it is Gaussian, so that the values at any set of points together follow a bell curve, the mean and the strength of the frequencies say everything about it.[1] Sand ripples have one main frequency and one direction. Bark has long waves along the trunk and short ones across. Layered noise can only imitate this by stretching.

## Sums of waves

### Random phases

The plainest way adds `n` cosine waves with random directions and phases:

`f(x) = sqrt(2/n) * sum over i of cos(wi . x + pi)`

With enough waves the result is close to a Gaussian field with mean 0 and variance 1. If the wave vectors `wi` are drawn from a distribution, the field has the frequencies of that distribution on average, and correlations follow from it.[1] The gradient is a sum of sines and costs almost nothing extra. With few waves the field repeats in a visible way far from the start, and each point costs `n` cosines.

### Wave noise

Pascal Guehl and others published a faster form in 2025.[2] They group the waves by direction. All waves with the same direction depend only on the distance along it, so their sum is a function of one variable and can be stored as a table. With `m` directions `d1 ... dm` the noise is

`N(x) = sum over i of T(x . di + si)`

where `T` is a periodic table with the wanted frequencies and `si` a random shift. Ten directions with 64 frequencies each hold 640 waves, yet cost ten table lookups in the plane.[2]

In three dimensions far more directions would be needed. For each direction the authors cut space into slices of uneven thickness, turn the wave a little at random from slice to slice, and blend the two nearest slices.[2] That is two lookups for each direction in the published algorithm, though another passage counts four. The waves can also be joined in other ways. The magnitude of the sum of complex waves looks like ridged noise, and the lowest wave in place of the sum gives cells with straight sides.[2]

On a large graphics card (RTX 3090) and with ten directions, 1,024 by 1,024 points took 0.14 milliseconds against 0.33 for layered Perlin noise, and 256 by 256 by 256 points took 2.6 against 5.6. With 50 directions the times were 0.62 and 11.[2] The slices can show as artifacts, and an exact copy of the statistics of a sample picture is possible only for bell-shaped values.[2]

## Sums of impulses

### Sparse convolution

An impulse method scatters points at random, gives each a random weight `ai`, and adds a kernel `h` around each:

`f(x) = sum over i of ai * h(x - xi)`

The weights have mean zero. The correlation of the result is the kernel convolved with its own mirror image, so a wanted correlation is met by a kernel that is a kind of square root of it. Such a root is known as a formula only for some correlations.[1] The kernel ends at a finite radius. With cells as wide as that radius, a point needs only its own cell and the neighbors, 27 cells in space. The points of a cell come from a random generator started with a hash of the cell, so nothing is stored.[1]

### Surfaces with a chosen character

Kehan Xu, Benedikt Bitterli, Eugene d'Eon and Wojciech Jarosz used this in 2025 for random surfaces, the zero level of such a field.[1] A bell-shaped kernel gives soft lumps and a sharper one gives rough grain, and the kernel can change from place to place, so one material turns into another. They take ten impulses for each cell. The slopes of the field are known too, and light can be reflected as if from a rough surface, with no mesh.[1]

This is a way to describe rock, foam or moss by its statistics. A distance to the surface is not known. A ray has to walk in small steps or use [[bounds on the slope|Background/Lipschitz bounds for distance fields]].

## Phasor noise

If the kernel is a bell curve times a wave, the sum has a chosen frequency and direction at each place. Its contrast varies, however: where waves cancel, the pattern fades out. Thibault Tricard and others removed this in 2019.[3] Any sum of waves of nearly one frequency can be written as a strength times the sine of a phase. Their method keeps the phase and drops the strength:

```text
for each impulse i near x:
    w  = weight(|x - xi|)              bell curve
    a  = 2 pi F * (x - xi) . di + ri   phase of its wave
    gx += w * cos(a);  gy += w * sin(a)
phase = atan2(gy, gx)
value = profile(phase)
```

The profile is any function with period `2 pi`: a sine, a saw tooth or a square wave.[3] The result has constant contrast, so stripes stay crisp and can be cut as real grooves. Frequency `F` and direction `di` can change from place to place, and the stripes fork by themselves where they must.[3]

At the points where stripes fork the phase is not defined. A saw tooth shows a small flaw there, which the authors leave to future work.[3] They show sand ripples, tree bark and fingerprints.[3] Plowed fields or the layers of a cliff could be drawn in the same way, with an angle that follows the ground.

## Cost and choice

| Method | Work for each point in space | Best for |
|---|---|---|
| Perlin noise, one layer | 8 corners | Soft shapes, general use |
| Random phases | `n` cosines | Few points, known statistics, exact slopes |
| Wave noise | 2 to 4 lookups for each direction | Many points on a graphics card |
| Sparse convolution | 27 cells times the impulses in each | A chosen correlation that varies in space |
| Phasor noise | The same, and one `atan2` | Stripes and grooves with a direction |

Sines, exponentials and arc tangents may differ in the last bit between computers. A world that must come out equal everywhere needs its own versions of these functions or a stored table, see [[Seeded randomness|Background/Seeded randomness]].

## See also

- [[Noise for terrain and placement|Background/Noise for terrain and placement]]
- [[Erosion-like noise|Background/Erosion-like noise]]
- [[Divergence-free noise|Background/Divergence-free noise]]
- [[Percolation in random fields|Background/Percolation in random fields]]
- [[Terrain texturing by slope and height|Background/Terrain texturing by slope and height]]

## References

1. Xu, Kehan; Bitterli, Benedikt; d'Eon, Eugene; Jarosz, Wojciech (2025). ["Practical Gaussian Process Implicit Surfaces with Sparse Convolutions"](https://doi.org/10.1145/3763329). *ACM Transactions on Graphics*. 44 (6): 188. doi:10.1145/3763329.
2. Guehl, Pascal; Allègre, Rémi; Gilet, Guillaume, et al. (2025). ["Multi-Dimensional Procedural Wave Noise"](https://doi.org/10.1145/3730928). *ACM Transactions on Graphics*. 44 (4): 37. doi:10.1145/3730928.
3. Tricard, Thibault; Efremov, Semyon; Zanni, Cédric, et al. (2019). ["Procedural Phasor Noise"](https://doi.org/10.1145/3306346.3322990). *ACM Transactions on Graphics*. 38 (4): 57. doi:10.1145/3306346.3322990.

*Categories: Procedural generation | Computer graphics | Mathematics*
