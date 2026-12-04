**bevy_state > reflect > ReflectState**

# Module: reflect::ReflectState

## Contents

**Functions**

- [`reflect`](#reflect) - Gets the value of this [`States`] type from the world as a reflected reference.

---

## bevy_state::reflect::ReflectState::reflect

*Function*

Gets the value of this [`States`] type from the world as a reflected reference.

```rust
fn reflect<'a>(self: &Self, world: &'a World) -> Option<&'a dyn Reflect>
```



