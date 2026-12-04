**bevy_input_focus > InputFocus**

# Module: InputFocus

## Contents

**Functions**

- [`set`](#set) - Set the entity with input focus.

---

## bevy_input_focus::InputFocus::set

*Function*

Set the entity with input focus.

When spawning entities, you may want to use the [`AutoFocus`] component instead,
which will automatically set focus to the entity when it is spawned.

This is particularly useful when working with bsn! scenes, where spawning may be delayed.

```rust
fn set(self: & mut Self, entity: Entity, cause: FocusCause)
```



