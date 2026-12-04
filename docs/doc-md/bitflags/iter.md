**bitflags > iter**

# Module: iter

## Contents

**Structs**

- [`Iter`](#iter) - An iterator over flags values.
- [`IterDefinedNames`](#iterdefinednames) - An iterator over all defined named flags.
- [`IterEqualNames`](#iterequalnames) - An iterator over all defined names for a specific flags value.
- [`IterNames`](#iternames) - An iterator over flags values.

---

## bitflags::iter::Iter

*Struct*

An iterator over flags values.

This iterator will yield flags values for contained, defined flags first, with any remaining bits yielded
as a final flags value.

**Generic Parameters:**
- B

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## bitflags::iter::IterDefinedNames

*Struct*

An iterator over all defined named flags.

This iterator will yield flags values for all defined named flags, regardless of
whether they are contained in a particular flags value.

**Generic Parameters:**
- B

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## bitflags::iter::IterEqualNames

*Struct*

An iterator over all defined names for a specific flags value.

**Generic Parameters:**
- T

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## bitflags::iter::IterNames

*Struct*

An iterator over flags values.

This iterator only yields flags values for contained, defined, named flags. Any remaining bits
won't be yielded, but can be found with the [`IterNames::remaining`] method.

**Generic Parameters:**
- B

**Methods:**

- `fn remaining(self: &Self) -> &B` - Get a flags value of any remaining bits that haven't been yielded yet.

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



