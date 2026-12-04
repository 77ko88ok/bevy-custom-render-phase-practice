**bevy_ecs > change_detection > params > ContiguousComponentTicksRef**

# Module: change_detection::params::ContiguousComponentTicksRef

## Contents

**Functions**

- [`is_added_iter`](#is_added_iter) - Returns an iterator where the i-th item corresponds to whether the i-th component was
- [`is_changed_iter`](#is_changed_iter) - Returns an iterator where the i-th item corresponds to whether the i-th component was

---

## bevy_ecs::change_detection::params::ContiguousComponentTicksRef::is_added_iter

*Function*

Returns an iterator where the i-th item corresponds to whether the i-th component was
marked as added. If the value equals [`prim@true`], then the component was added.

# Example
```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct A(pub i32);

fn some_system(mut query: Query<Ref<A>>) {
    for a in query.contiguous_iter().unwrap() {
        let (a_values, a_ticks) = ContiguousRef::split(a);
        for (value, is_added) in a_values.iter().zip(a_ticks.is_added_iter()) {
            if is_added {
                // do something
            }
        }
    }
}
```

```rust
fn is_added_iter(self: &Self) -> impl Trait
```



## bevy_ecs::change_detection::params::ContiguousComponentTicksRef::is_changed_iter

*Function*

Returns an iterator where the i-th item corresponds to whether the i-th component was
marked as changed. If the value equals [`prim@true`], then the component was changed.

# Example
```
# use bevy_ecs::prelude::*;
#
# #[derive(Component)]
# struct A(pub i32);

fn some_system(mut query: Query<Ref<A>>) {
    for a in query.contiguous_iter().unwrap() {
        let (a_values, a_ticks) = ContiguousRef::split(a);
        for (value, is_changed) in a_values.iter().zip(a_ticks.is_changed_iter()) {
            if is_changed {
                // do something
            }
        }
    }
}
```

```rust
fn is_changed_iter(self: &Self) -> impl Trait
```



