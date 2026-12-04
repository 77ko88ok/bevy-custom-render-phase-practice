**zerovec > ule**

# Module: ule

## Contents

**Modules**

- [`custom`](#custom) - Documentation on implementing custom VarULE types.
- [`tuple`](#tuple) - ULE impls for tuples.
- [`tuplevar`](#tuplevar) - [`VarULE`] impls for tuples.
- [`vartuple`](#vartuple) - Types to help compose fixed-size [`ULE`] and variable-size [`VarULE`] primitives.

**Enums**

- [`UleError`](#uleerror) - An error type to be used for decoding slices of ULE types

**Traits**

- [`AsULE`](#asule) - A trait for any type that has a 1:1 mapping with an unaligned little-endian (ULE) type.
- [`EqULE`](#equle) - A type whose byte sequence equals the byte sequence of its ULE type on
- [`SliceAsULE`](#sliceasule) - A trait for a type where aligned slices can be cast to unaligned slices.
- [`ULE`](#ule) - Fixed-width, byte-aligned data that can be cast to and from a little-endian byte slice.
- [`VarULE`](#varule) - Variable-width, byte-aligned data that can be cast to and from a little-endian byte slice.

---

## zerovec::ule::AsULE

*Trait*

A trait for any type that has a 1:1 mapping with an unaligned little-endian (ULE) type.

If you need to implement this trait, consider using [`#[make_ule]`](crate::make_ule) instead.

**Methods:**

- `ULE`: The ULE type corresponding to `Self`.
- `to_unaligned`: Converts from `Self` to `Self::ULE`.
- `from_unaligned`: Converts from `Self::ULE` to `Self`.



## zerovec::ule::EqULE

*Trait*

A type whose byte sequence equals the byte sequence of its ULE type on
little-endian platforms.

This enables certain performance optimizations, such as
[`ZeroVec::try_from_slice`](crate::ZeroVec::try_from_slice).

# Implementation safety

This trait is safe to implement if the type's ULE (as defined by `impl `[`AsULE`]` for T`)
has an equal byte sequence as the type itself on little-endian platforms; i.e., one where
`*const T` can be cast to a valid `*const T::ULE`.



## zerovec::ule::SliceAsULE

*Trait*

A trait for a type where aligned slices can be cast to unaligned slices.

Auto-implemented on all types implementing [`EqULE`].

**Methods:**

- `slice_to_unaligned`: Converts from `&[Self]` to `&[Self::ULE]` if possible.



## zerovec::ule::ULE

*Trait*

Fixed-width, byte-aligned data that can be cast to and from a little-endian byte slice.

If you need to implement this trait, consider using [`#[make_ule]`](crate::make_ule) or
 [`#[derive(ULE)]`](macro@ULE) instead.

Types that are not fixed-width can implement [`VarULE`] instead.

"ULE" stands for "Unaligned little-endian"

# Safety

Safety checklist for `ULE`:

1. The type *must not* include any uninitialized or padding bytes.
2. The type must have an alignment of 1 byte, or it is a ZST that is safe to construct.
3. The impl of [`ULE::validate_bytes()`] *must* return an error if the given byte slice
   would not represent a valid slice of this type.
4. The impl of [`ULE::validate_bytes()`] *must* return an error if the given byte slice
   cannot be used in its entirety (if its length is not a multiple of `size_of::<Self>()`).
5. All other methods *must* be left with their default impl, or else implemented according to
   their respective safety guidelines.
6. Acknowledge the following note about the equality invariant.

If the ULE type is a struct only containing other ULE types (or other types which satisfy invariants 1 and 2,
like `[u8; N]`), invariants 1 and 2 can be achieved via `#[repr(C, packed)]` or `#[repr(transparent)]`.

# Equality invariant

A non-safety invariant is that if `Self` implements `PartialEq`, the it *must* be logically
equivalent to byte equality on [`Self::slice_as_bytes()`].

It may be necessary to introduce a "canonical form" of the ULE if logical equality does not
equal byte equality. In such a case, [`Self::validate_bytes()`] should return an error
for any values that are not in canonical form. For example, the decimal strings "1.23e4" and
"12.3e3" are logically equal, but not byte-for-byte equal, so we could define a canonical form
where only a single digit is allowed before `.`.

Failure to follow this invariant will cause surprising behavior in `PartialEq`, which may
result in unpredictable operations on `ZeroVec`, `VarZeroVec`, and `ZeroMap`.

**Methods:**

- `validate_bytes`: Validates a byte slice, `&[u8]`.
- `parse_bytes_to_slice`: Parses a byte slice, `&[u8]`, and return it as `&[Self]` with the same lifetime.
- `slice_from_bytes_unchecked`: Takes a byte slice, `&[u8]`, and return it as `&[Self]` with the same lifetime, assuming
- `slice_as_bytes`: Given `&[Self]`, returns a `&[u8]` with the same lifetime.



## zerovec::ule::UleError

*Enum*

An error type to be used for decoding slices of ULE types

**Variants:**
- `InvalidLength{ ty: &'static str, len: usize }` - Attempted to parse a buffer into a slice of the given ULE type but its
- `ParseError{ ty: &'static str }` - The byte sequence provided for `ty` failed to parse correctly in the

**Methods:**

- `fn parse<T>() -> UleError` - Construct a parse error for the given type
- `fn length<T>(len: usize) -> UleError` - Construct an "invalid length" error for the given type and length

**Traits:** Error, Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> Result<(), fmt::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## zerovec::ule::VarULE

*Trait*

Variable-width, byte-aligned data that can be cast to and from a little-endian byte slice.

If you need to implement this trait, consider using [`#[make_varule]`](crate::make_varule) or
 [`#[derive(VarULE)]`](macro@VarULE) instead.

This trait is for unsized types like `str` and `[T]`. For sized types use [`ULE`] instead.
The [`custom`] module contains
additional documentation on how this type can be implemented on custom types.

If deserialization with `VarZeroVec` is desired is recommended to implement `Deserialize` for
`Box<T>` (serde does not do this automatically for unsized `T`).

For convenience it is typically desired to implement [`EncodeAsVarULE`] and [`ZeroFrom`](zerofrom::ZeroFrom)
on some stack type to convert to and from the ULE type efficiently when necessary.

# Safety

Safety checklist for `VarULE`:

1. The type *must not* include any uninitialized or padding bytes.
2. The type must have an alignment of 1 byte.
3. The impl of [`VarULE::validate_bytes()`] *must* return an error if the given byte slice
   would not represent a valid slice of this type.
4. The impl of [`VarULE::validate_bytes()`] *must* return an error if the given byte slice
   cannot be used in its entirety.
5. The impl of [`VarULE::from_bytes_unchecked()`] must produce a reference to the same
   underlying data assuming that the given bytes previously passed validation.
6. All other methods *must* be left with their default impl, or else implemented according to
   their respective safety guidelines.
7. Acknowledge the following note about the equality invariant.
8. The type **must** be a unsized, slice like type. Specifically this trait requires that a fat
   pointer to this type is represented by the pointer to the first element and the number of elements.

If the ULE type is a struct only containing other ULE/VarULE types (or other types which satisfy invariants 1 and 2,
like `[u8; N]`), invariants 1 and 2 can be achieved via `#[repr(C, packed)]` or `#[repr(transparent)]`.

# Equality invariant

A non-safety invariant is that if `Self` implements `PartialEq`, the it *must* be logically
equivalent to byte equality on [`Self::as_bytes()`].

It may be necessary to introduce a "canonical form" of the ULE if logical equality does not
equal byte equality. In such a case, [`Self::validate_bytes()`] should return an error
for any values that are not in canonical form. For example, the decimal strings "1.23e4" and
"12.3e3" are logically equal, but not byte-for-byte equal, so we could define a canonical form
where only a single digit is allowed before `.`.

There may also be cases where a `VarULE` has muiltiple canonical forms, such as a faster
version and a smaller version. The cleanest way to handle this case would be separate types.
However, if this is not feasible, then the application should ensure that the data it is
deserializing is in the expected form. For example, if the data is being loaded from an
external source, then requests could carry information about the expected form of the data.

Failure to follow this invariant will cause surprising behavior in `PartialEq`, which may
result in unpredictable operations on `ZeroVec`, `VarZeroVec`, and `ZeroMap`.

**Methods:**

- `validate_bytes`: Validates a byte slice, `&[u8]`.
- `parse_bytes`: Parses a byte slice, `&[u8]`, and return it as `&Self` with the same lifetime.
- `from_bytes_unchecked`: Takes a byte slice, `&[u8]`, and return it as `&Self` with the same lifetime, assuming
- `as_bytes`: Given `&Self`, returns a `&[u8]` with the same lifetime.
- `to_boxed`: Allocate on the heap as a `Box<T>`



## Module: custom

Documentation on implementing custom VarULE types.

This module contains documentation for defining custom VarULE types,
especially those using complex custom dynamically sized types.

In *most cases* you should be able to create custom VarULE types using
[`#[make_varule]`](crate::make_ule).

# Example

For example, if your regular stack type is:

```rust
use zerofrom::ZeroFrom;
use zerovec::ule::*;
use zerovec::ZeroVec;

#[derive(serde::Serialize, serde::Deserialize)]
struct Foo<'a> {
    field1: char,
    field2: u32,
    #[serde(borrow)]
    field3: ZeroVec<'a, u32>,
}
```

then the ULE type will be implemented as follows. Ideally, you should have
`EncodeAsVarULE` and `ZeroFrom` implementations on `Foo` pertaining to `FooULE`,
as well as a `Serialize` impl on `FooULE` and a `Deserialize` impl on `Box<FooULE>`
to enable human-readable serialization and deserialization.

```rust
use zerovec::{ZeroVec, VarZeroVec, ZeroSlice};
use zerovec::ule::*;
use zerofrom::ZeroFrom;
use core::mem;

# #[derive(serde::Serialize, serde::Deserialize)]
# struct Foo<'a> {
#    field1: char,
#    field2: u32,
#    #[serde(borrow)]
#    field3: ZeroVec<'a, u32>   
# }

// Must be repr(C, packed) for safety of VarULE!
// Must also only contain ULE types
#[repr(C, packed)]
struct FooULE {
    field1: <char as AsULE>::ULE,   
    field2: <u32 as AsULE>::ULE,
    field3: ZeroSlice<u32>,
}

// Safety (based on the safety checklist on the VarULE trait):
//  1. FooULE does not include any uninitialized or padding bytes. (achieved by `#[repr(C, packed)]` on
//     a struct with only ULE fields)
//  2. FooULE is aligned to 1 byte. (achieved by `#[repr(C, packed)]` on
//     a struct with only ULE fields)
//  3. The impl of `validate_bytes()` returns an error if any byte is not valid.
//  4. The impl of `validate_bytes()` returns an error if the slice cannot be used in its entirety
//  5. The impl of `from_bytes_unchecked()` returns a reference to the same data.
//  6. The other VarULE methods use the default impl.
//  7. FooULE byte equality is semantic equality
unsafe impl VarULE for FooULE {
    fn validate_bytes(bytes: &[u8]) -> Result<(), UleError> {
        // validate each field
        <char as AsULE>::ULE::validate_bytes(&bytes[0..3]).map_err(|_| UleError::parse::<Self>())?;
        <u32 as AsULE>::ULE::validate_bytes(&bytes[3..7]).map_err(|_| UleError::parse::<Self>())?;
        let _ = ZeroVec::<u32>::parse_bytes(&bytes[7..]).map_err(|_| UleError::parse::<Self>())?;
        Ok(())
    }
    unsafe fn from_bytes_unchecked(bytes: &[u8]) -> &Self {
        let ptr = bytes.as_ptr();
        let len = bytes.len();
        // subtract the length of the char and u32 to get the length of the array
        let len_new = (len - 7) / 4;
        // it's hard constructing custom DSTs, we fake a pointer/length construction
        // eventually we can use the Pointer::Metadata APIs when they stabilize
        let fake_slice = core::ptr::slice_from_raw_parts(ptr as *const <u32 as AsULE>::ULE, len_new);
        &*(fake_slice as *const Self)
    }
}

unsafe impl EncodeAsVarULE<FooULE> for Foo<'_> {
   fn encode_var_ule_as_slices<R>(&self, cb: impl FnOnce(&[&[u8]]) -> R) -> R {
       // take each field, convert to ULE byte slices, and pass them through
       cb(&[<char as AsULE>::ULE::slice_as_bytes(&[self.field1.to_unaligned()]),
            <u32 as AsULE>::ULE::slice_as_bytes(&[self.field2.to_unaligned()]),
            // the ZeroVec is already in the correct slice format
            self.field3.as_bytes()])
   }
}

impl<'a> ZeroFrom<'a, FooULE> for Foo<'a> {
    fn zero_from(other: &'a FooULE) -> Self {
        Self {
            field1: AsULE::from_unaligned(other.field1),
            field2: AsULE::from_unaligned(other.field2),
            field3: ZeroFrom::zero_from(&other.field3),
        }
    }
}


impl serde::Serialize for FooULE
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        Foo::zero_from(self).serialize(serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Box<FooULE>
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let deserialized = Foo::deserialize(deserializer)?;
        Ok(encode_varule_to_box(&deserialized))
    }
}

fn main() {
    let mut foos = [Foo {field1: 'u', field2: 983, field3: ZeroVec::alloc_from_slice(&[1212,2309,500,7000])},
                    Foo {field1: 'l', field2: 1010, field3: ZeroVec::alloc_from_slice(&[1932, 0, 8888, 91237])}];

    let vzv = VarZeroVec::<_>::from(&foos);

    assert_eq!(char::from_unaligned(vzv.get(0).unwrap().field1), 'u');
    assert_eq!(u32::from_unaligned(vzv.get(0).unwrap().field2), 983);
    assert_eq!(&vzv.get(0).unwrap().field3, &[1212,2309,500,7000][..]);

    assert_eq!(char::from_unaligned(vzv.get(1).unwrap().field1), 'l');
    assert_eq!(u32::from_unaligned(vzv.get(1).unwrap().field2), 1010);
    assert_eq!(&vzv.get(1).unwrap().field3, &[1932, 0, 8888, 91237][..]);
}
```



## Module: tuple

ULE impls for tuples.

Rust does not guarantee the layout of tuples, so [`ZeroVec`](crate::ZeroVec) defines its own tuple ULE types.

Impls are defined for tuples of up to 6 elements. For longer tuples, use a custom struct
with [`#[make_ule]`](crate::make_ule).

# Examples

```
use zerovec::ZeroVec;

// ZeroVec of tuples!
let zerovec: ZeroVec<(u32, char)> = [(1, 'a'), (1234901, '啊'), (100, 'अ')]
    .iter()
    .copied()
    .collect();

assert_eq!(zerovec.get(1), Some((1234901, '啊')));
```



## Module: tuplevar

[`VarULE`] impls for tuples.

This module exports [`Tuple2VarULE`], [`Tuple3VarULE`], ..., the corresponding [`VarULE`] types
of tuples containing purely [`VarULE`] types.

This can be paired with [`VarTupleULE`] to make arbitrary combinations of [`ULE`] and [`VarULE`] types.

[`VarTupleULE`]: crate::ule::vartuple::VarTupleULE



## Module: vartuple

Types to help compose fixed-size [`ULE`] and variable-size [`VarULE`] primitives.

This module exports [`VarTuple`] and [`VarTupleULE`], which allow a single sized type and
a single unsized type to be stored together as a [`VarULE`].

# Examples

```
use zerovec::ule::vartuple::{VarTuple, VarTupleULE};
use zerovec::VarZeroVec;

struct Employee<'a> {
    id: u32,
    name: &'a str,
};

let employees = [
    Employee {
        id: 12345,
        name: "Jane Doe",
    },
    Employee {
        id: 67890,
        name: "John Doe",
    },
];

let employees_as_var_tuples = employees
    .into_iter()
    .map(|x| VarTuple {
        sized: x.id,
        variable: x.name,
    })
    .collect::<Vec<_>>();

let employees_vzv: VarZeroVec<VarTupleULE<u32, str>> =
    employees_as_var_tuples.as_slice().into();

assert_eq!(employees_vzv.len(), 2);

assert_eq!(employees_vzv.get(0).unwrap().sized.as_unsigned_int(), 12345);
assert_eq!(&employees_vzv.get(0).unwrap().variable, "Jane Doe");

assert_eq!(employees_vzv.get(1).unwrap().sized.as_unsigned_int(), 67890);
assert_eq!(&employees_vzv.get(1).unwrap().variable, "John Doe");
```



