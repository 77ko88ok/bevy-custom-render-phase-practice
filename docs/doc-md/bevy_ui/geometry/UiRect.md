**bevy_ui > geometry > UiRect**

# Module: geometry::UiRect

## Contents

**Functions**

- [`new`](#new) - Creates a new [`UiRect`] from the values specified.

---

## bevy_ui::geometry::UiRect::new

*Function*

Creates a new [`UiRect`] from the values specified.

# Example

```
# use bevy_ui::{UiRect, Val};
#
let ui_rect = UiRect::new(
    Val::Px(10.0),
    Val::Px(20.0),
    Val::Px(30.0),
    Val::Px(40.0),
);

assert_eq!(ui_rect.left, Val::Px(10.0));
assert_eq!(ui_rect.right, Val::Px(20.0));
assert_eq!(ui_rect.top, Val::Px(30.0));
assert_eq!(ui_rect.bottom, Val::Px(40.0));
```

```rust
fn new(left: Val, right: Val, top: Val, bottom: Val) -> Self
```



