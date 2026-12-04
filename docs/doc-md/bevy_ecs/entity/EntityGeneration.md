**bevy_ecs > entity > EntityGeneration**

# Module: entity::EntityGeneration

## Contents

**Functions**

- [`after_versions`](#after_versions) - Returns the [`EntityGeneration`] that would result from this many more `versions` of the corresponding [`EntityIndex`] from passing.
- [`to_bits`](#to_bits) - Gets some bits that represent this value.

---

## bevy_ecs::entity::EntityGeneration::after_versions

*Function*

Returns the [`EntityGeneration`] that would result from this many more `versions` of the corresponding [`EntityIndex`] from passing.

```rust
fn after_versions(self: Self, versions: u32) -> Self
```



## bevy_ecs::entity::EntityGeneration::to_bits

*Function*

Gets some bits that represent this value.
The bits are opaque and should not be regarded as meaningful.

```rust
fn to_bits(self: Self) -> u32
```



