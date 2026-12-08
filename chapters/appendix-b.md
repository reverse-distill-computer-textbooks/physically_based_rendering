# Utilities

[Original appendix B](https://pbr-book.org/4ed/Utilities.html)

## B.1 Own the renderer lifecycle

Treat startup and shutdown as ownership boundaries for process-wide state. Options that affect logging, memory, or execution should be resolved before a worker begins, and shared resources should outlive their consumers.

[Reference section](https://pbr-book.org/4ed/Utilities/System_Startup,_Cleanup,_and_Options.html)

Make startup and shutdown explicit: parse configuration, initialize diagnostics and workers, perform rendering, then release resources after dependent work is done. Immutable option state avoids worker disagreements about the active run.

## B.2 Centralize numerical primitives

Reusable math utilities are part of numerical correctness. State which identities must hold exactly, which tolerate rounding, and which require an explicit domain or fallback before importing a routine into a renderer.

[Reference section](https://pbr-book.org/4ed/Utilities/Mathematical_Infrastructure.html)

A renderer repeatedly computes intersections and PDFs close to difficult numerical boundaries. Small tested routines with documented precision and domain assumptions prevent inconsistent fixes in each caller.

### B.2.1 Make scalar arithmetic assumptions explicit

Min, max, clamp and fused operations look interchangeable until NaNs, signed zero or rounding matter. Choose policy deliberately; a fused multiply-add rounds once but is not bit-identical to separate operations.

### B.2.2 Exploit known exponents

Reuse powers by squaring and evaluate polynomials with Horner’s rule or grouped evaluation where useful. Horner limits multiplications, but parallel formulations may shorten the dependency chain.

### B.2.3 Treat angular functions as domain-sensitive

For normalized vectors, a dot product can round just outside [−1,1]. Clamp before inverse cosine when that domain error is only rounding; avoid hiding large errors caused by invalid geometry.

### B.2.4 Preserve small differences

Use log1p(x) for log(1+x) and expm1(x) for exp(x)−1 when x is tiny. Ordinary composition can round the intermediate to one and lose the signal entirely.

### B.2.5 Approximate only on a known range

Special functions such as erf can require approximation and separate tail handling. Validate absolute error near zeros and relative error where a small nonzero probability matters.

### B.2.6 Search monotone boundaries

Binary search for adjacent entries straddling a key, then clamp to a valid interpolation segment. Specify how duplicate values and out-of-range points are handled; table monotonicity is a precondition.

### B.2.7 Use bits for structural operations

Power-of-two rounding and leading-zero counts speed allocation and indexing. Validate zero and overflow cases. Morton indexing interleaves coordinate bits so neighboring lattice points often share code prefixes, improving spatial grouping without guaranteeing nearest-neighbor order.

### B.2.8 Separate hash mixing and permutation

A deterministic mixer can scramble keys for lookup or seeding; a permutation must also be bijective over the target domain. Test for duplicate mappings when claiming a shuffle visits every sample exactly once.

### B.2.9 Keep the rounding residual

An error-free sum transformation returns a rounded sum and a residual that together represent the exact sum under its floating-point assumptions. This is a tool for cancellation-sensitive expressions, not immunity to overflow or arbitrary compiler reassociation.

### B.2.10 Bracket a zero before iterating

A sign-changing bracket gives a safe interval for a continuous root. Newton steps are fast near suitable roots, while bisection preserves the bracket when a derivative is tiny or the proposed step escapes.

### B.2.11 Update variance without subtracting huge squares

Keep count, running mean and accumulated squared deviations; update the latter using deviations before and after the new mean. This avoids catastrophic cancellation for small variations around a large offset. Use the correct n or n−1 divisor for the statistic.

### B.2.12 Apply square transforms consistently

Choose vector and multiplication conventions, then test composition on a known point. Inversion can fail or amplify noise near singularity; report that instead of trusting a numerically useless result.

### B.2.13 Evaluate and subdivide Bézier curves

Repeated interpolation in de Casteljau’s algorithm gives both the curve point and control points of subdivided pieces. Use subdivision for adaptive geometry and remember that a control point need not lie on the curve.

### B.2.14 Make pseudo-random streams reproducible

Choose a seed and stream identifier intentionally, especially when parallel work is reordered. Test sequence setup and float conversion separately so outputs do not accidentally include one when a half-open interval is required.

### B.2.15 Bound rather than guess numerical error

Carry inclusive lower and upper values and round operations outward to contain all possible exact results. For multiplication check endpoint products; division by intervals containing zero needs special treatment.

## B.3 Design diagnostics for long-running jobs

User-facing diagnostics should identify the stage and item at fault without burying the useful signal in progress messages. Keep human display policy separate from the operations that compute images.

[Reference section](https://pbr-book.org/4ed/Utilities/User_Interaction.html)

Separate human-facing errors, developer diagnostics and progress. A failed file operation should identify the path and operation; a progress report should not interfere with machine-readable output.

### B.3.1 Resolve files with explicit context

Relative assets should resolve against a known scene or search path, not an accidental current directory. Treat open failure separately from an empty file and preserve useful location context.

### B.3.2 Separate bytes, code points and paths

UTF-8 uses a variable number of bytes per code point. Avoid splitting arbitrary paths by display-character counts, and perform the platform’s required conversion at its interface boundary.

### B.3.3 Format output with a stable contract

Use typed formatting and explicit precision. Keep machine-facing numbers locale-stable, and prefer concise text for repeated diagnostics.

### B.3.4 Tie failures to their source

Attach file and line information to parse or validation errors and distinguish recoverable optional features from failures that invalidate the scene.

### B.3.5 Limit diagnostic traffic

Use severity levels and avoid synchronously logging every sample. Excessive I/O can obscure timing measurements and overwhelm the original symptom.

### B.3.6 Separate assertions from input checks

Assertions defend internal invariants and may vanish in some builds. Invalid user input needs a real error path regardless of optimization mode.

### B.3.7 Display intermediates without blocking

A live preview can expose bad exposure or missing geometry early. Throttle updates and use snapshots or double buffering so display and rendering do not race on incomplete output.

### B.3.8 Report meaningful units of work

Completed tiles or samples can track progress; an ETA from uneven tiles is inherently noisy. Aggregate updates at a lower rate than individual pixel or sample work.

## B.4 Fit data layout to lifetime and access

Container and allocation choices change object lifetimes and memory traffic. Match the ownership and allocation scheme to the duration of the data, especially across CPU workers or device transfers.

[Reference section](https://pbr-book.org/4ed/Utilities/Containers_and_Memory_Management.html)

Different containers optimize indexing, deduplication or locality. Choose layout for the hot traversal and use ownership rules that still work when rendering spans multiple threads.

### B.4.1 Flatten a two-dimensional index

A rectangular image tile can use a contiguous row-major array with an explicit stride. Test nonzero origins and padded rows to distinguish logical width from memory stride.

### B.4.2 Share equivalent immutable values

Interning canonicalizes repeated inputs and lets identical values share storage and stable identity. Use equality to resolve hash collisions; a mutable interned value can break all users’ assumptions.

### B.4.3 Represent alternatives deliberately

An explicit finite type collection enables specialization and shared processing. Use a variant-like mechanism when alternatives are known at build time; account for dispatch and layout costs.

### B.4.4 Tag a reference’s concrete type

A tagged pointer couples an object reference with type metadata to support dispatch. If bits are packed, prove alignment and representation assumptions; otherwise keep an explicit discriminator.

### B.4.5 Look up sampled volumes

A sampled 3D grid trades memory for predictable interpolation. Trilinear lookup combines eight neighboring cells; choose a boundary rule and distinguish index from world coordinates.

### B.4.6 Allocate transient state by phase

A scratch arena avoids individual frees for many short-lived allocations. Reset only when nothing still refers to the storage. Thread-local arenas avoid synchronization but multiply peak memory.

## B.5 Manage pixels and their interpretation together

An image buffer couples sample values with extent, channel interpretation, and color encoding. If two buffers disagree, identify which convention differs before averaging, copying, or saving their pixels.

[Reference section](https://pbr-book.org/4ed/Utilities/Images.html)

Channel names, color encoding, dimensions and metadata are part of an image’s meaning. Preserve them deliberately when changing the underlying buffer.

### B.5.1 Address pixels with explicit channels

Select a pixel and component by its coordinate and channel semantics. Alpha is not a fourth color primary, and non-color quantities such as normals need different transforms.

### B.5.2 Run whole-image operations in the right domain

Apply exposure in linear-light space and preserve relevant metadata when cropping or restructuring data. Track out-of-bounds policy in operations that sample neighbors.

### B.5.3 Choose an image format for the data

Floating-point output preserves HDR values for further processing, while byte formats suit display after encoding. Read metadata and do not assume byte values are linear light.

### B.5.4 Filter before shrinking

Downsampling should attenuate detail beyond the new sampling rate. Choose a reconstruction filter and edge policy; naive nearest sampling produces moiré and discards thin features.

### B.5.5 Precompute filtered scales

An image pyramid makes approximate footprint filtering fast by storing successively coarser versions. Choose or blend levels according to footprint; isotropic levels alone do not resolve strong directional anisotropy.

### B.5.6 Decode before doing light arithmetic

Encoding maps between stored values and a linear response. Decode display-encoded RGB before computing averages or illumination and encode only at the appropriate output boundary.

## B.6 Partition independent work first

Parallelism changes the order in which samples, writes, and reductions happen. Match granularity to workload and state who owns each output region so added workers preserve correctness.

[Reference section](https://pbr-book.org/4ed/Utilities/Parallelism.html)

Parallel computation pays for scheduling and coordination. Give each task independent output where possible; reduce partial results after the tasks finish.

### B.6.1 Prevent conflicting access

Read-only sharing is normally safe; concurrent unsynchronized writes, or reads and writes of the same mutable state, are not. Protect invariants with a lock or structure ownership to remove sharing.

### B.6.2 Understand atomic accumulation limits

Atomic updates prevent lost increments when several workers add to a value. Floating-point results may still change with addition order, and contention on one location can dominate runtime.

### B.6.3 Keep coherence traffic off the hot path

Writes to nearby counters can fight for the same cache line even if their addresses differ. Give frequently written counters separate lines or aggregate by worker, and choose memory ordering for the required synchronization.

### B.6.4 Reuse workers and size jobs sensibly

A thread pool keeps workers alive and assigns work units dynamically. Tiny tasks waste scheduling time; huge tasks can strand cores when a few expensive units remain.

### B.6.5 Chunk iteration spaces

A chunked parallel loop distributes contiguous index ranges, often improving locality. Test the final partial chunk and check that each index is visited once.

### B.6.6 Track the lifetime of background work

Asynchronous jobs let a caller do other work before waiting for the result. Define exception propagation and ensure captured state remains valid until completion.

### B.6.7 Keep per-worker state local

Per-thread scratch storage, RNGs or counters avoid synchronization during hot loops. Merge at a synchronization point and do not assume task-to-worker mapping is fixed across runs.

## B.7 Instrument the cost you need to explain

A good counter answers a concrete performance question. Collect measurements that distinguish wasted attempts from useful work, then normalize by the number of samples or intersections relevant to the comparison.

[Reference section](https://pbr-book.org/4ed/Utilities/Statistics.html)

Counts, distributions and memory totals help identify expensive stages. Record denominators such as camera paths or intersected rays, or a raw total can mislead across different scenes.

### B.7.1 Aggregate without serializing every event

Update private counters on each worker, then merge them at defined points. Read coherent snapshots and keep instrumentation lightweight enough not to distort the workload.

## Worked check

Two workers each process 20 tiles. They update private counts of 120 and 80 surviving paths. What gives paths per tile, and why not divide the total by two?

Merge to 200 paths and divide by 40 tiles to get 5 paths/tile. Dividing by two gives paths per worker, a different measure.
