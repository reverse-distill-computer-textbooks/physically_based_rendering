# References and code navigation

## Follow the authors' sources

The [fourth edition's bibliography](https://pbr-book.org/4ed/References) is the starting point for tracing an algorithm to the research paper or prior text that introduced it. Search there for a technique after identifying the problem it solves. Prefer the original derivation when reproducing a claim about accuracy, convergence, or cost.

## Distinguish implementation from concept

When the book shows a named literate-programming fragment, find it in the [fragment index](https://pbr-book.org/4ed/Index_of_Fragments). To follow a type, function, or data member, use the [identifier index](https://pbr-book.org/4ed/Index_of_Identifiers). The authors' [pbrt-v4 repository](https://github.com/mmp/pbrt-v4) contains the complete upstream implementation. None of those indexes or implementations is reproduced in this guide.

## A practical source-reading exercise

Find an implementation detail that your first derivation omitted, such as an interface's boundary convention or a numerical guard. Record the input that makes it matter, then write a one-case test before modifying any code. Compare the result with the assumptions in the [reading map](start.md).
