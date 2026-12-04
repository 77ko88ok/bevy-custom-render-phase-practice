**bevy_ecs > query > access > Access**

# Module: query::access::Access

## Contents

**Functions**

- [`extend`](#extend) - Adds all access from `other`.
- [`get_conflicts`](#get_conflicts) - Returns a vector of elements that the access and `other` cannot access at the same time.
- [`is_compatible`](#is_compatible) - Returns `true` if the access and `other` can be active at the same time.
- [`remove_read`](#remove_read) - Removes read access to the component given by `index`.

---

## bevy_ecs::query::access::Access::extend

*Function*

Adds all access from `other`.

```rust
fn extend(self: & mut Self, other: &Access)
```



## bevy_ecs::query::access::Access::get_conflicts

*Function*

Returns a vector of elements that the access and `other` cannot access at the same time.

```rust
fn get_conflicts(self: &Self, other: &Access) -> AccessConflicts
```



## bevy_ecs::query::access::Access::is_compatible

*Function*

Returns `true` if the access and `other` can be active at the same time.

[`Access`] instances are incompatible if one can write
an element that the other can read or write.

```rust
fn is_compatible(self: &Self, other: &Access) -> bool
```



## bevy_ecs::query::access::Access::remove_read

*Function*

Removes read access to the component given by `index`.

This also removes write access, since if you can't even read a component, you also can't
write to it.

Because this method corresponds to the set difference operator ∖, it can
create complicated logical formulas that you should verify correctness
of. For example, A ∪ (B ∖ A) isn't equivalent to (A ∪ B) ∖ A, so you
can't replace a call to [`Self::remove_read`] followed by a call to
[`Self::extend`] with a call to [`Self::extend`] followed by a call to
[`Self::remove_read`].

```rust
fn remove_read(self: & mut Self, index: ComponentId)
```



