# How to read this companion

This guide follows the fourth edition of *Physically Based Rendering*. Use it to connect an image artifact or a debugging symptom to a mathematical assumption you can test.

## Trace four questions

1. **What did you sample, and with respect to what measure?** Begin with [Monte Carlo integration](02.md) and [sampling and reconstruction](08.md). Then run the [diffuse hemisphere lab](lab-hemisphere.md). If your PDF is in inverse square meters but your estimator is written in solid angle, change variables before comparing the two.
2. **What is the ray allowed to hit?** Read [geometry and transformations](03.md), [shapes](06.md), and [intersection acceleration](07.md). Try to explain why a normal and a point do not use the same geometric transformation, and why a box hit is only evidence to continue traversal.
3. **How much light arrives?** Follow [radiometry](04.md), [reflection](09.md), [sources](12.md), and [surface transport](13.md). Run the [proposal mixture lab](lab-mixture.md) to see how the common PDF keeps two sampling strategies from double-counting an integral.
4. **Where did the light go?** Read [volume scattering](11.md) and [volume transport](14.md). Separate attenuation that removes light from one ray from scattering that adds light from other directions.

## Keep a small reference scene

Build understanding with one white matte surface, a uniform environment, and no participating medium. Only add one new effect after the image agrees with an analytic prediction. If a discrepancy appears, log the measured density, geometry term, and throughput before changing the implementation.

The [Preface](preface.md) explains the book's approach. For a systems perspective, finish with [GPU wavefront rendering](15.md) and [the retrospective](16.md).
