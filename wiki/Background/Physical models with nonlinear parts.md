# Physical models with nonlinear parts

---

In sound synthesis, **physical models with nonlinear parts** compute how a string, a membrane or a plate moves when it moves far enough to change its own stiffness. A plucked string is stretched by its own swing, so a strong pluck starts a little sharp and glides down. A gong struck hard spreads its energy upward and crashes. Hammers bounce, and snares rattle against a skin. Models in which every part moves in proportion to the force cannot make these sounds.

Such models used to be too slow or too fragile for live use, because the equations had to be solved by repeated guessing at every sample. A method named the scalar auxiliary variable (SAV), used in sound synthesis since at least 2023, replaces the guessing with one direct formula and keeps the total energy under control. With it a nonlinear string costs only a few times as much as the plain sum of decaying sine waves, and it cannot blow up.

| **Physical models with nonlinear parts** | |
|---|---|
| Field | Sound synthesis; numerical simulation |
| Linear base | Modal synthesis, one resonator for each mode |
| Typical effects | Pitch glide, crash, buzz, bounce |
| Key method | Scalar auxiliary variable (SAV) |
| Stability | From an energy that cannot grow |
| Cost of one string | A few operations for each mode and sample |
| Real-time examples | Gong (2023); harpsichord strings (2025) |

**Contents**

- 1 Modes as the base
- 2 A string that stretches itself
- 3 The scalar auxiliary variable
  - 3.1 The idea
  - 3.2 One step
  - 3.3 Why it cannot blow up
- 4 Collisions, plates and gongs
- 5 Cost
- 6 Fitting and learning
- 7 Limits
- 8 See also
- 9 References

## Modes as the base

A struck or plucked body moves in modes. Each mode `m` has a shape, a frequency `w(m)` and a decay `s(m)`, and its amount `q(m)` obeys `q'' + 2 s(m) q' + w(m)^2 q = force`.[1] Without nonlinear parts, the modes ignore each other, and the sound is a sum of decaying sine waves ([[Bells and struck metal|Background/Bells and struck metal]]). For a string held at both ends, the shape of mode `m` is a sine wave with `m` half turns. With `b = m x pi`, the frequency of mode `m` follows `w^2 = g^2 b^2 + k^2 b^4`, where `g` is twice the pitch in cycles per second and `k` is the stiffness of the wire. The decay is `s = s0 + s1 x b^2`, so high modes die first.[2]

## A string that stretches itself

When a string swings, it becomes a little longer, and its tension rises. In the simplest model the rise is the same along the whole string and depends on one number, the sum over all modes of `b^2 x q^2`.[1] Each mode then feels an extra pull of `c x (that sum) x b^2 x q`. The pull is the same number for all modes apart from the factor `b^2 x q`, so computing it takes one pass over the modes.[1]

The effect is heard as a pitch that starts high and falls as the string calms down. The rise grows with the square of the swing, so a weak pluck has hardly any.

## The scalar auxiliary variable

### The idea

The energy stored in the nonlinear part is some function `V(q)`. The method adds one extra number to the state, `psi = sqrt(2 V)`, so that this energy becomes `psi^2 / 2`, a plain square like the energy of a spring. The force becomes `psi x G`, where `G` is the slope of `psi` with respect to each mode. The equations are now linear in the unknown next step, and the term that couples the modes has a simple shape, for which the inverse is known in closed form (the Sherman-Morrison formula).[2][3] No repeated guessing is needed.

For the self-stretching string, both parts are short: `psi = (a/2) x sum of b^2 q^2` and `G = a x b^2 x q`, where `a` sets the strength of the effect.

### One step

*One sample of a nonlinear string, in pseudocode, after the scheme of Zheleznov and others[2]*

```text
T = 1 / sample rate
for each mode:  h = q + T/2 * p          half step of the position
for each mode:  G = a * b^2 * h
gp = sum of G * p
for each mode:
  r = (1 - T*s) * p - T^2/4 * G * gp
      - T * (w^2 * h + G * psi) + T * force
  d = 1 + T*s
x = (T^2/4 * sum of G*r/d) / (1 + T^2/4 * sum of G*G/d)
for each mode:
  p2 = (r - x * G) / d
  q  = h + T/2 * p2
psi = psi + T/2 * sum of G * (p2 + p)
p = p2
output = sum over modes of shape(m, pickup) * q
```

Here `q` is the position and `p` the speed of each mode. A pluck at the point `e` sets `q` to the shape of a string pulled into a triangle there. Setting `a = 0` gives back the plain string.

### Why it cannot blow up

The scheme keeps a total of three squares: the speeds, the positions weighted by `w^2`, and `psi`. Damping can only lower it. The total cannot be negative as long as the highest mode satisfies `w < 2 / T`, which is the same condition as for the plain string and leaves room for every audible mode at common sample rates.[2] So the sound stays bounded whatever the settings do.

One fault needs care. Rounding and large steps let `psi` drift away from the true `sqrt(2 V)`, and it can even become negative, which was heard as a fast loss of overtones and as noise. Two cures are published: a limit on the slope that keeps `psi` from crossing zero,[4] and a small term that pulls it back toward its true value.[2]

## Collisions, plates and gongs

The same idea covers contacts. A collision stores energy only while two things press into each other, as a power of the depth, and its root is the extra number. A 2023 paper used this for the wires of a snare drum against its skin,[3] and another for a piano hammer whose hardness and mass can be changed while it plays.[5]

In a plate that is as thin as a gong, bending in one place pulls on the plate everywhere, and the modes are joined in threes. Stefan Bilbao and colleagues showed a gong model in 2023 that solves this directly and runs in real time on an ordinary processor, with the glides and crashes of the real instrument.[6]

## Cost

The step above needs about 20 multiplications for each mode and sample, against two or three for a plain decaying sine wave. The sums over all modes stand between two passes, but each pass itself works on all modes alike, which suits vector instructions.

*Speeds given in the sources*

| Model | Machine | Load |
|---|---|---|
| Harpsichord string, lowest notes (2025)[4] | not named | about 10% of one processor for each string |
| Hammer and string, up to 1,000 modes (2023)[5] | Intel i7-6700, MATLAB | under 75% of real time |
| Plate, 100 modes, full coupling (2025)[1] | large graphics card | about half of real time |

The number of modes decides the cost. A high note has few modes below the limit of hearing, and a low one has many. A string at 110 Hz has about 90 modes up to 10 kHz, and small speakers and soft tones need far fewer.

The scheme uses only basic arithmetic at run time, once the frequencies and shapes are computed, so it gives equal results wherever the additions are done in the same order ([[Floating-point determinism|Background/Floating-point determinism]]). A sum split over vector lanes must be split in the same way on every device.

## Fitting and learning

Because each step is plain arithmetic, the settings can be fitted to a recording with derivatives. Rodrigo Diaz and Mark Sandler did this in 2025 for a plucked guitar string and a struck plate, with a loss that includes a transport distance. The search was sensitive to its start and used 100 random starts for the nonlinear cases.[1] A 2026 preprint by Victor Zheleznov and colleagues keeps the exact linear part and lets a small network learn only the nonlinear pull. It learned from 60 simulated strings and then predicted others with different pitch and at a different sample rate, with an error of 0.03% over the first tenth of a second.[2]

## Limits

The models describe the string or the plate, not the body of the instrument, the air or the player. The simple self-stretching string leaves out waves that run along the wire, which add extra partials in low piano notes. Strong settings that sound good on a gong can sound harsh on a string. Comparisons with listeners are rare: the 2026 preprint reports informal listening only.[2]

## See also

- [[Plucked strings|Background/Plucked strings]]
- [[Sounds from physics|Background/Sounds from physics]]
- [[Fitting a synthesizer to a sound|Background/Fitting a synthesizer to a sound]]
- [[Voice budget|Background/Voice budget]]

## References

1. Diaz, R.; Sandler, M. (2025). ["Fast Differentiable Modal Simulation of Non-Linear Strings, Membranes, and Plates"](https://dafx25.dii.univpm.it/wp-content/uploads/2025/09/DAFx25_paper_35.pdf). *Proceedings of the 28th International Conference on Digital Audio Effects (DAFx25)*. 134–141.
2. Zheleznov, V.; Bilbao, S.; Wright, A.; et al. (2026). ["Stable Differentiable Modal Synthesis for Learning Nonlinear Dynamics"](https://arxiv.org/pdf/2601.10453). Preprint, not peer reviewed when read.
3. Ducceschi, M.; Hamilton, M.; Russo, R. (2023). ["Simulation of the snare-membrane collision in modal form using the scalar auxiliary variable (SAV) method"](https://dael.euracoustics.org/confs/fa2023/data/articles/000995.pdf). *Proceedings of the 10th Convention of the European Acoustics Association*. 2209–2215. doi:10.61782/fa.2023.0995.
4. Russo, R.; Webb, C. J.; Ducceschi, M.; et al. (2025). ["Convergence analysis and relaxation techniques for modal scalar auxiliary variable methods applied to nonlinear transverse string vibration"](https://doi.org/10.1121/2.0002073). *Proceedings of Meetings on Acoustics*. 56: 035007. doi:10.1121/2.0002073.
5. van Walstijn, M.; Bhanuprakash, A.; Chatziioannou, V. (2023). ["Tunable Collisions: Hammer-String Simulation with Time-Variant Parameters"](https://www.dafx.de/paper-archive/2023/DAFx23_paper_18.pdf). *Proceedings of the 26th International Conference on Digital Audio Effects (DAFx23)*. 1–8.
6. Bilbao, S.; Webb, C.; Wang, Z.; et al. (2023). ["Real-Time Gong Synthesis"](https://www.research.ed.ac.uk/en/publications/real-time-gong-synthesis/). *Proceedings of the 26th International Conference on Digital Audio Effects (DAFx23)*. 1–8.
