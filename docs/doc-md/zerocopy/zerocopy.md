**zerocopy**

# Module: zerocopy

## Contents

**Modules**

- [`byte_slice`](#byte_slice) - Traits for types that encapsulate a `[u8]`.
- [`byteorder`](#byteorder) - Byte order-aware numeric primitives.
- [`error`](#error) - Types related to error reporting.

**Macros**

- [`include_value`](#include_value) - Includes a file and safely transmutes it to a value of an arbitrary type.
- [`transmute`](#transmute) - Safely transmutes a value of one type to a value of another type of the same
- [`transmute_mut`](#transmute_mut) - Safely transmutes a mutable reference of one type to a mutable reference of
- [`transmute_ref`](#transmute_ref) - Safely transmutes a mutable or immutable reference of one type to an
- [`try_transmute`](#try_transmute) - Conditionally transmutes a value of one type to a value of another type of
- [`try_transmute_mut`](#try_transmute_mut) - Conditionally transmutes a mutable reference of one type to a mutable
- [`try_transmute_ref`](#try_transmute_ref) - Conditionally transmutes a mutable or immutable reference of one type to an

**Traits**

- [`FromBytes`](#frombytes) - Types for which any bit pattern is valid.
- [`FromZeros`](#fromzeros) - Types for which a sequence of `0` bytes is a valid instance.
- [`Immutable`](#immutable) - Types which are free from interior mutability.
- [`IntoBytes`](#intobytes) - Types that can be converted to an immutable slice of initialized bytes.
- [`KnownLayout`](#knownlayout) - Indicates that zerocopy can reason about certain aspects of a type's layout.
- [`TryFromBytes`](#tryfrombytes) - Types for which some bit patterns are valid.
- [`Unaligned`](#unaligned) - Types with no alignment requirement.

---

## zerocopy::FromBytes

*Trait*

Types for which any bit pattern is valid.

Any memory region of the appropriate length which contains initialized bytes
can be viewed as any `FromBytes` type with no runtime overhead. This is
useful for efficiently parsing bytes as structured data.

# Warning: Padding bytes

Note that, when a value is moved or copied, only the non-padding bytes of
that value are guaranteed to be preserved. It is unsound to assume that
values written to padding bytes are preserved after a move or copy. For
example, the following is unsound:

```rust,no_run
use core::mem::{size_of, transmute};
use zerocopy::FromZeros;
# use zerocopy_derive::*;

// Assume `Foo` is a type with padding bytes.
#[derive(FromZeros, Default)]
struct Foo {
# /*
    ...
# */
}

let mut foo: Foo = Foo::default();
FromZeros::zero(&mut foo);
// UNSOUND: Although `FromZeros::zero` writes zeros to all bytes of `foo`,
// those writes are not guaranteed to be preserved in padding bytes when
// `foo` is moved, so this may expose padding bytes as `u8`s.
let foo_bytes: [u8; size_of::<Foo>()] = unsafe { transmute(foo) };
```

# Implementation

**Do not implement this trait yourself!** Instead, use
[`#[derive(FromBytes)]`][derive]; e.g.:

```
# use zerocopy_derive::{FromBytes, Immutable};
#[derive(FromBytes)]
struct MyStruct {
# /*
    ...
# */
}

#[derive(FromBytes)]
#[repr(u8)]
enum MyEnum {
#   V00, V01, V02, V03, V04, V05, V06, V07, V08, V09, V0A, V0B, V0C, V0D, V0E,
#   V0F, V10, V11, V12, V13, V14, V15, V16, V17, V18, V19, V1A, V1B, V1C, V1D,
#   V1E, V1F, V20, V21, V22, V23, V24, V25, V26, V27, V28, V29, V2A, V2B, V2C,
#   V2D, V2E, V2F, V30, V31, V32, V33, V34, V35, V36, V37, V38, V39, V3A, V3B,
#   V3C, V3D, V3E, V3F, V40, V41, V42, V43, V44, V45, V46, V47, V48, V49, V4A,
#   V4B, V4C, V4D, V4E, V4F, V50, V51, V52, V53, V54, V55, V56, V57, V58, V59,
#   V5A, V5B, V5C, V5D, V5E, V5F, V60, V61, V62, V63, V64, V65, V66, V67, V68,
#   V69, V6A, V6B, V6C, V6D, V6E, V6F, V70, V71, V72, V73, V74, V75, V76, V77,
#   V78, V79, V7A, V7B, V7C, V7D, V7E, V7F, V80, V81, V82, V83, V84, V85, V86,
#   V87, V88, V89, V8A, V8B, V8C, V8D, V8E, V8F, V90, V91, V92, V93, V94, V95,
#   V96, V97, V98, V99, V9A, V9B, V9C, V9D, V9E, V9F, VA0, VA1, VA2, VA3, VA4,
#   VA5, VA6, VA7, VA8, VA9, VAA, VAB, VAC, VAD, VAE, VAF, VB0, VB1, VB2, VB3,
#   VB4, VB5, VB6, VB7, VB8, VB9, VBA, VBB, VBC, VBD, VBE, VBF, VC0, VC1, VC2,
#   VC3, VC4, VC5, VC6, VC7, VC8, VC9, VCA, VCB, VCC, VCD, VCE, VCF, VD0, VD1,
#   VD2, VD3, VD4, VD5, VD6, VD7, VD8, VD9, VDA, VDB, VDC, VDD, VDE, VDF, VE0,
#   VE1, VE2, VE3, VE4, VE5, VE6, VE7, VE8, VE9, VEA, VEB, VEC, VED, VEE, VEF,
#   VF0, VF1, VF2, VF3, VF4, VF5, VF6, VF7, VF8, VF9, VFA, VFB, VFC, VFD, VFE,
#   VFF,
# /*
    ...
# */
}

#[derive(FromBytes, Immutable)]
union MyUnion {
#   variant: u8,
# /*
    ...
# */
}
```

This derive performs a sophisticated, compile-time safety analysis to
determine whether a type is `FromBytes`.

# Safety

*This section describes what is required in order for `T: FromBytes`, and
what unsafe code may assume of such types. If you don't plan on implementing
`FromBytes` manually, and you don't plan on writing unsafe code that
operates on `FromBytes` types, then you don't need to read this section.*

If `T: FromBytes`, then unsafe code may assume that it is sound to produce a
`T` whose bytes are initialized to any sequence of valid `u8`s (in other
words, any byte value which is not uninitialized). If a type is marked as
`FromBytes` which violates this contract, it may cause undefined behavior.

`#[derive(FromBytes)]` only permits [types which satisfy these
requirements][derive-analysis].

[derive]: zerocopy_derive::FromBytes
[derive-analysis]: zerocopy_derive::FromBytes#analysis

**Methods:**

- `ref_from_bytes`: Interprets the given `source` as a `&Self`.
- `ref_from_prefix`: Interprets the prefix of the given `source` as a `&Self` without
- `ref_from_suffix`: Interprets the suffix of the given bytes as a `&Self`.
- `mut_from_bytes`: Interprets the given `source` as a `&mut Self`.
- `mut_from_prefix`: Interprets the prefix of the given `source` as a `&mut Self` without
- `mut_from_suffix`: Interprets the suffix of the given `source` as a `&mut Self` without
- `ref_from_bytes_with_elems`: Interprets the given `source` as a `&Self` with a DST length equal to
- `ref_from_prefix_with_elems`: Interprets the prefix of the given `source` as a DST `&Self` with length
- `ref_from_suffix_with_elems`: Interprets the suffix of the given `source` as a DST `&Self` with length
- `mut_from_bytes_with_elems`: Interprets the given `source` as a `&mut Self` with a DST length equal
- `mut_from_prefix_with_elems`: Interprets the prefix of the given `source` as a `&mut Self` with DST
- `mut_from_suffix_with_elems`: Interprets the suffix of the given `source` as a `&mut Self` with DST
- `read_from_bytes`: Reads a copy of `Self` from the given `source`.
- `read_from_prefix`: Reads a copy of `Self` from the prefix of the given `source`.
- `read_from_suffix`: Reads a copy of `Self` from the suffix of the given `source`.



## zerocopy::FromZeros

*Trait*

Types for which a sequence of `0` bytes is a valid instance.

Any memory region of the appropriate length which is guaranteed to contain
only zero bytes can be viewed as any `FromZeros` type with no runtime
overhead. This is useful whenever memory is known to be in a zeroed state,
such memory returned from some allocation routines.

# Warning: Padding bytes

Note that, when a value is moved or copied, only the non-padding bytes of
that value are guaranteed to be preserved. It is unsound to assume that
values written to padding bytes are preserved after a move or copy. For more
details, see the [`FromBytes` docs][frombytes-warning-padding-bytes].

[frombytes-warning-padding-bytes]: FromBytes#warning-padding-bytes

# Implementation

**Do not implement this trait yourself!** Instead, use
[`#[derive(FromZeros)]`][derive]; e.g.:

```
# use zerocopy_derive::{FromZeros, Immutable};
#[derive(FromZeros)]
struct MyStruct {
# /*
    ...
# */
}

#[derive(FromZeros)]
#[repr(u8)]
enum MyEnum {
#   Variant0,
# /*
    ...
# */
}

#[derive(FromZeros, Immutable)]
union MyUnion {
#   variant: u8,
# /*
    ...
# */
}
```

This derive performs a sophisticated, compile-time safety analysis to
determine whether a type is `FromZeros`.

# Safety

*This section describes what is required in order for `T: FromZeros`, and
what unsafe code may assume of such types. If you don't plan on implementing
`FromZeros` manually, and you don't plan on writing unsafe code that
operates on `FromZeros` types, then you don't need to read this section.*

If `T: FromZeros`, then unsafe code may assume that it is sound to produce a
`T` whose bytes are all initialized to zero. If a type is marked as
`FromZeros` which violates this contract, it may cause undefined behavior.

`#[derive(FromZeros)]` only permits [types which satisfy these
requirements][derive-analysis].

[derive]: zerocopy_derive::FromZeros
[derive-analysis]: zerocopy_derive::FromZeros#analysis

**Methods:**

- `zero`: Overwrites `self` with zeros.
- `new_zeroed`: Creates an instance of `Self` from zeroed bytes.



## zerocopy::Immutable

*Trait*

Types which are free from interior mutability.

`T: Immutable` indicates that `T` does not permit interior mutation, except
by ownership or an exclusive (`&mut`) borrow.

# Implementation

**Do not implement this trait yourself!** Instead, use
[`#[derive(Immutable)]`][derive] (requires the `derive` Cargo feature);
e.g.:

```
# use zerocopy_derive::Immutable;
#[derive(Immutable)]
struct MyStruct {
# /*
    ...
# */
}

#[derive(Immutable)]
enum MyEnum {
# /*
    ...
# */
}

#[derive(Immutable)]
union MyUnion {
#   variant: u8,
# /*
    ...
# */
}
```

This derive performs a sophisticated, compile-time safety analysis to
determine whether a type is `Immutable`.

# Safety

Unsafe code outside of this crate must not make any assumptions about `T`
based on `T: Immutable`. We reserve the right to relax the requirements for
`Immutable` in the future, and if unsafe code outside of this crate makes
assumptions based on `T: Immutable`, future relaxations may cause that code
to become unsound.

[derive]: zerocopy_derive::Immutable
[derive-analysis]: zerocopy_derive::Immutable#analysis



## zerocopy::IntoBytes

*Trait*

Types that can be converted to an immutable slice of initialized bytes.

Any `IntoBytes` type can be converted to a slice of initialized bytes of the
same size. This is useful for efficiently serializing structured data as raw
bytes.

# Implementation

**Do not implement this trait yourself!** Instead, use
[`#[derive(IntoBytes)]`][derive]; e.g.:

```
# use zerocopy_derive::IntoBytes;
#[derive(IntoBytes)]
#[repr(C)]
struct MyStruct {
# /*
    ...
# */
}

#[derive(IntoBytes)]
#[repr(u8)]
enum MyEnum {
#   Variant0,
# /*
    ...
# */
}
```

This derive performs a sophisticated, compile-time safety analysis to
determine whether a type is `IntoBytes`. See the [derive
documentation][derive] for guidance on how to interpret error messages
produced by the derive's analysis.

# Safety

*This section describes what is required in order for `T: IntoBytes`, and
what unsafe code may assume of such types. If you don't plan on implementing
`IntoBytes` manually, and you don't plan on writing unsafe code that
operates on `IntoBytes` types, then you don't need to read this section.*

If `T: IntoBytes`, then unsafe code may assume that it is sound to treat any
`t: T` as an immutable `[u8]` of length `size_of_val(t)`. If a type is
marked as `IntoBytes` which violates this contract, it may cause undefined
behavior.

`#[derive(IntoBytes)]` only permits [types which satisfy these
requirements][derive-analysis].

[derive]: zerocopy_derive::IntoBytes
[derive-analysis]: zerocopy_derive::IntoBytes#analysis

**Methods:**

- `as_bytes`: Gets the bytes of this value.
- `as_mut_bytes`: Gets the bytes of this value mutably.
- `write_to`: Writes a copy of `self` to `dst`.
- `write_to_prefix`: Writes a copy of `self` to the prefix of `dst`.
- `write_to_suffix`: Writes a copy of `self` to the suffix of `dst`.



## zerocopy::KnownLayout

*Trait*

Indicates that zerocopy can reason about certain aspects of a type's layout.

This trait is required by many of zerocopy's APIs. It supports sized types,
slices, and [slice DSTs](#dynamically-sized-types).

# Implementation

**Do not implement this trait yourself!** Instead, use
[`#[derive(KnownLayout)]`][derive]; e.g.:

```
# use zerocopy_derive::KnownLayout;
#[derive(KnownLayout)]
struct MyStruct {
# /*
    ...
# */
}

#[derive(KnownLayout)]
enum MyEnum {
# /*
    ...
# */
}

#[derive(KnownLayout)]
union MyUnion {
#   variant: u8,
# /*
    ...
# */
}
```

This derive performs a sophisticated analysis to deduce the layout
characteristics of types. You **must** implement this trait via the derive.

# Dynamically-sized types

`KnownLayout` supports slice-based dynamically sized types ("slice DSTs").

A slice DST is a type whose trailing field is either a slice or another
slice DST, rather than a type with fixed size. For example:

```
#[repr(C)]
struct PacketHeader {
# /*
    ...
# */
}

#[repr(C)]
struct Packet {
    header: PacketHeader,
    body: [u8],
}
```

It can be useful to think of slice DSTs as a generalization of slices - in
other words, a normal slice is just the special case of a slice DST with
zero leading fields. In particular:
- Like slices, slice DSTs can have different lengths at runtime
- Like slices, slice DSTs cannot be passed by-value, but only by reference
  or via other indirection such as `Box`
- Like slices, a reference (or `Box`, or other pointer type) to a slice DST
  encodes the number of elements in the trailing slice field

## Slice DST layout

Just like other composite Rust types, the layout of a slice DST is not
well-defined unless it is specified using an explicit `#[repr(...)]`
attribute such as `#[repr(C)]`. [Other representations are
supported][reprs], but in this section, we'll use `#[repr(C)]` as our
example.

A `#[repr(C)]` slice DST is laid out [just like sized `#[repr(C)]`
types][repr-c-structs], but the presence of a variable-length field
introduces the possibility of *dynamic padding*. In particular, it may be
necessary to add trailing padding *after* the trailing slice field in order
to satisfy the outer type's alignment, and the amount of padding required
may be a function of the length of the trailing slice field. This is just a
natural consequence of the normal `#[repr(C)]` rules applied to slice DSTs,
but it can result in surprising behavior. For example, consider the
following type:

```
#[repr(C)]
struct Foo {
    a: u32,
    b: u8,
    z: [u16],
}
```

Assuming that `u32` has alignment 4 (this is not true on all platforms),
then `Foo` has alignment 4 as well. Here is the smallest possible value for
`Foo`:

```text
byte offset | 01234567
      field | aaaab---
                   ><
```

In this value, `z` has length 0. Abiding by `#[repr(C)]`, the lowest offset
that we can place `z` at is 5, but since `z` has alignment 2, we need to
round up to offset 6. This means that there is one byte of padding between
`b` and `z`, then 0 bytes of `z` itself (denoted `><` in this diagram), and
then two bytes of padding after `z` in order to satisfy the overall
alignment of `Foo`. The size of this instance is 8 bytes.

What about if `z` has length 1?

```text
byte offset | 01234567
      field | aaaab-zz
```

In this instance, `z` has length 1, and thus takes up 2 bytes. That means
that we no longer need padding after `z` in order to satisfy `Foo`'s
alignment. We've now seen two different values of `Foo` with two different
lengths of `z`, but they both have the same size - 8 bytes.

What about if `z` has length 2?

```text
byte offset | 012345678901
      field | aaaab-zzzz--
```

Now `z` has length 2, and thus takes up 4 bytes. This brings our un-padded
size to 10, and so we now need another 2 bytes of padding after `z` to
satisfy `Foo`'s alignment.

Again, all of this is just a logical consequence of the `#[repr(C)]` rules
applied to slice DSTs, but it can be surprising that the amount of trailing
padding becomes a function of the trailing slice field's length, and thus
can only be computed at runtime.

[reprs]: https://doc.rust-lang.org/reference/type-layout.html#representations
[repr-c-structs]: https://doc.rust-lang.org/reference/type-layout.html#reprc-structs

## What is a valid size?

There are two places in zerocopy's API that we refer to "a valid size" of a
type. In normal casts or conversions, where the source is a byte slice, we
need to know whether the source byte slice is a valid size of the
destination type. In prefix or suffix casts, we need to know whether *there
exists* a valid size of the destination type which fits in the source byte
slice and, if so, what the largest such size is.

As outlined above, a slice DST's size is defined by the number of elements
in its trailing slice field. However, there is not necessarily a 1-to-1
mapping between trailing slice field length and overall size. As we saw in
the previous section with the type `Foo`, instances with both 0 and 1
elements in the trailing `z` field result in a `Foo` whose size is 8 bytes.

When we say "x is a valid size of `T`", we mean one of two things:
- If `T: Sized`, then we mean that `x == size_of::<T>()`
- If `T` is a slice DST, then we mean that there exists a `len` such that the instance of
  `T` with `len` trailing slice elements has size `x`

When we say "largest possible size of `T` that fits in a byte slice", we
mean one of two things:
- If `T: Sized`, then we mean `size_of::<T>()` if the byte slice is at least
  `size_of::<T>()` bytes long
- If `T` is a slice DST, then we mean to consider all values, `len`, such
  that the instance of `T` with `len` trailing slice elements fits in the
  byte slice, and to choose the largest such `len`, if any


# Safety

This trait does not convey any safety guarantees to code outside this crate.

You must not rely on the `#[doc(hidden)]` internals of `KnownLayout`. Future
releases of zerocopy may make backwards-breaking changes to these items,
including changes that only affect soundness, which may cause code which
uses those items to silently become unsound.

[derive]: zerocopy_derive::KnownLayout

**Methods:**

- `PointerMetadata`: The type of metadata stored in a pointer to `Self`.
- `size_for_metadata`: Computes the size of an object of type `Self` with the given pointer



## zerocopy::TryFromBytes

*Trait*

Types for which some bit patterns are valid.

A memory region of the appropriate length which contains initialized bytes
can be viewed as a `TryFromBytes` type so long as the runtime value of those
bytes corresponds to a [*valid instance*] of that type. For example,
[`bool`] is `TryFromBytes`, so zerocopy can transmute a [`u8`] into a
[`bool`] so long as it first checks that the value of the [`u8`] is `0` or
`1`.

# Implementation

**Do not implement this trait yourself!** Instead, use
[`#[derive(TryFromBytes)]`][derive]; e.g.:

```
# use zerocopy_derive::{TryFromBytes, Immutable};
#[derive(TryFromBytes)]
struct MyStruct {
# /*
    ...
# */
}

#[derive(TryFromBytes)]
#[repr(u8)]
enum MyEnum {
#   V00,
# /*
    ...
# */
}

#[derive(TryFromBytes, Immutable)]
union MyUnion {
#   variant: u8,
# /*
    ...
# */
}
```

This derive ensures that the runtime check of whether bytes correspond to a
valid instance is sound. You **must** implement this trait via the derive.

# What is a "valid instance"?

In Rust, each type has *bit validity*, which refers to the set of bit
patterns which may appear in an instance of that type. It is impossible for
safe Rust code to produce values which violate bit validity (ie, values
outside of the "valid" set of bit patterns). If `unsafe` code produces an
invalid value, this is considered [undefined behavior].

Rust's bit validity rules are currently being decided, which means that some
types have three classes of bit patterns: those which are definitely valid,
and whose validity is documented in the language; those which may or may not
be considered valid at some point in the future; and those which are
definitely invalid.

Zerocopy takes a conservative approach, and only considers a bit pattern to
be valid if its validity is a documented guarantee provided by the
language.

For most use cases, Rust's current guarantees align with programmers'
intuitions about what ought to be valid. As a result, zerocopy's
conservatism should not affect most users.

If you are negatively affected by lack of support for a particular type,
we encourage you to let us know by [filing an issue][github-repo].

In this trait's conversion methods, a "valid instance" must also pass any
configured field invariants, including those on nested fields. Rust bit
validity alone does not guarantee that a conversion succeeds: an invariant
may reject otherwise bit-valid bytes. Such predicates check acceptance at
conversion time; they do not constrain subsequent mutation or ordinary Rust
construction. See the [derive's field invariants][derive] documentation for
the experimental attribute's syntax, evaluation order, and side effects.

# `TryFromBytes` is not symmetrical with [`IntoBytes`]

There are some types which implement both `TryFromBytes` and [`IntoBytes`],
but for which `TryFromBytes` is not guaranteed to accept all byte sequences
produced by `IntoBytes`. In other words, for some `T: TryFromBytes +
IntoBytes`, there exist values of `t: T` such that
`TryFromBytes::try_ref_from_bytes(t.as_bytes()) == None`. Code should not
generally assume that values produced by `IntoBytes` will necessarily be
accepted as valid by `TryFromBytes`.

# Safety

On its own, `T: TryFromBytes` does not make any guarantees about the layout
or representation of `T`. It merely provides the ability to perform a
validity check at runtime via methods like [`try_ref_from_bytes`].

You must not rely on the `#[doc(hidden)]` internals of `TryFromBytes`.
Future releases of zerocopy may make backwards-breaking changes to these
items, including changes that only affect soundness, which may cause code
which uses those items to silently become unsound.

[undefined behavior]: https://raphlinus.github.io/programming/rust/2018/08/17/undefined-behavior.html
[github-repo]: https://github.com/google/zerocopy
[`try_ref_from_bytes`]: TryFromBytes::try_ref_from_bytes
[*valid instance*]: #what-is-a-valid-instance
[derive]: zerocopy_derive::TryFromBytes

**Methods:**

- `try_ref_from_bytes`: Attempts to interpret the given `source` as a `&Self`.
- `try_ref_from_prefix`: Attempts to interpret the prefix of the given `source` as a `&Self`.
- `try_ref_from_suffix`: Attempts to interpret the suffix of the given `source` as a `&Self`.
- `try_mut_from_bytes`: Attempts to interpret the given `source` as a `&mut Self` without
- `try_mut_from_prefix`: Attempts to interpret the prefix of the given `source` as a `&mut
- `try_mut_from_suffix`: Attempts to interpret the suffix of the given `source` as a `&mut
- `try_ref_from_bytes_with_elems`: Attempts to interpret the given `source` as a `&Self` with a DST length
- `try_ref_from_prefix_with_elems`: Attempts to interpret the prefix of the given `source` as a `&Self` with
- `try_ref_from_suffix_with_elems`: Attempts to interpret the suffix of the given `source` as a `&Self` with
- `try_mut_from_bytes_with_elems`: Attempts to interpret the given `source` as a `&mut Self` with a DST
- `try_mut_from_prefix_with_elems`: Attempts to interpret the prefix of the given `source` as a `&mut Self`
- `try_mut_from_suffix_with_elems`: Attempts to interpret the suffix of the given `source` as a `&mut Self`
- `try_read_from_bytes`: Attempts to read the given `source` as a `Self`.
- `try_read_from_prefix`: Attempts to read a `Self` from the prefix of the given `source`.
- `try_read_from_suffix`: Attempts to read a `Self` from the suffix of the given `source`.



## zerocopy::Unaligned

*Trait*

Types with no alignment requirement.

If `T: Unaligned`, then `align_of::<T>() == 1`.

# Implementation

**Do not implement this trait yourself!** Instead, use
[`#[derive(Unaligned)]`][derive]; e.g.:

```
# use zerocopy_derive::Unaligned;
#[derive(Unaligned)]
#[repr(C)]
struct MyStruct {
# /*
    ...
# */
}

#[derive(Unaligned)]
#[repr(u8)]
enum MyEnum {
#   Variant0,
# /*
    ...
# */
}

#[derive(Unaligned)]
#[repr(packed)]
union MyUnion {
#   variant: u8,
# /*
    ...
# */
}
```

This derive performs a sophisticated, compile-time safety analysis to
determine whether a type is `Unaligned`.

# Safety

*This section describes what is required in order for `T: Unaligned`, and
what unsafe code may assume of such types. If you don't plan on implementing
`Unaligned` manually, and you don't plan on writing unsafe code that
operates on `Unaligned` types, then you don't need to read this section.*

If `T: Unaligned`, then unsafe code may assume that it is sound to produce a
reference to `T` at any memory location regardless of alignment. If a type
is marked as `Unaligned` which violates this contract, it may cause
undefined behavior.

`#[derive(Unaligned)]` only permits [types which satisfy these
requirements][derive-analysis].

[derive]: zerocopy_derive::Unaligned
[derive-analysis]: zerocopy_derive::Unaligned#analysis



## Module: byte_slice

Traits for types that encapsulate a `[u8]`.

These traits are used to bound the `B` parameter of [`Ref`].



## Module: byteorder

Byte order-aware numeric primitives.

This module contains equivalents of the native multi-byte integer types with
no alignment requirement and supporting byte order conversions.

For each native multi-byte integer type - `u16`, `i16`, `u32`, etc - and
floating point type - `f32` and `f64` - an equivalent type is defined by
this module - [`U16`], [`I16`], [`U32`], [`F32`], [`F64`], etc. Unlike their
native counterparts, these types have alignment 1, and take a type parameter
specifying the byte order in which the bytes are stored in memory. Each type
implements this crate's relevant conversion and marker traits.

These two properties, taken together, make these types useful for defining
data structures whose memory layout matches a wire format such as that of a
network protocol or a file format. Such formats often have multi-byte values
at offsets that do not respect the alignment requirements of the equivalent
native types, and stored in a byte order not necessarily the same as that of
the target platform.

Type aliases are provided for common byte orders in the [`big_endian`],
[`little_endian`], [`network_endian`], and [`native_endian`] submodules.
Note that network-endian is a synonym for big-endian.

# Example

One use of these types is for representing network packet formats, such as
UDP:

```rust
use zerocopy::{*, byteorder::network_endian::U16};
# use zerocopy_derive::*;

#[derive(FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C)]
struct UdpHeader {
    src_port: U16,
    dst_port: U16,
    length: U16,
    checksum: U16,
}

#[derive(FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
struct UdpPacket {
    header: UdpHeader,
    body: [u8],
}

impl UdpPacket {
    fn parse(bytes: &[u8]) -> Option<&UdpPacket> {
        UdpPacket::ref_from_bytes(bytes).ok()
    }
}
```



## Module: error

Types related to error reporting.

## Single failure mode errors

Generally speaking, zerocopy's conversions may fail for one of up to three
reasons:
- [`AlignmentError`]: the conversion source was improperly aligned
- [`SizeError`]: the conversion source was of incorrect size
- [`ValidityError`]: the conversion source contained invalid data

Methods that only have one failure mode, like
[`FromBytes::read_from_bytes`], return that mode's corresponding error type
directly.

## Compound errors

Conversion methods that have either two or three possible failure modes
return one of these error types:
- [`CastError`]: the error type of reference conversions
- [`TryCastError`]: the error type of fallible reference conversions
- [`TryReadError`]: the error type of fallible read conversions

## [`Unaligned`] destination types

For [`Unaligned`] destination types, alignment errors are impossible. All
compound error types support infallibly discarding the alignment error via
[`From`] so long as `Dst: Unaligned`. For example, see [`<SizeError as
From<ConvertError>>::from`][size-error-from].

[size-error-from]: struct.SizeError.html#method.from-1

## Accessing the conversion source

All error types provide an `into_src` method that converts the error into
the source value underlying the failed conversion.

## Display formatting

All error types provide a `Display` implementation that produces a
human-readable error message. When `debug_assertions` are enabled, these
error messages are verbose and may include potentially sensitive
information, including:

- the names of the involved types
- the sizes of the involved types
- the addresses of the involved types
- the contents of the involved types

When `debug_assertions` are disabled (as is default for `release` builds),
such potentially sensitive information is excluded.

In the future, we may support manually configuring this behavior. If you are
interested in this feature, [let us know on GitHub][issue-1457] so we know
to prioritize it.

[issue-1457]: https://github.com/google/zerocopy/issues/1457

## Validation order

Our conversion methods typically check alignment, then size, then bit
validity. However, we do not guarantee that this is always the case, and
this behavior may change between releases.

## `Send`, `Sync`, and `'static`

Our error types are `Send`, `Sync`, and `'static` when their `Src` parameter
is `Send`, `Sync`, or `'static`, respectively. This can cause issues when an
error is sent or synchronized across threads; e.g.:

```compile_fail,E0515
use zerocopy::*;

let result: SizeError<&[u8], u32> = std::thread::spawn(|| {
    let source = &mut [0u8, 1, 2][..];
    // Try (and fail) to read a `u32` from `source`.
    u32::read_from_bytes(source).unwrap_err()
}).join().unwrap();
```

To work around this, use [`map_src`][CastError::map_src] to convert the
source parameter to an unproblematic type; e.g.:

```
use zerocopy::*;

let result: SizeError<(), u32> = std::thread::spawn(|| {
    let source = &mut [0u8, 1, 2][..];
    // Try (and fail) to read a `u32` from `source`.
    u32::read_from_bytes(source).unwrap_err()
        // Erase the error source.
        .map_src(drop)
}).join().unwrap();
```

Alternatively, use `.to_string()` to eagerly convert the error into a
human-readable message; e.g.:

```
use zerocopy::*;

let result: Result<u32, String> = std::thread::spawn(|| {
    let source = &mut [0u8, 1, 2][..];
    // Try (and fail) to read a `u32` from `source`.
    u32::read_from_bytes(source)
        // Eagerly render the error message.
        .map_err(|err| err.to_string())
}).join().unwrap();
```



## zerocopy::include_value

*Declarative Macro*

Includes a file and safely transmutes it to a value of an arbitrary type.

The file will be included as a byte array, `[u8; N]`, which will be
transmuted to another type, `T`. `T` is inferred from the calling context,
and must implement [`FromBytes`].

The file is located relative to the current file (similarly to how modules
are found). The provided path is interpreted in a platform-specific way at
compile time. So, for instance, an invocation with a Windows path containing
backslashes `\` would not compile correctly on Unix.

`include_value!` is ignorant of byte order. For byte order-aware types, see
the [`byteorder`] module.

[`FromBytes`]: crate::FromBytes
[`byteorder`]: crate::byteorder

# Examples

Assume there are two files in the same directory with the following
contents:

File `data` (no trailing newline):

```text
abcd
```

File `main.rs`:

```rust
use zerocopy::include_value;
# macro_rules! include_value {
# ($file:expr) => { zerocopy::include_value!(concat!("../testdata/include_value/", $file)) };
# }

fn main() {
    let as_u32: u32 = include_value!("data");
    assert_eq!(as_u32, u32::from_ne_bytes([b'a', b'b', b'c', b'd']));
    let as_i32: i32 = include_value!("data");
    assert_eq!(as_i32, i32::from_ne_bytes([b'a', b'b', b'c', b'd']));
}
```

# Use in `const` contexts

This macro can be invoked in `const` contexts.

```rust
macro_rules! include_value {
    ($file:expr $(,)?) => { ... };
}
```



## zerocopy::transmute

*Declarative Macro*

Safely transmutes a value of one type to a value of another type of the same
size.

This macro behaves like an invocation of this function:

```ignore
const fn transmute<Src, Dst>(src: Src) -> Dst
where
    Src: IntoBytes,
    Dst: FromBytes,
    size_of::<Src>() == size_of::<Dst>(),
{
# /*
    ...
# */
}
```

However, unlike a function, this macro can only be invoked when the types of
`Src` and `Dst` are completely concrete. The types `Src` and `Dst` are
inferred from the calling context; they cannot be explicitly specified in
the macro invocation.

Note that the `Src` produced by the expression `$e` will *not* be dropped.
Semantically, its bits will be copied into a new value of type `Dst`, the
original `Src` will be forgotten, and the value of type `Dst` will be
returned.

# `#![allow(shrink)]`

If `#![allow(shrink)]` is provided, `transmute!` additionally supports
transmutations that shrink the size of the value; e.g.:

```
# use zerocopy::transmute;
let u: u32 = transmute!(#![allow(shrink)] 0u64);
assert_eq!(u, 0u32);
```

# Examples

```
# use zerocopy::transmute;
let one_dimensional: [u8; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

let two_dimensional: [[u8; 4]; 2] = transmute!(one_dimensional);

assert_eq!(two_dimensional, [[0, 1, 2, 3], [4, 5, 6, 7]]);
```

# Use in `const` contexts

This macro can be invoked in `const` contexts.

<h2 id='method.transmute.codegen'>
    <a class='doc-anchor' href='#method.transmute.codegen'>§</a>
    Code Generation
</h2>

 This abstraction is safe and cheap, but does not necessarily
 have zero runtime cost. The codegen you experience in practice
 will depend on optimization level, the layout of the destination
 type, and what the compiler can prove about the source.


<div class='codegen-tabs' style='--arity: 4'>
    <details name='tab-transmute' style='--n: 1'>
        <summary><h6>Format</h6></summary>
        <div>

 ```ignore
use zerocopy_derive::*;

// The only valid value of this type are the bytes `0xC0C0`.
#[derive(TryFromBytes, KnownLayout, Immutable, IntoBytes)]
#[repr(u16)]
pub enum C0C0 {
    _XC0C0 = 0xC0C0,
}

macro_rules! define_packet {
    ($name: ident, $trait: ident, $leading_field: ty) => {
        #[derive($trait, KnownLayout, Immutable, IntoBytes)]
        #[repr(C, align(2))]
        pub struct $name {
            magic_number: $leading_field,
            mug_size: u8,
            temperature: u8,
            marshmallows: [u8; 2],
        }
    };
}

/// Packet begins with bytes 0xC0C0.
define_packet!(CocoPacket, TryFromBytes, C0C0);

/// Packet begins with any two bytes.
define_packet!(LocoPacket, FromBytes, [u8; 2]);

 ```

</div>
    </details>
    <details name='tab-transmute' style='--n: 2'>
        <summary><h6>Benchmark</h6></summary>
        <div>

 ```ignore
use zerocopy::Unalign;
use zerocopy_derive::*;

#[path = "formats/coco_static_size.rs"]
mod format;

#[derive(IntoBytes, KnownLayout, Immutable)]
#[repr(C)]
struct MinimalViableSource {
    bytes: [u8; 6],
}

#[unsafe(no_mangle)]
fn bench_transmute(source: MinimalViableSource) -> Unalign<format::LocoPacket> {
    zerocopy::transmute!(source)
}

 ```

</div>
    </details>
    <details name='tab-transmute' style='--n: 3'open>
        <summary><h6>Assembly</h6></summary>
        <div>

 ```plain
bench_transmute:
	mov rax, rdi
	ret

 ```

</div>
    </details>
    <details name='tab-transmute' style='--n: 4'>
        <summary><h6>Machine Code Analysis</h6></summary>
        <div>

 ```plain
Iterations:        100
Instructions:      200
Total Cycles:      104
Total uOps:        200

Dispatch Width:    4
uOps Per Cycle:    1.92
IPC:               1.92
Block RThroughput: 1.0


Instruction Info:
[1]: #uOps
[2]: Latency
[3]: RThroughput
[4]: MayLoad
[5]: MayStore
[6]: HasSideEffects (U)

[1]    [2]    [3]    [4]    [5]    [6]    Instructions:
 1      1     0.33                        mov	rax, rdi
 1      1     1.00                  U     ret


Resources:
[0]   - SBDivider
[1]   - SBFPDivider
[2]   - SBPort0
[3]   - SBPort1
[4]   - SBPort4
[5]   - SBPort5
[6.0] - SBPort23
[6.1] - SBPort23


Resource pressure per iteration:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  
 -      -     0.49   0.50    -     1.01    -      -     

Resource pressure by instruction:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  Instructions:
 -      -     0.49   0.50    -     0.01    -      -     mov	rax, rdi
 -      -      -      -      -     1.00    -      -     ret

 ```

</div>
    </details></div>

```rust
macro_rules! transmute {
    (#![allow(shrink)] $e:expr) => { ... };
    ($e:expr) => { ... };
}
```



## zerocopy::transmute_mut

*Declarative Macro*

Safely transmutes a mutable reference of one type to a mutable reference of
another type of the same size and compatible alignment.

This macro behaves like an invocation of this function:

```ignore
const fn transmute_mut<'src, 'dst, Src, Dst>(src: &'src mut Src) -> &'dst mut Dst
where
    'src: 'dst,
    Src: FromBytes + IntoBytes + ?Sized,
    Dst: FromBytes + IntoBytes + ?Sized,
    align_of::<Src>() >= align_of::<Dst>(),
    size_compatible::<Src, Dst>(),
{
# /*
    ...
# */
}
```

The types `Src` and `Dst` are inferred from the calling context; they cannot
be explicitly specified in the macro invocation.

# Size compatibility

`transmute_mut!` supports transmuting between `Sized` types, between unsized
(i.e., `?Sized`) types, and from a `Sized` type to an unsized type. It
supports any transmutation that preserves the number of bytes of the
referent, even if doing so requires updating the metadata stored in an
unsized "fat" reference:

```
# use zerocopy::transmute_mut;
# use core::mem::size_of_val; // Not in the prelude on our MSRV
let src: &mut [[u8; 2]] = &mut [[0, 1], [2, 3]][..];
let dst: &mut [u8] = transmute_mut!(src);

assert_eq!(dst.len(), 4);
assert_eq!(dst, [0, 1, 2, 3]);
let dst_size = size_of_val(dst);
assert_eq!(src.len(), 2);
assert_eq!(size_of_val(src), dst_size);
```

# Errors

Violations of the alignment and size compatibility checks are detected
*after* the compiler performs monomorphization. This has two important
consequences.

First, it means that generic code will *never* fail these conditions:

```
# use zerocopy::{transmute_mut, FromBytes, IntoBytes, Immutable};
fn transmute_mut<Src, Dst>(src: &mut Src) -> &mut Dst
where
    Src: FromBytes + IntoBytes,
    Dst: FromBytes + IntoBytes,
{
    transmute_mut!(src)
}
```

Instead, failures will only be detected once generic code is instantiated
with concrete types:

```compile_fail,E0080
# use zerocopy::{transmute_mut, FromBytes, IntoBytes, Immutable};
#
# fn transmute_mut<Src, Dst>(src: &mut Src) -> &mut Dst
# where
#     Src: FromBytes + IntoBytes,
#     Dst: FromBytes + IntoBytes,
# {
#     transmute_mut!(src)
# }
let src: &mut u16 = &mut 0;
let dst: &mut u8 = transmute_mut(src);
```

Second, the fact that violations are detected after monomorphization means
that `cargo check` will usually not detect errors, even when types are
concrete. Instead, `cargo build` must be used to detect such errors.


# Examples

Transmuting between `Sized` types:

```
# use zerocopy::transmute_mut;
let mut one_dimensional: [u8; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

let two_dimensional: &mut [[u8; 4]; 2] = transmute_mut!(&mut one_dimensional);

assert_eq!(two_dimensional, &[[0, 1, 2, 3], [4, 5, 6, 7]]);

two_dimensional.reverse();

assert_eq!(one_dimensional, [4, 5, 6, 7, 0, 1, 2, 3]);
```

Transmuting between unsized types:

```
# use {zerocopy::*, zerocopy_derive::*};
# type u16 = zerocopy::byteorder::native_endian::U16;
# type u32 = zerocopy::byteorder::native_endian::U32;
#[derive(KnownLayout, FromBytes, IntoBytes, Immutable)]
#[repr(C)]
struct SliceDst<T, U> {
    t: T,
    u: [U],
}

type Src = SliceDst<u32, u16>;
type Dst = SliceDst<u16, u8>;

let mut bytes = [0, 1, 2, 3, 4, 5, 6, 7];
let src = Src::mut_from_bytes(&mut bytes[..]).unwrap();
let dst: &mut Dst = transmute_mut!(src);

assert_eq!(dst.t.as_bytes(), [0, 1]);
assert_eq!(dst.u, [2, 3, 4, 5, 6, 7]);

assert_eq!(src.t.as_bytes(), [0, 1, 2, 3]);
assert_eq!(src.u.len(), 2);
assert_eq!(src.u.as_bytes(), [4, 5, 6, 7]);
```

```rust
macro_rules! transmute_mut {
    ($e:expr) => { ... };
}
```



## zerocopy::transmute_ref

*Declarative Macro*

Safely transmutes a mutable or immutable reference of one type to an
immutable reference of another type of the same size and compatible
alignment.

This macro behaves like an invocation of this function:

```ignore
fn transmute_ref<'src, 'dst, Src, Dst>(src: &'src Src) -> &'dst Dst
where
    'src: 'dst,
    Src: IntoBytes + Immutable + ?Sized,
    Dst: FromBytes + Immutable + ?Sized,
    align_of::<Src>() >= align_of::<Dst>(),
    size_compatible::<Src, Dst>(),
{
# /*
    ...
# */
}
```

The types `Src` and `Dst` are inferred from the calling context; they cannot
be explicitly specified in the macro invocation.

# Size compatibility

`transmute_ref!` supports transmuting between `Sized` types, between unsized
(i.e., `?Sized`) types, and from a `Sized` type to an unsized type. It
supports any transmutation that preserves the number of bytes of the
referent, even if doing so requires updating the metadata stored in an
unsized "fat" reference:

```
# use zerocopy::transmute_ref;
# use core::mem::size_of_val; // Not in the prelude on our MSRV
let src: &[[u8; 2]] = &[[0, 1], [2, 3]][..];
let dst: &[u8] = transmute_ref!(src);

assert_eq!(src.len(), 2);
assert_eq!(dst.len(), 4);
assert_eq!(dst, [0, 1, 2, 3]);
assert_eq!(size_of_val(src), size_of_val(dst));
```

# Errors

Violations of the alignment and size compatibility checks are detected
*after* the compiler performs monomorphization. This has two important
consequences.

First, it means that generic code will *never* fail these conditions:

```
# use zerocopy::{transmute_ref, FromBytes, IntoBytes, Immutable};
fn transmute_ref<Src, Dst>(src: &Src) -> &Dst
where
    Src: IntoBytes + Immutable,
    Dst: FromBytes + Immutable,
{
    transmute_ref!(src)
}
```

Instead, failures will only be detected once generic code is instantiated
with concrete types:

```compile_fail,E0080
# use zerocopy::{transmute_ref, FromBytes, IntoBytes, Immutable};
#
# fn transmute_ref<Src, Dst>(src: &Src) -> &Dst
# where
#     Src: IntoBytes + Immutable,
#     Dst: FromBytes + Immutable,
# {
#     transmute_ref!(src)
# }
let src: &u16 = &0;
let dst: &u8 = transmute_ref(src);
```

Second, the fact that violations are detected after monomorphization means
that `cargo check` will usually not detect errors, even when types are
concrete. Instead, `cargo build` must be used to detect such errors.

# Examples

Transmuting between `Sized` types:

```
# use zerocopy::transmute_ref;
let one_dimensional: [u8; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

let two_dimensional: &[[u8; 4]; 2] = transmute_ref!(&one_dimensional);

assert_eq!(two_dimensional, &[[0, 1, 2, 3], [4, 5, 6, 7]]);
```

Transmuting between unsized types:

```
# use {zerocopy::*, zerocopy_derive::*};
#[derive(KnownLayout, FromBytes, IntoBytes, Immutable)]
#[repr(C)]
struct SliceDst<T, U> {
    t: T,
    u: [U],
}

// Unalign gives all fields alignment 1, so neither `Src` nor `Dst` contain padding.
type Src = SliceDst<Unalign<u32>, Unalign<u16>>;
type Dst = SliceDst<Unalign<u16>, u8>;

let src = Src::ref_from_bytes(&[0, 1, 2, 3, 4, 5, 6, 7]).unwrap();
let dst: &Dst = transmute_ref!(src);

assert_eq!(src.t.as_bytes(), [0, 1, 2, 3]);
assert_eq!(src.u.len(), 2);
assert_eq!(src.u.as_bytes(), [4, 5, 6, 7]);

assert_eq!(dst.t.as_bytes(), [0, 1]);
assert_eq!(dst.u, [2, 3, 4, 5, 6, 7]);
```

# Use in `const` contexts

This macro can be invoked in `const` contexts only when `Src: Sized` and
`Dst: Sized`.

<h2 id='method.transmute_ref.codegen'>
    <a class='doc-anchor' href='#method.transmute_ref.codegen'>§</a>
    Code Generation
</h2>

 This abstraction is safe and cheap, but does not necessarily
 have zero runtime cost. The codegen you experience in practice
 will depend on optimization level, the layout of the destination
 type, and what the compiler can prove about the source.


 The below examples illustrate typical codegen for
 increasingly complex types:


<div class='codegen-tabs' style='--arity: 2'>
    <details name='tab-transmute_ref' style='--n: 1'open>
        <summary><h6>Sized</h6></summary>
        <div>


<div class='codegen-tabs' style='--arity: 4'>
    <details name='tab-transmute_ref_static_size' style='--n: 1'>
        <summary><h6>Format</h6></summary>
        <div>

 ```ignore
use zerocopy_derive::*;

// The only valid value of this type are the bytes `0xC0C0`.
#[derive(TryFromBytes, KnownLayout, Immutable, IntoBytes)]
#[repr(u16)]
pub enum C0C0 {
    _XC0C0 = 0xC0C0,
}

macro_rules! define_packet {
    ($name: ident, $trait: ident, $leading_field: ty) => {
        #[derive($trait, KnownLayout, Immutable, IntoBytes)]
        #[repr(C, align(2))]
        pub struct $name {
            magic_number: $leading_field,
            mug_size: u8,
            temperature: u8,
            marshmallows: [u8; 2],
        }
    };
}

/// Packet begins with bytes 0xC0C0.
define_packet!(CocoPacket, TryFromBytes, C0C0);

/// Packet begins with any two bytes.
define_packet!(LocoPacket, FromBytes, [u8; 2]);

 ```

</div>
    </details>
    <details name='tab-transmute_ref_static_size' style='--n: 2'>
        <summary><h6>Benchmark</h6></summary>
        <div>

 ```ignore
use zerocopy_derive::*;

#[path = "formats/coco_static_size.rs"]
mod format;

#[derive(IntoBytes, KnownLayout, Immutable)]
#[repr(C, align(2))]
struct MinimalViableSource {
    bytes: [u8; 6],
}

#[unsafe(no_mangle)]
fn bench_transmute_ref_static_size(source: &MinimalViableSource) -> &format::LocoPacket {
    zerocopy::transmute_ref!(source)
}

 ```

</div>
    </details>
    <details name='tab-transmute_ref_static_size' style='--n: 3'open>
        <summary><h6>Assembly</h6></summary>
        <div>

 ```plain
bench_transmute_ref_static_size:
	mov rax, rdi
	ret

 ```

</div>
    </details>
    <details name='tab-transmute_ref_static_size' style='--n: 4'>
        <summary><h6>Machine Code Analysis</h6></summary>
        <div>

 ```plain
Iterations:        100
Instructions:      200
Total Cycles:      104
Total uOps:        200

Dispatch Width:    4
uOps Per Cycle:    1.92
IPC:               1.92
Block RThroughput: 1.0


Instruction Info:
[1]: #uOps
[2]: Latency
[3]: RThroughput
[4]: MayLoad
[5]: MayStore
[6]: HasSideEffects (U)

[1]    [2]    [3]    [4]    [5]    [6]    Instructions:
 1      1     0.33                        mov	rax, rdi
 1      1     1.00                  U     ret


Resources:
[0]   - SBDivider
[1]   - SBFPDivider
[2]   - SBPort0
[3]   - SBPort1
[4]   - SBPort4
[5]   - SBPort5
[6.0] - SBPort23
[6.1] - SBPort23


Resource pressure per iteration:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  
 -      -     0.49   0.50    -     1.01    -      -     

Resource pressure by instruction:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  Instructions:
 -      -     0.49   0.50    -     0.01    -      -     mov	rax, rdi
 -      -      -      -      -     1.00    -      -     ret

 ```

</div>
    </details></div>

</div>
    </details>
    <details name='tab-transmute_ref' style='--n: 2'>
        <summary><h6>Unsized</h6></summary>
        <div>


<div class='codegen-tabs' style='--arity: 4'>
    <details name='tab-transmute_ref_dynamic_size' style='--n: 1'>
        <summary><h6>Format</h6></summary>
        <div>

 ```ignore
use zerocopy_derive::*;

// The only valid value of this type are the bytes `0xC0C0`.
#[derive(TryFromBytes, KnownLayout, Immutable, IntoBytes)]
#[repr(u16)]
pub enum C0C0 {
    _XC0C0 = 0xC0C0,
}

macro_rules! define_packet {
    ($name: ident, $trait: ident, $leading_field: ty) => {
        #[derive($trait, KnownLayout, Immutable, IntoBytes, SplitAt)]
        #[repr(C, align(2))]
        pub struct $name {
            magic_number: $leading_field,
            mug_size: u8,
            temperature: u8,
            marshmallows: [[u8; 2]],
        }
    };
}

/// Packet begins with bytes 0xC0C0.
define_packet!(CocoPacket, TryFromBytes, C0C0);

/// Packet begins with any two bytes.
define_packet!(LocoPacket, FromBytes, [u8; 2]);

 ```

</div>
    </details>
    <details name='tab-transmute_ref_dynamic_size' style='--n: 2'>
        <summary><h6>Benchmark</h6></summary>
        <div>

 ```ignore
use zerocopy_derive::*;

#[path = "formats/coco_dynamic_size.rs"]
mod format;

#[derive(IntoBytes, KnownLayout, Immutable)]
#[repr(C, align(2))]
struct MinimalViableSource {
    header: [u8; 6],
    trailer: [[u8; 2]],
}

#[unsafe(no_mangle)]
fn bench_transmute_ref_dynamic_size(source: &MinimalViableSource) -> &format::LocoPacket {
    zerocopy::transmute_ref!(source)
}

 ```

</div>
    </details>
    <details name='tab-transmute_ref_dynamic_size' style='--n: 3'open>
        <summary><h6>Assembly</h6></summary>
        <div>

 ```plain
bench_transmute_ref_dynamic_size:
	mov rax, rdi
	lea rdx, [rsi + 1]
	ret

 ```

</div>
    </details>
    <details name='tab-transmute_ref_dynamic_size' style='--n: 4'>
        <summary><h6>Machine Code Analysis</h6></summary>
        <div>

 ```plain
Iterations:        100
Instructions:      300
Total Cycles:      104
Total uOps:        300

Dispatch Width:    4
uOps Per Cycle:    2.88
IPC:               2.88
Block RThroughput: 1.0


Instruction Info:
[1]: #uOps
[2]: Latency
[3]: RThroughput
[4]: MayLoad
[5]: MayStore
[6]: HasSideEffects (U)

[1]    [2]    [3]    [4]    [5]    [6]    Instructions:
 1      1     0.33                        mov	rax, rdi
 1      1     0.50                        lea	rdx, [rsi + 1]
 1      1     1.00                  U     ret


Resources:
[0]   - SBDivider
[1]   - SBFPDivider
[2]   - SBPort0
[3]   - SBPort1
[4]   - SBPort4
[5]   - SBPort5
[6.0] - SBPort23
[6.1] - SBPort23


Resource pressure per iteration:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  
 -      -     0.99   1.00    -     1.01    -      -     

Resource pressure by instruction:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  Instructions:
 -      -     0.99    -      -     0.01    -      -     mov	rax, rdi
 -      -      -     1.00    -      -      -      -     lea	rdx, [rsi + 1]
 -      -      -      -      -     1.00    -      -     ret

 ```

</div>
    </details></div>

</div>
    </details></div>

```rust
macro_rules! transmute_ref {
    ($e:expr) => { ... };
}
```



## zerocopy::try_transmute

*Declarative Macro*

Conditionally transmutes a value of one type to a value of another type of
the same size.

This macro behaves like an invocation of this function:

```ignore
fn try_transmute<Src, Dst>(src: Src) -> Result<Dst, ValidityError<Src, Dst>>
where
    Src: IntoBytes,
    Dst: TryFromBytes,
    size_of::<Src>() == size_of::<Dst>(),
{
# /*
    ...
# */
}
```

However, unlike a function, this macro can only be invoked when the types of
`Src` and `Dst` are completely concrete. The types `Src` and `Dst` are
inferred from the calling context; they cannot be explicitly specified in
the macro invocation.

Note that the `Src` produced by the expression `$e` will *not* be dropped.
Semantically, its bits will be copied into a new value of type `Dst`, the
original `Src` will be forgotten, and the value of type `Dst` will be
returned.

# Examples

```
# use zerocopy::*;
// 0u8 → bool = false
assert_eq!(try_transmute!(0u8), Ok(false));

// 1u8 → bool = true
 assert_eq!(try_transmute!(1u8), Ok(true));

// 2u8 → bool = error
assert!(matches!(
    try_transmute!(2u8),
    Result::<bool, _>::Err(ValidityError { .. })
));
```

<h2 id='method.try_transmute.codegen'>
    <a class='doc-anchor' href='#method.try_transmute.codegen'>§</a>
    Code Generation
</h2>

 This abstraction is safe and cheap, but does not necessarily
 have zero runtime cost. The codegen you experience in practice
 will depend on optimization level, the layout of the destination
 type, and what the compiler can prove about the source.


<div class='codegen-tabs' style='--arity: 4'>
    <details name='tab-try_transmute' style='--n: 1'>
        <summary><h6>Format</h6></summary>
        <div>

 ```ignore
use zerocopy_derive::*;

// The only valid value of this type are the bytes `0xC0C0`.
#[derive(TryFromBytes, KnownLayout, Immutable, IntoBytes)]
#[repr(u16)]
pub enum C0C0 {
    _XC0C0 = 0xC0C0,
}

macro_rules! define_packet {
    ($name: ident, $trait: ident, $leading_field: ty) => {
        #[derive($trait, KnownLayout, Immutable, IntoBytes)]
        #[repr(C, align(2))]
        pub struct $name {
            magic_number: $leading_field,
            mug_size: u8,
            temperature: u8,
            marshmallows: [u8; 2],
        }
    };
}

/// Packet begins with bytes 0xC0C0.
define_packet!(CocoPacket, TryFromBytes, C0C0);

/// Packet begins with any two bytes.
define_packet!(LocoPacket, FromBytes, [u8; 2]);

 ```

</div>
    </details>
    <details name='tab-try_transmute' style='--n: 2'>
        <summary><h6>Benchmark</h6></summary>
        <div>

 ```ignore
use zerocopy::Unalign;
use zerocopy_derive::*;

#[path = "formats/coco_static_size.rs"]
mod format;

#[derive(IntoBytes, KnownLayout, Immutable)]
#[repr(C)]
struct MinimalViableSource {
    bytes: [u8; 6],
}

#[unsafe(no_mangle)]
fn bench_try_transmute(source: MinimalViableSource) -> Option<Unalign<format::CocoPacket>> {
    zerocopy::try_transmute!(source).ok()
}

 ```

</div>
    </details>
    <details name='tab-try_transmute' style='--n: 3'open>
        <summary><h6>Assembly</h6></summary>
        <div>

 ```plain
bench_try_transmute:
	movzx ecx, di
	xor eax, eax
	cmp ecx, 49344
	sete al
	and rdi, -65536
	xor rax, 49345
	or rax, rdi
	ret

 ```

</div>
    </details>
    <details name='tab-try_transmute' style='--n: 4'>
        <summary><h6>Machine Code Analysis</h6></summary>
        <div>

 ```plain
Iterations:        100
Instructions:      800
Total Cycles:      238
Total uOps:        800

Dispatch Width:    4
uOps Per Cycle:    3.36
IPC:               3.36
Block RThroughput: 2.0


Instruction Info:
[1]: #uOps
[2]: Latency
[3]: RThroughput
[4]: MayLoad
[5]: MayStore
[6]: HasSideEffects (U)

[1]    [2]    [3]    [4]    [5]    [6]    Instructions:
 1      1     0.33                        movzx	ecx, di
 1      0     0.25                        xor	eax, eax
 1      1     0.33                        cmp	ecx, 49344
 1      1     0.50                        sete	al
 1      1     0.33                        and	rdi, -65536
 1      1     0.33                        xor	rax, 49345
 1      1     0.33                        or	rax, rdi
 1      1     1.00                  U     ret


Resources:
[0]   - SBDivider
[1]   - SBFPDivider
[2]   - SBPort0
[3]   - SBPort1
[4]   - SBPort4
[5]   - SBPort5
[6.0] - SBPort23
[6.1] - SBPort23


Resource pressure per iteration:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  
 -      -     2.33   2.33    -     2.34    -      -     

Resource pressure by instruction:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  Instructions:
 -      -     0.32   0.67    -     0.01    -      -     movzx	ecx, di
 -      -      -      -      -      -      -      -     xor	eax, eax
 -      -     0.33   0.67    -      -      -      -     cmp	ecx, 49344
 -      -     1.00    -      -      -      -      -     sete	al
 -      -     0.67   0.33    -      -      -      -     and	rdi, -65536
 -      -      -     0.66    -     0.34    -      -     xor	rax, 49345
 -      -     0.01    -      -     0.99    -      -     or	rax, rdi
 -      -      -      -      -     1.00    -      -     ret

 ```

</div>
    </details></div>

```rust
macro_rules! try_transmute {
    ($e:expr) => { ... };
}
```



## zerocopy::try_transmute_mut

*Declarative Macro*

Conditionally transmutes a mutable reference of one type to a mutable
reference of another type of the same size and compatible alignment.

*Note that while the **value** of the referent is checked for validity at
runtime, the **size** and **alignment** are checked at compile time. For
conversions which are fallible with respect to size and alignment, see the
methods on [`TryFromBytes`].*

This macro behaves like an invocation of this function:

```ignore
fn try_transmute_mut<Src, Dst>(src: &mut Src) -> Result<&mut Dst, ValidityError<&mut Src, Dst>>
where
    Src: FromBytes + IntoBytes + ?Sized,
    Dst: TryFromBytes + IntoBytes + ?Sized,
    align_of::<Src>() >= align_of::<Dst>(),
    size_compatible::<Src, Dst>(),
{
# /*
    ...
# */
}
```

The types `Src` and `Dst` are inferred from the calling context; they cannot
be explicitly specified in the macro invocation.

[`TryFromBytes`]: crate::TryFromBytes

# Size compatibility

`try_transmute_mut!` supports transmuting between `Sized` types, between
unsized (i.e., `?Sized`) types, and from a `Sized` type to an unsized type.
It supports any transmutation that preserves the number of bytes of the
referent, even if doing so requires updating the metadata stored in an
unsized "fat" reference:

```
# use zerocopy::try_transmute_mut;
# use core::mem::size_of_val; // Not in the prelude on our MSRV
let src: &mut [[u8; 2]] = &mut [[0, 1], [2, 3]][..];
let dst: &mut [u8] = try_transmute_mut!(src).unwrap();

assert_eq!(dst.len(), 4);
assert_eq!(dst, [0, 1, 2, 3]);
let dst_size = size_of_val(dst);
assert_eq!(src.len(), 2);
assert_eq!(size_of_val(src), dst_size);
```

# Examples

Transmuting between `Sized` types:

```
# use zerocopy::*;
// 0u8 → bool = false
let src = &mut 0u8;
assert_eq!(try_transmute_mut!(src), Ok(&mut false));

// 1u8 → bool = true
let src = &mut 1u8;
 assert_eq!(try_transmute_mut!(src), Ok(&mut true));

// 2u8 → bool = error
let src = &mut 2u8;
assert!(matches!(
    try_transmute_mut!(src),
    Result::<&mut bool, _>::Err(ValidityError { .. })
));
```

Transmuting between unsized types:

```
# use {zerocopy::*, zerocopy_derive::*};
# type u16 = zerocopy::byteorder::native_endian::U16;
# type u32 = zerocopy::byteorder::native_endian::U32;
#[derive(KnownLayout, FromBytes, IntoBytes, Immutable)]
#[repr(C)]
struct SliceDst<T, U> {
    t: T,
    u: [U],
}

type Src = SliceDst<u32, u16>;
type Dst = SliceDst<u16, bool>;

let mut bytes = [0, 1, 0, 1, 0, 1, 0, 1];
let src = Src::mut_from_bytes(&mut bytes).unwrap();

assert_eq!(src.t.as_bytes(), [0, 1, 0, 1]);
assert_eq!(src.u.len(), 2);
assert_eq!(src.u.as_bytes(), [0, 1, 0, 1]);

let dst: &Dst = try_transmute_mut!(src).unwrap();

assert_eq!(dst.t.as_bytes(), [0, 1]);
assert_eq!(dst.u, [false, true, false, true, false, true]);
```

```rust
macro_rules! try_transmute_mut {
    ($e:expr) => { ... };
}
```



## zerocopy::try_transmute_ref

*Declarative Macro*

Conditionally transmutes a mutable or immutable reference of one type to an
immutable reference of another type of the same size and compatible
alignment.

*Note that while the **value** of the referent is checked for validity at
runtime, the **size** and **alignment** are checked at compile time. For
conversions which are fallible with respect to size and alignment, see the
methods on [`TryFromBytes`].*

This macro behaves like an invocation of this function:

```ignore
fn try_transmute_ref<Src, Dst>(src: &Src) -> Result<&Dst, ValidityError<&Src, Dst>>
where
    Src: IntoBytes + Immutable + ?Sized,
    Dst: TryFromBytes + Immutable + ?Sized,
    align_of::<Src>() >= align_of::<Dst>(),
    size_compatible::<Src, Dst>(),
{
# /*
    ...
# */
}
```

The types `Src` and `Dst` are inferred from the calling context; they cannot
be explicitly specified in the macro invocation.

[`TryFromBytes`]: crate::TryFromBytes

# Size compatibility

`try_transmute_ref!` supports transmuting between `Sized` types, between
unsized (i.e., `?Sized`) types, and from a `Sized` type to an unsized type.
It supports any transmutation that preserves the number of bytes of the
referent, even if doing so requires updating the metadata stored in an
unsized "fat" reference:

```
# use zerocopy::try_transmute_ref;
# use core::mem::size_of_val; // Not in the prelude on our MSRV
let src: &[[u8; 2]] = &[[0, 1], [2, 3]][..];
let dst: &[u8] = try_transmute_ref!(src).unwrap();

assert_eq!(src.len(), 2);
assert_eq!(dst.len(), 4);
assert_eq!(dst, [0, 1, 2, 3]);
assert_eq!(size_of_val(src), size_of_val(dst));
```

# Examples

Transmuting between `Sized` types:

```
# use zerocopy::*;
// 0u8 → bool = false
assert_eq!(try_transmute_ref!(&0u8), Ok(&false));

// 1u8 → bool = true
 assert_eq!(try_transmute_ref!(&1u8), Ok(&true));

// 2u8 → bool = error
assert!(matches!(
    try_transmute_ref!(&2u8),
    Result::<&bool, _>::Err(ValidityError { .. })
));
```

Transmuting between unsized types:

```
# use {zerocopy::*, zerocopy_derive::*};
# type u16 = zerocopy::byteorder::native_endian::U16;
# type u32 = zerocopy::byteorder::native_endian::U32;
#[derive(KnownLayout, FromBytes, IntoBytes, Immutable)]
#[repr(C)]
struct SliceDst<T, U> {
    t: T,
    u: [U],
}

type Src = SliceDst<u32, u16>;
type Dst = SliceDst<u16, bool>;

let src = Src::ref_from_bytes(&[0, 1, 0, 1, 0, 1, 0, 1]).unwrap();
let dst: &Dst = try_transmute_ref!(src).unwrap();

assert_eq!(src.t.as_bytes(), [0, 1, 0, 1]);
assert_eq!(src.u.len(), 2);
assert_eq!(src.u.as_bytes(), [0, 1, 0, 1]);

assert_eq!(dst.t.as_bytes(), [0, 1]);
assert_eq!(dst.u, [false, true, false, true, false, true]);
```

<h2 id='method.try_transmute_ref.codegen'>
    <a class='doc-anchor' href='#method.try_transmute_ref.codegen'>§</a>
    Code Generation
</h2>

 This abstraction is safe and cheap, but does not necessarily
 have zero runtime cost. The codegen you experience in practice
 will depend on optimization level, the layout of the destination
 type, and what the compiler can prove about the source.


 The below examples illustrate typical codegen for
 increasingly complex types:


<div class='codegen-tabs' style='--arity: 2'>
    <details name='tab-try_transmute_ref' style='--n: 1'open>
        <summary><h6>Sized</h6></summary>
        <div>


<div class='codegen-tabs' style='--arity: 4'>
    <details name='tab-try_transmute_ref_static_size' style='--n: 1'>
        <summary><h6>Format</h6></summary>
        <div>

 ```ignore
use zerocopy_derive::*;

// The only valid value of this type are the bytes `0xC0C0`.
#[derive(TryFromBytes, KnownLayout, Immutable, IntoBytes)]
#[repr(u16)]
pub enum C0C0 {
    _XC0C0 = 0xC0C0,
}

macro_rules! define_packet {
    ($name: ident, $trait: ident, $leading_field: ty) => {
        #[derive($trait, KnownLayout, Immutable, IntoBytes)]
        #[repr(C, align(2))]
        pub struct $name {
            magic_number: $leading_field,
            mug_size: u8,
            temperature: u8,
            marshmallows: [u8; 2],
        }
    };
}

/// Packet begins with bytes 0xC0C0.
define_packet!(CocoPacket, TryFromBytes, C0C0);

/// Packet begins with any two bytes.
define_packet!(LocoPacket, FromBytes, [u8; 2]);

 ```

</div>
    </details>
    <details name='tab-try_transmute_ref_static_size' style='--n: 2'>
        <summary><h6>Benchmark</h6></summary>
        <div>

 ```ignore
use zerocopy_derive::*;

#[path = "formats/coco_static_size.rs"]
mod format;

#[derive(IntoBytes, KnownLayout, Immutable)]
#[repr(C, align(2))]
struct MinimalViableSource {
    bytes: [u8; 6],
}

#[unsafe(no_mangle)]
fn bench_try_transmute_ref_static_size(
    source: &MinimalViableSource,
) -> Option<&format::CocoPacket> {
    zerocopy::try_transmute_ref!(source).ok()
}

 ```

</div>
    </details>
    <details name='tab-try_transmute_ref_static_size' style='--n: 3'open>
        <summary><h6>Assembly</h6></summary>
        <div>

 ```plain
bench_try_transmute_ref_static_size:
	xor eax, eax
	cmp word ptr [rdi], -16192
	cmove rax, rdi
	ret

 ```

</div>
    </details>
    <details name='tab-try_transmute_ref_static_size' style='--n: 4'>
        <summary><h6>Machine Code Analysis</h6></summary>
        <div>

 ```plain
Iterations:        100
Instructions:      400
Total Cycles:      160
Total uOps:        600

Dispatch Width:    4
uOps Per Cycle:    3.75
IPC:               2.50
Block RThroughput: 1.5


Instruction Info:
[1]: #uOps
[2]: Latency
[3]: RThroughput
[4]: MayLoad
[5]: MayStore
[6]: HasSideEffects (U)

[1]    [2]    [3]    [4]    [5]    [6]    Instructions:
 1      0     0.25                        xor	eax, eax
 2      6     0.50    *                   cmp	word ptr [rdi], -16192
 2      2     0.67                        cmove	rax, rdi
 1      1     1.00                  U     ret


Resources:
[0]   - SBDivider
[1]   - SBFPDivider
[2]   - SBPort0
[3]   - SBPort1
[4]   - SBPort4
[5]   - SBPort5
[6.0] - SBPort23
[6.1] - SBPort23


Resource pressure per iteration:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  
 -      -     1.02   1.48    -     1.50   0.50   0.50   

Resource pressure by instruction:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  Instructions:
 -      -      -      -      -      -      -      -     xor	eax, eax
 -      -     0.02   0.49    -     0.49   0.50   0.50   cmp	word ptr [rdi], -16192
 -      -     1.00   0.99    -     0.01    -      -     cmove	rax, rdi
 -      -      -      -      -     1.00    -      -     ret

 ```

</div>
    </details></div>

</div>
    </details>
    <details name='tab-try_transmute_ref' style='--n: 2'>
        <summary><h6>Unsized</h6></summary>
        <div>


<div class='codegen-tabs' style='--arity: 4'>
    <details name='tab-try_transmute_ref_dynamic_size' style='--n: 1'>
        <summary><h6>Format</h6></summary>
        <div>

 ```ignore
use zerocopy_derive::*;

// The only valid value of this type are the bytes `0xC0C0`.
#[derive(TryFromBytes, KnownLayout, Immutable, IntoBytes)]
#[repr(u16)]
pub enum C0C0 {
    _XC0C0 = 0xC0C0,
}

macro_rules! define_packet {
    ($name: ident, $trait: ident, $leading_field: ty) => {
        #[derive($trait, KnownLayout, Immutable, IntoBytes, SplitAt)]
        #[repr(C, align(2))]
        pub struct $name {
            magic_number: $leading_field,
            mug_size: u8,
            temperature: u8,
            marshmallows: [[u8; 2]],
        }
    };
}

/// Packet begins with bytes 0xC0C0.
define_packet!(CocoPacket, TryFromBytes, C0C0);

/// Packet begins with any two bytes.
define_packet!(LocoPacket, FromBytes, [u8; 2]);

 ```

</div>
    </details>
    <details name='tab-try_transmute_ref_dynamic_size' style='--n: 2'>
        <summary><h6>Benchmark</h6></summary>
        <div>

 ```ignore
use zerocopy_derive::*;

#[path = "formats/coco_dynamic_size.rs"]
mod format;

#[derive(IntoBytes, KnownLayout, Immutable)]
#[repr(C, align(2))]
struct MinimalViableSource {
    header: [u8; 6],
    trailer: [[u8; 2]],
}

#[unsafe(no_mangle)]
fn bench_try_transmute_ref_dynamic_size(
    source: &MinimalViableSource,
) -> Option<&format::CocoPacket> {
    zerocopy::try_transmute_ref!(source).ok()
}

 ```

</div>
    </details>
    <details name='tab-try_transmute_ref_dynamic_size' style='--n: 3'open>
        <summary><h6>Assembly</h6></summary>
        <div>

 ```plain
bench_try_transmute_ref_dynamic_size:
	lea rdx, [rsi + 1]
	xor eax, eax
	cmp word ptr [rdi], -16192
	cmove rax, rdi
	ret

 ```

</div>
    </details>
    <details name='tab-try_transmute_ref_dynamic_size' style='--n: 4'>
        <summary><h6>Machine Code Analysis</h6></summary>
        <div>

 ```plain
Iterations:        100
Instructions:      500
Total Cycles:      209
Total uOps:        700

Dispatch Width:    4
uOps Per Cycle:    3.35
IPC:               2.39
Block RThroughput: 1.8


Instruction Info:
[1]: #uOps
[2]: Latency
[3]: RThroughput
[4]: MayLoad
[5]: MayStore
[6]: HasSideEffects (U)

[1]    [2]    [3]    [4]    [5]    [6]    Instructions:
 1      1     0.50                        lea	rdx, [rsi + 1]
 1      0     0.25                        xor	eax, eax
 2      6     0.50    *                   cmp	word ptr [rdi], -16192
 2      2     0.67                        cmove	rax, rdi
 1      1     1.00                  U     ret


Resources:
[0]   - SBDivider
[1]   - SBFPDivider
[2]   - SBPort0
[3]   - SBPort1
[4]   - SBPort4
[5]   - SBPort5
[6.0] - SBPort23
[6.1] - SBPort23


Resource pressure per iteration:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  
 -      -     1.50   1.51    -     1.99   0.50   0.50   

Resource pressure by instruction:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  Instructions:
 -      -     0.51   0.49    -      -      -      -     lea	rdx, [rsi + 1]
 -      -      -      -      -      -      -      -     xor	eax, eax
 -      -      -     0.02    -     0.98   0.50   0.50   cmp	word ptr [rdi], -16192
 -      -     0.99   1.00    -     0.01    -      -     cmove	rax, rdi
 -      -      -      -      -     1.00    -      -     ret

 ```

</div>
    </details></div>

</div>
    </details></div>

```rust
macro_rules! try_transmute_ref {
    ($e:expr) => { ... };
}
```



