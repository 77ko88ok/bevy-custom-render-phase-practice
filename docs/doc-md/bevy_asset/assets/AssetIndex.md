**bevy_asset > assets > AssetIndex**

# Module: assets::AssetIndex

## Contents

**Functions**

- [`from_bits`](#from_bits) - Convert an opaque `u64` acquired from [`AssetIndex::to_bits`] back into an [`AssetIndex`]. This should not be used with any inputs other than those
- [`to_bits`](#to_bits) - Convert the [`AssetIndex`] into an opaque blob of bits to transport it in circumstances where carrying a strongly typed index isn't possible.

---

## bevy_asset::assets::AssetIndex::from_bits

*Function*

Convert an opaque `u64` acquired from [`AssetIndex::to_bits`] back into an [`AssetIndex`]. This should not be used with any inputs other than those
derived from [`AssetIndex::to_bits`], as there are no guarantees for what will happen with such inputs.

```rust
fn from_bits(bits: u64) -> Self
```



## bevy_asset::assets::AssetIndex::to_bits

*Function*

Convert the [`AssetIndex`] into an opaque blob of bits to transport it in circumstances where carrying a strongly typed index isn't possible.

The result of this function should not be relied upon for anything except putting it back into [`AssetIndex::from_bits`] to recover the index.

```rust
fn to_bits(self: Self) -> u64
```



