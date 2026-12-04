**yoke > cartable_ptr**

# Module: cartable_ptr

## Contents

**Structs**

- [`CartableOptionPointer`](#cartableoptionpointer) - A type with similar semantics as `Option<C<T>>` but with a niche.

**Traits**

- [`CartablePointerLike`](#cartablepointerlike) - An object fully representable by a non-null pointer.
- [`CloneableCartablePointerLike`](#cloneablecartablepointerlike) - An object that implements [`CartablePointerLike`] that also

---

## yoke::cartable_ptr::CartableOptionPointer

*Struct*

A type with similar semantics as `Option<C<T>>` but with a niche.

This type cannot be publicly constructed. To use this in a `Yoke`, see
[`Yoke::convert_cart_into_option_pointer`].

[`Yoke::convert_cart_into_option_pointer`]: crate::Yoke::convert_cart_into_option_pointer

**Generic Parameters:**
- C

**Methods:**

- `fn is_none(self: &Self) -> bool` - Returns whether this instance is `None`. From the return value:

**Traits:** Sync, Send, CloneableCart

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## yoke::cartable_ptr::CartablePointerLike

*Trait*

An object fully representable by a non-null pointer.

# Safety

Implementer safety:

1. `into_raw` transfers ownership of the values referenced by [`StableDeref`] to the caller,
   if there is ownership to transfer
2. `drop_raw` returns ownership back to the impl, if there is ownership to transfer

Note: if `into_raw` returns the sentinel pointer, memory leaks may occur, but this will not
lead to undefined behaviour.

Note: the pointer `NonNull<Self::Raw>` may or may not be aligned and it should never
be dereferenced. Rust allows unaligned pointers; see [`std::ptr::read_unaligned`].



## yoke::cartable_ptr::CloneableCartablePointerLike

*Trait*

An object that implements [`CartablePointerLike`] that also
supports cloning without changing the address of referenced data.

# Safety

Implementer safety:

1. `addref_raw` must create a new owner such that an additional call to
   `drop_raw` does not create a dangling pointer
2. `addref_raw` must not change the address of any referenced data.



