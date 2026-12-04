**bevy_mesh > index > Indices**

# Module: index::Indices

## Contents

**Functions**

- [`push`](#push) - Add an index. If the index is greater than `u16::MAX`,

---

## bevy_mesh::index::Indices::push

*Function*

Add an index. If the index is greater than `u16::MAX`,
the storage will be converted to `u32`.

```rust
fn push(self: & mut Self, index: u32)
```



