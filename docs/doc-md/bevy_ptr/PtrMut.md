**bevy_ptr > PtrMut**

# Module: PtrMut

## Contents

**Functions**

- [`deref_mut`](#deref_mut) - Transforms this [`PtrMut<T>`] into a `&mut T` with the same lifetime

---

## bevy_ptr::PtrMut::deref_mut

*Function*

Transforms this [`PtrMut<T>`] into a `&mut T` with the same lifetime

# Safety
- `T` must be the erased pointee type for this [`PtrMut`].
- If the type parameter `A` is [`Unaligned`] then this pointer must be [properly aligned]
  for the pointee type `T`.

[properly aligned]: https://doc.rust-lang.org/std/ptr/index.html#alignment

```rust
fn deref_mut<T>(self: Self) -> &'a  mut T
```



