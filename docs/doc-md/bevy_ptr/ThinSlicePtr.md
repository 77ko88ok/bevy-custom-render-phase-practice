**bevy_ptr > ThinSlicePtr**

# Module: ThinSlicePtr

## Contents

**Functions**

- [`get_unchecked`](#get_unchecked) - Indexes the slice without performing bounds checks.

---

## bevy_ptr::ThinSlicePtr::get_unchecked

*Function*

Indexes the slice without performing bounds checks.

# Safety

`index` must be in-bounds.

```rust
fn get_unchecked(self: &Self, index: usize) -> &'a T
```



