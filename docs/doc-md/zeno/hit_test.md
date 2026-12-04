**zeno > hit_test**

# Module: hit_test

## Contents

**Structs**

- [`HitTest`](#hittest) - Builder for configuring and executing a hit test.

---

## zeno::hit_test::HitTest

*Struct*

Builder for configuring and executing a hit test.

**Generic Parameters:**
- 'a
- 's
- D

**Methods:**

- `fn new(data: D) -> Self` - Creates a new hit test builder for the specified path data.
- `fn with_scratch(data: D, scratch: &'s  mut Scratch) -> Self` - Creates a new hit test builder for the specified path data and scratch memory.
- `fn style<impl Into<Style<'a>>>(self: & mut Self, style: impl Trait) -> & mut Self` - Sets the style of the path.
- `fn transform(self: & mut Self, transform: Option<Transform>) -> & mut Self` - Sets the transformation matrix of the path.
- `fn threshold(self: & mut Self, threshold: u8) -> & mut Self` - Sets the threshold value for determining whether a hit test registers.
- `fn test<impl Into<Point>>(self: &Self, point: impl Trait) -> bool` - Returns true if the specified point is painted by the path.



