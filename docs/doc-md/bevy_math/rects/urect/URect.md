**bevy_math > rects > urect > URect**

# Module: rects::urect::URect

## Contents

**Functions**

- [`is_empty`](#is_empty) - Check if the rectangle is empty.

---

## bevy_math::rects::urect::URect::is_empty

*Function*

Check if the rectangle is empty.

# Examples

```
# use bevy_math::{URect, UVec2};
let r = URect::from_corners(UVec2::ZERO, UVec2::new(0, 1)); // w=0 h=1
assert!(r.is_empty());
```

```rust
fn is_empty(self: &Self) -> bool
```



