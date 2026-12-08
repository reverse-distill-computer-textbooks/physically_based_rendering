# Sampling Algorithms

[Original appendix A](https://pbr-book.org/4ed/Sampling_Algorithms.html)

## A.1 Constant-time discrete draws

The alias table moves work from repeated draws to preprocessing. It pays when many draws share one fixed set of discrete weights; a new weight vector may require rebuilding the table.

[Reference section](https://pbr-book.org/4ed/Sampling_Algorithms/The_Alias_Method.html)

Scale each of n probabilities by n. Pair an underfull column with an overfull one; make up the former’s deficit using the latter’s outcome, then update the donor’s residual mass. Draw a uniform column and compare a uniform threshold against its retained fraction. This pays linear setup to make repeated draws constant-time; rebuild if probabilities change.

## A.2 Replace a retained sample online

Reservoirs keep a compact selection from a sequence whose total length may not be known. Distinguish maintaining a simple sample of the stream from maintaining a weighted sample with the probability needed by an estimator.

[Reference section](https://pbr-book.org/4ed/Sampling_Algorithms/Reservoir_Sampling.html)

For a single uniform reservoir, replace the retained item at step k with probability 1/k. An earlier retained item survives with probability (k−1)/k, preserving equal probability. For a single weighted selection replace with probability w/W, where W includes the new weight. Skip zero weights and handle empty or all-zero input explicitly.

## A.3 Reject against a valid envelope

Rejection sampling trades a cheap proposal and a valid envelope for the absence of an invertible target CDF. A loose envelope costs repeated attempts; an invalid one can distort the distribution.

[Reference section](https://pbr-book.org/4ed/Sampling_Algorithms/The_Rejection_Method.html)

If proposal density g and constant M satisfy f≤Mg everywhere, draw x from g and retain it with probability f(x)/(Mg(x)). Retained samples have density proportional to f. Tighten the envelope to avoid wasted draws; never estimate a bound from a few test points and silently clamp violations.

## A.4 Map uniform numbers into scalar samples

To draw from a one-dimensional function, first say how it is represented and over which interval it is normalized. A table of bins turns the integral and inverse probabilities into a problem about discrete masses and conditional positions.

[Reference section](https://pbr-book.org/4ed/Sampling_Algorithms/Sampling_1D_Functions.html)

Sampling by inverse CDF converts u in [0,1) into the smallest x attaining the required mass. A matching density evaluation is essential for weighted estimators. Account for normalization and the measure before interchanging samplers.

### A.4.1 Triangular mass for filtering

A symmetric unit-width-radius tent has density 1−

### A.4.2 Waiting times on a half-line

For rate λ>0, write the exponential inverse as −log1p(−u)/λ for a uniform u below one. The log1p form retains accuracy near zero; guard the upper endpoint.

### A.4.3 Normal samples and representation

Box–Muller transforms two independent uniforms into two independent standard normals using a radial square root of a negative logarithm and a uniform angle. Scaling and shifting give the requested spread and mean. Avoid a zero input to log and distinguish variance from standard deviation.

### A.4.4 Invert a sigmoid

A logistic quantile is μ+s[log(u)−log1p(−u)]. Unlike a normal, the logistic has a simple inverse and heavier tails; clamp or reject endpoints before evaluating the logs.

### A.4.5 Condition on a bounded interval

If F is the original CDF, map u into [F(a),F(b)] before inversion to sample a truncated distribution. Divide the old density by F(b)−F(a) within the interval. For tiny tail probabilities use numerically stable tail formulas.

### A.4.6 Numerically invert monotone mass

When no elementary inverse exists, bracket the target and narrow it with bisection or safeguarded Newton steps. A zero derivative can defeat unguarded Newton iteration. Define which inverse convention to use on plateaus.

### A.4.7 Tabulate a density in bins

Accumulate each bin’s height times width into a CDF. Locate the selected bin, then rescale the consumed fraction to a position inside it. Empty bins must not be selected or used as divisors.

## A.5 Sample against the correct geometric measure

A multivariate table can be sampled using a marginal and a conditional rather than flattening all dimensions into one index. Each density factor must refer to the same coordinate system before their product is used.

[Reference section](https://pbr-book.org/4ed/Sampling_Algorithms/Sampling_Multidimensional_Functions.html)

A square of uniforms is only an input domain. The map’s local area or solid-angle scaling determines its output density. Often one first draws a marginal, then a conditional.

### A.5.1 Transform a square to a disk

For uniform disk area, use radius √u and angle 2πv; r=u would overpopulate the center. A concentric map is useful when the shape of neighborhoods in stratified samples matters.

### A.5.2 Choose height, not polar angle

Uniform full-sphere directions use z=1−2u and azimuth 2πv; for the upper hemisphere use z=u. The respective densities are 1/(4π) and 1/(2π) per steradian. Uniform polar angle instead crowds the poles.

### A.5.3 Project a disk onto a hemisphere

Lift a uniform disk sample to z=√max(0,1−x²−y²); foreshortening makes the density z/π per steradian. Useful for diffuse transport, where the geometric cosine already weights the integrand.

### A.5.4 Restrict a solid-angle distribution

With cone angle θmax, draw z uniformly between cos θmax and one and choose azimuth uniformly. Normalize by the solid angle 2π(1−cos θmax). Rotate the local direction into the cone’s frame.

### A.5.5 Sample an image-shaped table

Build a marginal over rows from their total mass, then one conditional across columns per row. Their product gives the joint density. When sampling an environment map, handle the transformation from image coordinates to solid angle separately.

### A.5.6 Limit draws to a clipped window

Partial cells on the boundary contribute their height times overlapped area; whole-cell values cannot substitute for overlap. Recompute or query the conditional mass of the window, normalize for that window, and define a fallback for zero mass.

## Worked check

A proposal is uniform on [0,1]; target density is 2x and envelope M=2. What fraction is accepted, and what fraction of accepted samples are above 0.5?

Acceptance is the average of x, namely 1/2. Conditional mass above 0.5 is 1−(0.5)²=3/4.
