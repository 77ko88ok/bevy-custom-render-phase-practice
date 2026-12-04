**itertools > duplicates_impl > private**

# Module: duplicates_impl::private

## Contents

**Structs**

- [`ByFn`](#byfn) - Apply a user-supplied function to elements before checking them for equality.
- [`ById`](#byid) - Apply the identity function to elements before checking them for equality.
- [`DuplicatesBy`](#duplicatesby)
- [`JustValue`](#justvalue)
- [`KeyValue`](#keyvalue)

**Traits**

- [`KeyMethod`](#keymethod) - A keying method for use with `DuplicatesBy`
- [`KeyXorValue`](#keyxorvalue)

---

## itertools::duplicates_impl::private::ByFn

*Struct*

Apply a user-supplied function to elements before checking them for equality.

**Generic Parameters:**
- F

**Tuple Struct**: `()`



## itertools::duplicates_impl::private::ById

*Struct*

Apply the identity function to elements before checking them for equality.

**Unit Struct**



## itertools::duplicates_impl::private::DuplicatesBy

*Struct*

**Generic Parameters:**
- I
- Key
- F



## itertools::duplicates_impl::private::JustValue

*Struct*

**Generic Parameters:**
- V

**Tuple Struct**: `()`



## itertools::duplicates_impl::private::KeyMethod

*Trait*

A keying method for use with `DuplicatesBy`

**Methods:**

- `Container`
- `make`



## itertools::duplicates_impl::private::KeyValue

*Struct*

**Generic Parameters:**
- K
- V

**Tuple Struct**: `()`



## itertools::duplicates_impl::private::KeyXorValue

*Trait*

**Methods:**

- `key_ref`
- `key`
- `value`



