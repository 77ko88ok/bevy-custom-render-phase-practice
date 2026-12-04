**bevy_ecs > entity > hash_set > EntityEquivalentHashSet**

# Module: entity::hash_set::EntityEquivalentHashSet

## Contents

**Functions**

- [`drain`](#drain) - Clears the set, returning all elements in an iterator.
- [`extract_if`](#extract_if) - Drains elements which are true under the given predicate,
- [`iter`](#iter) - An iterator visiting all elements in arbitrary order.

---

## bevy_ecs::entity::hash_set::EntityEquivalentHashSet::drain

*Function*

Clears the set, returning all elements in an iterator.

Equivalent to [`HashSet::drain`].

```rust
fn drain(self: & mut Self) -> Drain<K>
```



## bevy_ecs::entity::hash_set::EntityEquivalentHashSet::extract_if

*Function*

Drains elements which are true under the given predicate,
and returns an iterator over the removed items.

Equivalent to [`HashSet::extract_if`].

```rust
fn extract_if<F>(self: & mut Self, f: F) -> ExtractIf<K, F>
```



## bevy_ecs::entity::hash_set::EntityEquivalentHashSet::iter

*Function*

An iterator visiting all elements in arbitrary order.
The iterator element type is `&'a Entity`.

Equivalent to [`HashSet::iter`].

```rust
fn iter(self: &Self) -> Iter<K>
```



