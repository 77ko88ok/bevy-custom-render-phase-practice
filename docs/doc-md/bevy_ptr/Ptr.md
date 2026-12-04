**bevy_ptr > Ptr**

# Module: Ptr

## Contents

**Functions**

- [`deref`](#deref) - Transforms this [`Ptr<T>`] into a `&T` with the same lifetime

---

## bevy_ptr::Ptr::deref

*Function*

Transforms this [`Ptr<T>`] into a `&T` with the same lifetime

# Safety
- `T` must be the erased pointee type for this [`Ptr`].
- If the type parameter `A` is [`Unaligned`] then this pointer must be [properly aligned]
  for the pointee type `T`.

[properly aligned]: https://doc.rust-lang.org/std/ptr/index.html#alignment

```rust
fn deref<T>(self: Self) -> &'a T
```



