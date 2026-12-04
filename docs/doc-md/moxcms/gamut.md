**moxcms > gamut**

# Module: gamut

## Contents

**Functions**

- [`filmlike_clip`](#filmlike_clip) - Soft clipping out-of-bounds values in S-curve

---

## moxcms::gamut::filmlike_clip

*Function*

Soft clipping out-of-bounds values in S-curve

Works only on highlights, negative values are skipped

```rust
fn filmlike_clip(rgb: crate::Rgb<f32>) -> crate::Rgb<f32>
```



