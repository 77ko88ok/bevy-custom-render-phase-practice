**swash > scale > ScaleContext**

# Module: scale::ScaleContext

## Contents

**Functions**

- [`builder`](#builder) - Creates a new builder for constructing a scaler with this context

---

## swash::scale::ScaleContext::builder

*Function*

Creates a new builder for constructing a scaler with this context
and the specified font.

```rust
fn builder<'a, impl Into<FontRef<'a>>>(self: &'a  mut Self, font: impl Trait) -> ScalerBuilder<'a>
```



