# Preface

## Make the renderer comprehensible end to end

A graphics course can explain an isolated lighting equation long before showing where its inputs come from. This book’s implementation-centered approach makes those dependencies visible. Read a narrow path across components before trying to learn each in isolation: camera, intersection, scattering, sampler, estimator, film.

## What changed across editions

Track features by the questions they introduced. Replacing one representation can change other contracts: spectral data require a different interface from display RGB, and GPU execution changes scheduling and memory design. Use the fourth edition as the reference for implementation contracts rather than assuming an older edition’s examples run unchanged.

## Practical reading routine

For any new component, write down its inputs and expected invariants, then validate a small numerical case. Keep a local glossary for the same symbol when it is used in different measures or coordinate spaces.

## Worked check

**Question:** An image is unexpectedly dark. Should you first adjust output exposure or inspect the path estimator?

**Answer:** Compare raw values against a hand-predicted one-light test first. A good numerical estimate with poor presentation points toward exposure or encoding. A wrong estimate calls for examining sample density, visibility, and scattering before adjusting presentation. That separation makes the next test diagnostic.
