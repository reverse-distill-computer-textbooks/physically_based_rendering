# Physically Based Rendering: From Theory to Implementation

An independent study companion to the **fourth edition** by Matt Pharr, Wenzel Jakob, and Greg Humphreys (MIT Press, 2023; ISBN 9780262048026). The [authors' online table of contents](https://pbr-book.org/4ed/contents) and its linked section headings establish the order. These are original explanations, exercises, and experiments, not a redistribution of the book, its figures, or its renderer.

## Read locally

From the repository root:

```sh
python3 -m http.server 8000 --bind 127.0.0.1
```

Open <http://127.0.0.1:8000/> for chapter and section navigation, deep links, full-text search, and highlighted Python and Rust source previews. The reader loads its rendering libraries from a pinned CDN; the Markdown files and dependency-free labs can also be used directly. Start with the [reading map](chapters/start.md).

## Run the examples

```sh
for lab in hemisphere mixture; do
  python3 "code/python/$lab.py" || exit 1
  rustc --edition=2021 -D warnings -O "code/rust/$lab.rs" -o "/tmp/pbr-$lab" || exit 1
  "/tmp/pbr-$lab" || exit 1
done
```

- [Sampling the diffuse hemisphere](chapters/lab-hemisphere.md) verifies solid-angle PDFs, directions, and exact integrals.
- [Combining two sampling proposals](chapters/lab-mixture.md) verifies inverse CDFs and a multiple-importance-sampled integral.

Neither lab requires a GPU. These are numerical experiments, not alternative implementations of the textbook's full renderer. The [MIT license](LICENSE) applies only to original repository material.
