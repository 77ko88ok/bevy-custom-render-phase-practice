**zeno > scratch**

# Module: scratch

## Contents

**Structs**

- [`Scratch`](#scratch) - Scratch memory for reusable heap allocations.

---

## zeno::scratch::Scratch

*Struct*

Scratch memory for reusable heap allocations.

**Methods:**

- `fn new() -> Self` - Creates a new scratch memory context.
- `fn apply<'a, impl PathData, impl Into<Style<'a>>, impl PathBuilder>(self: & mut Self, data: impl Trait, style: impl Trait, transform: Option<Transform>, sink: & mut impl Trait) -> Fill` - Applies the style and transform to the path and emits the result to the specified sink.
- `fn bounds<'a, impl PathData, impl Into<Style<'a>>>(self: & mut Self, data: impl Trait, style: impl Trait, transform: Option<Transform>) -> Bounds` - Computes the bounding box of the path.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



