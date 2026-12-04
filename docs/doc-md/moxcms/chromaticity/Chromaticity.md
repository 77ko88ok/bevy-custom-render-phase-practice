**moxcms > chromaticity > Chromaticity**

# Module: chromaticity::Chromaticity

## Contents

**Functions**

- [`to_xyz`](#to_xyz) - Converts this chromaticity (`x`, `y`) to a tristimulus [`Xyz`] value,

---

## moxcms::chromaticity::Chromaticity::to_xyz

*Function*

Converts this chromaticity (`x`, `y`) to a tristimulus [`Xyz`] value,
normalized such that `y = 1.0`.

```rust
fn to_xyz(self: &Self) -> Xyz
```



