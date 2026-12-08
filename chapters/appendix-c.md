# Processing the Scene Description

[Original appendix C](https://pbr-book.org/4ed/Processing_the_Scene_Description.html)

## C.1 Convert syntax before building objects

Keep lexical rules separate from the scene grammar. Tokenization decides where a string or number ends, while parsing decides which statement may occur at a given location and what arguments it consumes.

[Reference section](https://pbr-book.org/4ed/Processing_the_Scene_Description/Tokenizing_and_Parsing.html)

Tokenization separates quoted values, directives and brackets; parsing checks how those tokens compose. Track the originating file and line, preserve include context, and report missing delimiters without treating them as shape errors.

## C.2 Keep author input as scene descriptions

Because declarations are stateful, scene processing needs a defined environment that travels with each object description. Scope transformations and rendering attributes explicitly so their effects do not leak into unrelated objects.

[Reference section](https://pbr-book.org/4ed/Processing_the_Scene_Description/Managing_the_Scene_Description.html)

Intermediate records keep source information and let validation occur before allocating render objects. Separate parsing from final object construction so diagnostics remain about the source scene.

### C.2.1 Represent objects as typed records

A scene entity can pair a type name and parameter set with its placement and source location. Snapshot the relevant state at declaration so later directives cannot change an earlier record.

### C.2.2 Validate parameters through typed queries

Resolve numeric, string and other typed parameters with explicit defaults. Report incorrect types and unused parameters to catch author mistakes instead of silently creating plausible but wrong objects.

### C.2.3 Maintain transform and attribute context

Maintain current transformation state separately from built geometry; be consistent about composition order and the coordinate frame of each directive. At a hierarchical scope boundary, save and restore transforms and inheritable attributes together so local settings cannot leak to sibling objects.

### C.2.4 Emit scene records at directives

Shape and light directives capture the active attributes and parameters rather than retaining references to mutable parser state. Defer resolving dependencies until the necessary definitions exist, or enforce a documented order.

## C.3 Instantiate a validated scene graph

The parsed scene description is not yet a working renderer. Object creation resolves references, validates parameters, and builds the concrete representations needed by tracing and shading.

[Reference section](https://pbr-book.org/4ed/Processing_the_Scene_Description/BasicScene_and_Final_Object_Creation.html)

Build resources in dependency order: named image or texture data before materials that use them, then geometry and acceleration structures where needed. Report missing references explicitly; retain the original source location of the reference.

## C.4 Extend both construction and validation

Adding a new object means agreeing with the parser, factory, and runtime interface about its name and behavior. Start with the smallest accepted scene and verify that an invalid parameter fails at the appropriate stage.

[Reference section](https://pbr-book.org/4ed/Processing_the_Scene_Description/Adding_New_Object_Implementations.html)

Add the implementation and factory mapping, define required and optional parameters, and test both a working scene and an invalid parameter case. Document defaults, units and supported execution paths.

## Worked check

The persistent translation moves an object origin to x=5. A scoped directive translates it an additional +2 before declaring object A, then exits the scope and declares object B. Where should the two records place their origins?

A snapshots x=7; B snapshots x=5. Two sibling records that both give x=5 likely retained mutable parser state instead of snapshotting it.
