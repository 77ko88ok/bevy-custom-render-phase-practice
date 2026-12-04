**naga > ir > TypeInner**

# Module: ir::TypeInner

## Contents

**Functions**

- [`is_dynamically_sized`](#is_dynamically_sized) - Returns true if `self` is runtime- or override-sized.
- [`non_struct_equivalent`](#non_struct_equivalent) - Compare value type `self` and `rhs` as types.
- [`scalar`](#scalar) - Return the scalar type of `self`.
- [`scalar_for_conversions`](#scalar_for_conversions) - Return the leaf scalar type of `self`, as needed for automatic conversions.
- [`try_size`](#try_size) - Attempt to calculate the size of this type. Returns `None` if the size

---

## naga::ir::TypeInner::is_dynamically_sized

*Function*

Returns true if `self` is runtime- or override-sized.

```rust
fn is_dynamically_sized(self: &Self, types: &crate::UniqueArena<crate::Type>) -> bool
```



## naga::ir::TypeInner::non_struct_equivalent

*Function*

Compare value type `self` and `rhs` as types.

This is mostly the same as `<TypeInner as Eq>::eq`, but it treats
[`ValuePointer`] and [`Pointer`] types as equivalent. This method
cannot be used for structs, because it cannot distinguish two
structs with different names but the same members. For structs,
use [`compare_types`].

When you know that one side of the comparison is never a pointer or
struct, it's fine to not bother with canonicalization, and just
compare `TypeInner` values with `==`.

# Panics

If both `self` and `rhs` are structs.

[`compare_types`]: crate::proc::compare_types
[`ValuePointer`]: ir::TypeInner::ValuePointer
[`Pointer`]: ir::TypeInner::Pointer

```rust
fn non_struct_equivalent(self: &Self, rhs: &ir::TypeInner, types: &crate::UniqueArena<crate::Type>) -> bool
```



## naga::ir::TypeInner::scalar

*Function*

Return the scalar type of `self`.

If `inner` is a scalar, vector, or matrix type, return
its scalar type. Otherwise, return `None`.

Note that this doesn't inspect [`Array`] types, as required
for automatic conversions. For that, see [`scalar_for_conversions`].

[`Array`]: crate::TypeInner::Array
[`scalar_for_conversions`]: crate::TypeInner::scalar_for_conversions

```rust
fn scalar(self: &Self) -> Option<crate::Scalar>
```



## naga::ir::TypeInner::scalar_for_conversions

*Function*

Return the leaf scalar type of `self`, as needed for automatic conversions.

Unlike the [`scalar`] method, which only retrieves scalars for
[`Scalar`], [`Vector`], and [`Matrix`] this also looks into
[`Array`] types to find the leaf scalar.

[`scalar`]: crate::TypeInner::scalar
[`Scalar`]: crate::TypeInner::Scalar
[`Vector`]: crate::TypeInner::Vector
[`Matrix`]: crate::TypeInner::Matrix
[`Array`]: crate::TypeInner::Array

```rust
fn scalar_for_conversions(self: &Self, types: &crate::UniqueArena<crate::Type>) -> Option<crate::Scalar>
```



## naga::ir::TypeInner::try_size

*Function*

Attempt to calculate the size of this type. Returns `None` if the size
exceeds the limit of [`crate::valid::MAX_TYPE_SIZE`].

```rust
fn try_size(self: &Self, gctx: super::GlobalCtx) -> Option<u32>
```



