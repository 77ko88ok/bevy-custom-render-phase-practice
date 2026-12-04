**bevy_ecs > change_detection > params > Mut**

# Module: change_detection::params::Mut

## Contents

**Functions**

- [`map_unchanged`](#map_unchanged) - Maps to an inner value by applying a function to the contained reference, without flagging a change.
- [`reborrow`](#reborrow) - Returns a `Mut<>` with a smaller lifetime.

---

## bevy_ecs::change_detection::params::Mut::map_unchanged

*Function*

Maps to an inner value by applying a function to the contained reference, without flagging a change.

You should never modify the argument passed to the closure -- if you want to modify the data
without flagging a change, consider using [`DetectChangesMut::bypass_change_detection`] to make your intent explicit.

```
# use bevy_ecs::prelude::*;
# #[derive(PartialEq)] pub struct Vec2;
# impl Vec2 { pub const ZERO: Self = Self; }
# #[derive(Component)] pub struct Transform { translation: Vec2 }
// When run, zeroes the translation of every entity.
fn reset_positions(mut transforms: Query<&mut Transform>) {
    for transform in &mut transforms {
        // We pinky promise not to modify `t` within the closure.
        // Breaking this promise will result in logic errors, but will never cause undefined behavior.
        let mut translation = transform.map_unchanged(|t| &mut t.translation);
        // Only reset the translation if it isn't already zero;
        translation.set_if_neq(Vec2::ZERO);
    }
}
# bevy_ecs::system::assert_is_system(reset_positions);
```

```rust
fn map_unchanged<U, impl FnOnce(&mut T) -> &mut U>(self: Self, f: impl Trait) -> Mut<'w, U>
```



## bevy_ecs::change_detection::params::Mut::reborrow

*Function*

Returns a `Mut<>` with a smaller lifetime.
This is useful if you have `&mut
Mut
<T>`, but you need a `Mut<T>`.

```rust
fn reborrow(self: & mut Self) -> Mut<T>
```



