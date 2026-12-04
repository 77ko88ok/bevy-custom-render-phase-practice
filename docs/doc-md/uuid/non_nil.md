**uuid > non_nil**

# Module: non_nil

## Contents

**Structs**

- [`NonNilUuid`](#nonniluuid) - A UUID that is guaranteed not to be the [nil UUID](https://www.ietf.org/rfc/rfc9562.html#name-nil-uuid).

---

## uuid::non_nil::NonNilUuid

*Struct*

A UUID that is guaranteed not to be the [nil UUID](https://www.ietf.org/rfc/rfc9562.html#name-nil-uuid).

This is useful for representing optional UUIDs more efficiently, as `Option<NonNilUuid>`
takes up the same space as `Uuid`.

Note that `Uuid`s created by the following methods are guaranteed to be non-nil:

- [`Uuid::new_v1`]
- [`Uuid::now_v1`]
- [`Uuid::new_v3`]
- [`Uuid::new_v4`]
- [`Uuid::new_v5`]
- [`Uuid::new_v6`]
- [`Uuid::now_v6`]
- [`Uuid::new_v7`]
- [`Uuid::now_v7`]
- [`Uuid::new_v8`]

# ABI

The `NonNilUuid` type does not yet have a stable ABI. Its representation or alignment
may change. It is currently only guaranteed that `NonNilUuid` and `Option<NonNilUuid>`
are the same size as `Uuid`.

**Tuple Struct**: `()`

**Methods:**

- `fn new(uuid: Uuid) -> Option<Self>` - Creates a non-nil UUID if the value is non-nil.
- `fn new_unchecked(uuid: Uuid) -> Self` - Creates a non-nil without checking whether the value is non-nil. This results in undefined behavior if the value is nil.
- `fn get(self: Self) -> Uuid` - Get the underlying [`Uuid`] value.
- `fn new_v4() -> Self` - Creates a non-nil random version 4 UUID.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Uuid) -> Option<Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Uuid) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **TryFrom**
  - `fn try_from(uuid: Uuid) -> Result<Self, <Self as >::Error>` - Attempts to convert a [`Uuid`] into a [`NonNilUuid`].
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`



