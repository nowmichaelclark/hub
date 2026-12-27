# Divergence-free noise

---

**Divergence-free noise** is a random field of velocities in which nothing piles up and nothing runs dry: as much flows into each small region as flows out. Dust, smoke, leaves or fish that follow it swirl like things in a real fluid, although no fluid is simulated. The best known form is curl noise. It takes smooth noise and turns its slope sideways.

The field can be read at any place and time from a formula and a seed. It can be bent around obstacles, and it can be made to follow a surface. Work from 2025 shows how to keep particles exactly on their paths with few steps.

**Contents**

- 1 Curl noise
  - 1.1 In the plane
  - 1.2 In space
  - 1.3 Around obstacles
  - 1.4 Layers and motion
- 2 Two crossed fields
  - 2.1 Staying on the path
  - 2.2 On a surface
- 3 Limits
- 4 See also
- 5 References

## Curl noise

### In the plane

Robert Bridson, Jim Hourihan and Marcus Nordenstam published the method in 2007. It starts from a smooth field `p`, for example Perlin noise, and takes its slope turned by a right angle:[1]

`v = (dp/dy, -dp/dx)`

The divergence of this is `d2p/dxdy - d2p/dydx`, which is zero for every smooth `p`. The particles move along the contour lines of `p`, as wind moves along the lines of equal pressure on a weather map. Hills and hollows of `p` become eddies that turn in opposite directions, and their size is that of the bumps in the noise.

### In space

In three dimensions `p` is a vector of three separate noise fields, and the velocity is its curl:[1]

```text
v.x = d(p3)/dy - d(p2)/dz
v.y = d(p1)/dz - d(p3)/dx
v.z = d(p2)/dx - d(p1)/dy
```

The slopes can come from the noise function itself or from small differences. With differences, six extra points around `x` are enough.

### Around obstacles

Fluid runs along a wall and never through it. In the plane, this is so if `p` is constant on the wall. The method multiplies `p` by a ramp of the distance `d` to the wall, so that `p` falls to zero there:[1]

```text
r       = d / d0                       d0 = width of the layer at the wall
ramp(r) = 15/8 r - 10/8 r^3 + 3/8 r^5     for r between -1 and 1
        = 1 or -1                         beyond that
p'      = ramp(d / d0) * p
```

In space only the parts of `p` that lie along the wall must vanish. With `n` as the direction away from the wall and `a = |ramp(d / d0)|`, the new field is[1]

`p' = a * p + (1 - a) * n * (n . p)`

The same idea gives a river its flow. For a steady stream, `p` rises evenly across the river. If `p` is blended toward one constant at the left bank and another at the right, and not toward zero, the same amount of water passes every place, and it speeds up where the banks come closer.

The simple ramp has two flaws. It pulls `p` to zero at every object, even in a steady wind, which adds a false current around it. Where two objects are equally near, the distance has a crease, and the flow jumps. Xinwen Ding and Christopher Batty remove both in the plane with a smooth minimum of the distances and a width `d0` that adapts to the second nearest object.[2] For space they give no complete method.[2]

### Layers and motion

Turbulence has eddies of many sizes. Layers of curl noise at rising frequencies are added, and each layer gets its own ramp with a `d0` that suits its scale, so that small eddies live closer to the wall.[1] Any mix of divergence-free fields is divergence-free too, as long as the mixing factors are constant. A factor that varies in space has to be applied to `p` and not to `v`.

For change over time, the noise takes time as one more coordinate, or the gradients turn, which is known as flow noise.[1]

## Two crossed fields

The cross product of the slopes of two smooth fields `f` and `g` is also free of divergence:[3]

`v = grad f x grad g`

The velocity is at a right angle to both slopes, so a particle never changes its value of `f` or of `g`, as long as the fields do not change with time. Its path is a line where a contour surface of `f` cuts one of `g`.[3] This needs two noise fields in place of three.

### Staying on the path

A particle that moves in finite steps drifts off its path. With simple steps it spirals outward and may enter a wall. Because `f` and `g` are known to stay constant, the drift can be measured and removed. Jakob Andreas Bærentzen, Jonàs Martínez, Jeppe Revall Frisvad and Sylvain Lefebvre published this in 2025.[3] After each step the point is moved back onto its contours, for one field with[3]

`x = x - grad f * (f(x) - f0) / |grad f|^2`

where `f0` is the value at the start. In their test, 64 steps of a fourth-order Runge-Kutta method with one correction each were faster and more exact than 512 plain steps of the simple Euler method. The Runge-Kutta method with 512 steps was more exact still, and much slower.[3] For both fields at once, the smallest correction lies in the plane of the two slopes and comes from two equations with two unknowns:

```text
A = grad f(x);  B = grad g(x);  e1 = f(x) - f0;  e2 = g(x) - g0
D = (A.A)(B.B) - (A.B)^2
x = x - A * ((B.B)*e1 - (A.B)*e2) / D - B * ((A.A)*e2 - (A.B)*e1) / D
```

The step has to be skipped or softened where the two slopes are nearly parallel, because `D` is close to zero there.

### On a surface

If `f` is the distance to a surface, every particle keeps its distance to it. A swarm can crawl over a rock or fog can hug a slope with one noise field `g` and nothing else, and `g` may change with time.[3] The correction keeps the particles on the surface for any length of time.

## Limits

The flow looks like fluid but does not obey the laws of motion. Eddies do not split, merge or fade, and nothing that moves through the field changes it. Crossed fields can show fewer kinds of motion than full curl noise.[3]

Even a divergence-free flow does not keep particles evenly spread if they have weight, die, or are born at one place. Paths in the plane are closed loops for a field that does not change, so dust would circle forever; a slow change of the noise or a steady wind on top lets it wander.

## See also

- [[Noise for terrain and placement|Background/Noise for terrain and placement]]
- [[Noise from waves and impulses|Background/Noise from waves and impulses]]
- [[Lipschitz bounds for distance fields|Background/Lipschitz bounds for distance fields]]
- [[Falling leaves and paper|Background/Falling leaves and paper]]
- [[Sand dunes and ripples|Background/Sand dunes and ripples]]

## References

1. Bridson, Robert; Hourihan, Jim; Nordenstam, Marcus (2007). ["Curl-Noise for Procedural Fluid Flow"](https://www.cs.ubc.ca/~rbridson/docs/bridson-siggraph2007-curlnoise.pdf). University of British Columbia. Retrieved December 27, 2026.
2. Ding, Xinwen; Batty, Christopher (2023). ["Differentiable Curl-Noise: Boundary-Respecting Procedural Incompressible Flows Without Discontinuities"](https://doi.org/10.1145/3585511). *Proceedings of the ACM on Computer Graphics and Interactive Techniques*. 6 (1). doi:10.1145/3585511.
3. Bærentzen, J. Andreas; Martínez, Jonàs; Frisvad, Jeppe Revall; Lefebvre, Sylvain (2025). ["Improving Curl Noise"](https://doi.org/10.1145/3757377.3763980). *SIGGRAPH Asia 2025 Conference Papers*. doi:10.1145/3757377.3763980.

*Categories: Procedural generation | Computer graphics | Fluid motion*
