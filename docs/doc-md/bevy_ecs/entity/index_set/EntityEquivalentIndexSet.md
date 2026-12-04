**bevy_ecs > entity > index_set > EntityEquivalentIndexSet**

# Module: entity::index_set::EntityEquivalentIndexSet

## Contents

**Functions**

- [`drain`](#drain) - Clears the `IndexSet` in the given index range, returning those values
- [`iter`](#iter) - Return an iterator over the values of the set, in their order.

---

## bevy_ecs::entity::index_set::EntityEquivalentIndexSet::drain

*Function*

Clears the `IndexSet` in the given index range, returning those values
as a drain iterator.

Equivalent to [`IndexSet::drain`].

```rust
fn drain<R>(self: & mut Self, range: R) -> Drain<K>
```



## bevy_ecs::entity::index_set::EntityEquivalentIndexSet::iter

*Function*

Return an iterator over the values of the set, in their order.

Equivalent to [`IndexSet::iter`].

```rust
fn iter(self: &Self) -> Iter<K>
```



