**bevy_ecs > archetype > ArchetypeId**

# Module: archetype::ArchetypeId

## Contents

**Functions**

- [`index`](#index) - The plain value of this `ArchetypeId`.

---

## bevy_ecs::archetype::ArchetypeId::index

*Function*

The plain value of this `ArchetypeId`.

In bevy, this is mostly used to store archetype ids in [`FixedBitSet`]s.

[`FixedBitSet`]: fixedbitset::FixedBitSet

```rust
fn index(self: Self) -> usize
```



