**swash > shape > ShapeContext**

# Module: shape::ShapeContext

## Contents

**Functions**

- [`builder`](#builder) - Creates a new builder for constructing a shaper with this context

---

## swash::shape::ShapeContext::builder

*Function*

Creates a new builder for constructing a shaper with this context
and the specified font.

```rust
fn builder<'a, impl Into<FontRef<'a>>>(self: &'a  mut Self, font: impl Trait) -> ShaperBuilder<'a>
```



