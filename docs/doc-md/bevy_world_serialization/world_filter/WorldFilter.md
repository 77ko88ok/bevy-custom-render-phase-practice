**bevy_world_serialization > world_filter > WorldFilter**

# Module: world_filter::WorldFilter

## Contents

**Functions**

- [`allow`](#allow) - Allow the given type, `T`.
- [`deny`](#deny) - Deny the given type, `T`.

---

## bevy_world_serialization::world_filter::WorldFilter::allow

*Function*

Allow the given type, `T`.

If this filter is already set as a [`Denylist`],
then the given type will be removed from the denied set.

If this filter is [`Unset`], then it will be completely replaced by a new [`Allowlist`].

[`Denylist`]: WorldFilter::Denylist
[`Unset`]: WorldFilter::Unset
[`Allowlist`]: WorldFilter::Allowlist

```rust
fn allow<T>(self: Self) -> Self
```



## bevy_world_serialization::world_filter::WorldFilter::deny

*Function*

Deny the given type, `T`.

If this filter is already set as an [`Allowlist`],
then the given type will be removed from the allowed set.

If this filter is [`Unset`], then it will be completely replaced by a new [`Denylist`].

[`Allowlist`]: WorldFilter::Allowlist
[`Unset`]: WorldFilter::Unset
[`Denylist`]: WorldFilter::Denylist

```rust
fn deny<T>(self: Self) -> Self
```



