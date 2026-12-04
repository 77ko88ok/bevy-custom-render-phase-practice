**bevy_ecs > entity > unique_vec > UniqueEntityEquivalentVec**

# Module: entity::unique_vec::UniqueEntityEquivalentVec

## Contents

**Functions**

- [`drain`](#drain) - Removes the specified range from the vector in bulk, returning all
- [`splice`](#splice) - Creates a splicing iterator that replaces the specified range in the vector

---

## bevy_ecs::entity::unique_vec::UniqueEntityEquivalentVec::drain

*Function*

Removes the specified range from the vector in bulk, returning all
removed elements as an iterator.

Equivalent to [`Vec::drain`].

```rust
fn drain<R>(self: & mut Self, range: R) -> Drain<T>
```



## bevy_ecs::entity::unique_vec::UniqueEntityEquivalentVec::splice

*Function*

Creates a splicing iterator that replaces the specified range in the vector
with the given `replace_with` iterator and yields the removed items.

Equivalent to [`Vec::splice`].

# Safety

`replace_with` must not yield any elements that equal any elements in `self`,
except for those in `range`.

```rust
fn splice<R, I>(self: & mut Self, range: R, replace_with: I) -> Splice<<I as IntoIterator>::IntoIter>
```



