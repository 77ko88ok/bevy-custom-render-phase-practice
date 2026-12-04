**bevy_ecs > world > entity_access > entry > OccupiedComponentEntry**

# Module: world::entity_access::entry::OccupiedComponentEntry

## Contents

**Functions**

- [`get_mut`](#get_mut) - Gets a mutable reference to the component in the entry.
- [`into_mut`](#into_mut) - Converts the [`OccupiedComponentEntry`] into a mutable reference to the value in the entry with

---

## bevy_ecs::world::entity_access::entry::OccupiedComponentEntry::get_mut

*Function*

Gets a mutable reference to the component in the entry.

If you need a reference to the [`OccupiedComponentEntry`] which may outlive the destruction of
the [`OccupiedComponentEntry`] value, see [`into_mut`].

[`into_mut`]: Self::into_mut

# Examples

```
# use bevy_ecs::{prelude::*, world::ComponentEntry};
#[derive(Component, Default, Clone, Copy, Debug, PartialEq)]
struct Comp(u32);

# let mut world = World::new();
let mut entity = world.spawn(Comp(5));

if let ComponentEntry::Occupied(mut o) = entity.entry::<Comp>() {
    o.get_mut().0 += 10;
    assert_eq!(o.get().0, 15);

    // We can use the same Entry multiple times.
    o.get_mut().0 += 2
}

assert_eq!(world.query::<&Comp>().single(&world).unwrap().0, 17);
```

```rust
fn get_mut(self: & mut Self) -> Mut<T>
```



## bevy_ecs::world::entity_access::entry::OccupiedComponentEntry::into_mut

*Function*

Converts the [`OccupiedComponentEntry`] into a mutable reference to the value in the entry with
a lifetime bound to the `EntityWorldMut`.

If you need multiple references to the [`OccupiedComponentEntry`], see [`get_mut`].

[`get_mut`]: Self::get_mut

# Examples

```
# use bevy_ecs::{prelude::*, world::ComponentEntry};
#[derive(Component, Default, Clone, Copy, Debug, PartialEq)]
struct Comp(u32);

# let mut world = World::new();
let mut entity = world.spawn(Comp(5));

if let ComponentEntry::Occupied(o) = entity.entry::<Comp>() {
    o.into_mut().0 += 10;
}

assert_eq!(world.query::<&Comp>().single(&world).unwrap().0, 15);
```

```rust
fn into_mut(self: Self) -> Mut<'a, T>
```



