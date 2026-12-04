**bevy_math > rects > rect > Rect**

# Module: rects::rect::Rect

## Contents

**Functions**

- [`is_empty`](#is_empty) - Check if the rectangle is empty.

---

## bevy_math::rects::rect::Rect::is_empty

*Function*

Check if the rectangle is empty.

# Examples

```
# use bevy_math::{Rect, Vec2};
let r = Rect::from_corners(Vec2::ZERO, Vec2::new(0., 1.)); // w=0 h=1
assert!(r.is_empty());
```

```rust
fn is_empty(self: &Self) -> bool
```



