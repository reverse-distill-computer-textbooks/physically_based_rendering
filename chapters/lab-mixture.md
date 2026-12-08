# Lab: Combine two sampling proposals

## A case with a closed-form reference

On [0,1], integrate f(x) = x² + (1−x)⁴. Both tails matter and the exact answer is 1/3 + 1/5 = 8/15. Sample the right-biased density p₀ = 2x and the left-biased density p₁ = 2(1−x). Their CDFs are x² and x(2−x). The inverse of the second CDF can be evaluated as u/(1 + sqrt(1−u)) to avoid a subtraction near u = 0.

## Use the mixture denominator

For proposal proportions a and 1−a, the combined density m = a p₀ + (1−a) p₁ is positive on the interval, including at each end. A contribution selected at x is f(x)/m(x). The code uses equal sample counts from both proposals for a deterministic test, so it explicitly multiplies their separate averages by a and 1−a. If sampling a proposal randomly with probabilities a and 1−a instead, no extra factor appears outside its contribution.

- [Python example](../code/python/mixture.py)
- [Rust example](../code/rust/mixture.rs)

## Diagnose two common errors

Dividing by only the generating proposal while also applying a mixture balance weight inconsistently can lose or double-count part of the integral. Also, densities must describe the same variable with respect to the same measure before they are added. An area-light sampling density and a material density per unit solid angle cannot be mixed until one is transformed.

Each implementation evaluates 98,304 samples over three mixtures, checks each inverse CDF, and compares each estimate with 8/15. It also checks that endpoint support is maintained and that the equal mixture density is one. The tolerances measure deterministic grid convergence in this example, not random confidence intervals.

See [estimator efficiency](02.md) and [surface transport](13.md).
