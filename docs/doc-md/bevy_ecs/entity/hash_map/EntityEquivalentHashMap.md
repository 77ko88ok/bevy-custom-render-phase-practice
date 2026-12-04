**bevy_ecs > entity > hash_map > EntityEquivalentHashMap**

# Module: entity::hash_map::EntityEquivalentHashMap

## Contents

**Functions**

- [`into_keys`](#into_keys) - Creates a consuming iterator visiting all the keys in arbitrary order.
- [`keys`](#keys) - An iterator visiting all keys in arbitrary order.

---

## bevy_ecs::entity::hash_map::EntityEquivalentHashMap::into_keys

*Function*

Creates a consuming iterator visiting all the keys in arbitrary order.
The map cannot be used after calling this.
The iterator element type is [`Entity`].

Equivalent to [`HashMap::into_keys`].

```rust
fn into_keys(self: Self) -> IntoKeys<K, V>
```



## bevy_ecs::entity::hash_map::EntityEquivalentHashMap::keys

*Function*

An iterator visiting all keys in arbitrary order.
The iterator element type is `&'a K`.

Equivalent to [`HashMap::keys`].

```rust
fn keys(self: &Self) -> Keys<K, V>
```



