# Lab: Sampling the diffuse hemisphere

## Why cosine weighting helps

A Lambertian surface reweights incoming radiance by the cosine relative to the surface normal. For a constant environment and a unit hemisphere, the direct integral of that cosine is π. Uniform directions produce different contributions at different angles; matching the probability density to the cosine makes each contribution exactly π. That zero-variance result belongs to this integral, not to every Lambertian scene.

![In a y-up cross section of the hemisphere, the polar angle from the normal identifies height z, with solid-angle density rising as z increases.](../images/sampling-hemisphere.svg)

## Compute the direction and its PDF

Use the local z axis as the surface normal. In polar coordinates, substitute z = cos(θ); azimuth spans 2π and the unsigned solid-angle element becomes dz dφ. A uniform hemisphere has height CDF F(z) = z. A cosine-weighted hemisphere has height CDF F(z) = z². Use z = u or z = sqrt(u), respectively, and sample φ uniformly in both cases. The PDFs per unit solid angle are 1/(2π) and z/π. A height PDF would integrate out φ and is not interchangeable with either one.

- [Python example](../code/python/hemisphere.py)
- [Rust example](../code/rust/hemisphere.rs)

## Check the result

Each implementation generates 8,192 directions on deterministic strata and checks the unit norm, hemisphere sign, and inverse CDF. For k = 1 through 4, both estimates of the integral of z^k are compared with 2π/(k+1). The cosine-weighted mean of z must approach 2/3. The samples are deterministic and verify these moments; this is not a general statistical test of the joint azimuth/height distribution.

Try a function that is bright only in a thin grazing band. Cosine weighting still covers it away from the boundary, but it may waste more samples than a proposal that takes the incident radiance into account.

See [Monte Carlo integration](02.md) and [reflection](09.md).
