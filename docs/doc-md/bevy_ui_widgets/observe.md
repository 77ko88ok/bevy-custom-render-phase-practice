**bevy_ui_widgets > observe**

# Module: observe

## Contents

**Structs**

- [`AddObserver`](#addobserver) - Helper struct that adds an observer when inserted as a [`Bundle`].

**Functions**

- [`observe`](#observe) - Adds an observer as a bundle effect.

---

## bevy_ui_widgets::observe::AddObserver

*Struct*

Helper struct that adds an observer when inserted as a [`Bundle`].

**Generic Parameters:**
- E
- M
- I

**Trait Implementations:**

- **DynamicBundle**
  - `fn get_components<impl FnMut(bevy_ecs::component::StorageType, bevy_ecs::ptr::OwningPtr<'_>)>(ptr: bevy_ecs::ptr::MovingPtr<Self>, _func: & mut impl Trait)`
  - `fn apply_effect(ptr: bevy_ecs::ptr::MovingPtr<mem::MaybeUninit<Self>>, entity: & mut bevy_ecs::world::EntityWorldMut)`
- **Bundle**
  - `fn get_component_ids(_components: &bevy_ecs::component::Components) -> impl Trait`



## bevy_ui_widgets::observe::observe

*Function*

Adds an observer as a bundle effect.

```rust
fn observe<E, M, I>(observer: I) -> AddObserver<E, M, I>
```



