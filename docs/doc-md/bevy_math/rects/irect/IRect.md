**bevy_math > rects > irect > IRect**

# Module: rects::irect::IRect

## Contents

**Functions**

- [`is_empty`](#is_empty) - Check if the rectangle is empty.

---

## bevy_math::rects::irect::IRect::is_empty

*Function*

Check if the rectangle is empty.

# Examples

```
# use bevy_math::{IRect, IVec2};
let r = IRect::from_corners(IVec2::ZERO, IVec2::new(0, 1)); // w=0 h=1
assert!(r.is_empty());
```

```rust
fn is_empty(self: &Self) -> bool
```



