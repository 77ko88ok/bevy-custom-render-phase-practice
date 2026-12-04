**bevy_ecs > entity > index_map > EntityEquivalentIndexMap**

# Module: entity::index_map::EntityEquivalentIndexMap

## Contents

**Functions**

- [`drain`](#drain) - Clears the `IndexMap` in the given index range, returning those
- [`into_keys`](#into_keys) - Return an owning iterator over the keys of the map, in their order.
- [`iter`](#iter) - Return an iterator over the key-value pairs of the map, in their order.
- [`iter_mut`](#iter_mut) - Return a mutable iterator over the key-value pairs of the map, in their order.
- [`keys`](#keys) - Return an iterator over the keys of the map, in their order.

---

## bevy_ecs::entity::index_map::EntityEquivalentIndexMap::drain

*Function*

Clears the `IndexMap` in the given index range, returning those
key-value pairs as a drain iterator.

Equivalent to [`IndexMap::drain`].

```rust
fn drain<R>(self: & mut Self, range: R) -> Drain<K, V>
```



## bevy_ecs::entity::index_map::EntityEquivalentIndexMap::into_keys

*Function*

Return an owning iterator over the keys of the map, in their order.

Equivalent to [`IndexMap::into_keys`].

```rust
fn into_keys(self: Self) -> IntoKeys<K, V>
```



## bevy_ecs::entity::index_map::EntityEquivalentIndexMap::iter

*Function*

Return an iterator over the key-value pairs of the map, in their order.

Equivalent to [`IndexMap::iter`].

```rust
fn iter(self: &Self) -> Iter<K, V>
```



## bevy_ecs::entity::index_map::EntityEquivalentIndexMap::iter_mut

*Function*

Return a mutable iterator over the key-value pairs of the map, in their order.

Equivalent to [`IndexMap::iter_mut`].

```rust
fn iter_mut(self: & mut Self) -> IterMut<K, V>
```



## bevy_ecs::entity::index_map::EntityEquivalentIndexMap::keys

*Function*

Return an iterator over the keys of the map, in their order.

Equivalent to [`IndexMap::keys`].

```rust
fn keys(self: &Self) -> Keys<K, V>
```



