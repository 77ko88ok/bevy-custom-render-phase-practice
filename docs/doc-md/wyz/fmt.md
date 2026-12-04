**wyz > fmt**

# Module: fmt

## Contents

**Structs**

- [`FmtBinary`](#fmtbinary) - Forwards a type’s `Binary` formatting implementation to `Debug`.
- [`FmtDisplay`](#fmtdisplay) - Forwards a type’s `Display` formatting implementation to `Debug`.
- [`FmtList`](#fmtlist) - Renders each element of a stream into a list.
- [`FmtLowerExp`](#fmtlowerexp) - Forwards a type’s `LowerExp` formatting implementation to `Debug`.
- [`FmtLowerHex`](#fmtlowerhex) - Forwards a type’s `LowerHex` formatting implementation to `Debug`.
- [`FmtOctal`](#fmtoctal) - Forwards a type’s `Octal` formatting implementation to `Debug`.
- [`FmtPointer`](#fmtpointer) - Forwards a type’s `Pointer` formatting implementation to `Debug`.
- [`FmtUpperExp`](#fmtupperexp) - Forwards a type’s `UpperExp` formatting implementation to `Debug`.
- [`FmtUpperHex`](#fmtupperhex) - Forwards a type’s `UpperHex` formatting implementation to `Debug`.

**Traits**

- [`FmtForward`](#fmtforward) - Wraps any value with a format-forward to `Debug`.

---

## wyz::fmt::FmtBinary

*Struct*

Forwards a type’s `Binary` formatting implementation to `Debug`.

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Trait Implementations:**

- **Octal**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **LowerExp**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut T`
- **Binary**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **UpperHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **UpperExp**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Pointer**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`



## wyz::fmt::FmtDisplay

*Struct*

Forwards a type’s `Display` formatting implementation to `Debug`.

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Trait Implementations:**

- **UpperHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **UpperExp**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Pointer**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Octal**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **LowerExp**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Binary**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut T`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## wyz::fmt::FmtForward

*Trait*

Wraps any value with a format-forward to `Debug`.

**Methods:**

- `fmt_binary`: Causes `self` to use its `Binary` implementation when `Debug`-formatted.
- `fmt_display`: Causes `self` to use its `Display` implementation when
- `fmt_lower_exp`: Causes `self` to use its `LowerExp` implementation when
- `fmt_lower_hex`: Causes `self` to use its `LowerHex` implementation when
- `fmt_octal`: Causes `self` to use its `Octal` implementation when `Debug`-formatted.
- `fmt_pointer`: Causes `self` to use its `Pointer` implementation when
- `fmt_upper_exp`: Causes `self` to use its `UpperExp` implementation when
- `fmt_upper_hex`: Causes `self` to use its `UpperHex` implementation when
- `fmt_list`: Formats each item in a sequence.



## wyz::fmt::FmtList

*Struct*

Renders each element of a stream into a list.

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Trait Implementations:**

- **UpperHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **UpperExp**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Octal**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **LowerExp**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Binary**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut T`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## wyz::fmt::FmtLowerExp

*Struct*

Forwards a type’s `LowerExp` formatting implementation to `Debug`.

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Trait Implementations:**

- **UpperHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **UpperExp**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Pointer**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Octal**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **LowerExp**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Binary**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut T`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## wyz::fmt::FmtLowerHex

*Struct*

Forwards a type’s `LowerHex` formatting implementation to `Debug`.

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Trait Implementations:**

- **UpperHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **UpperExp**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Pointer**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Octal**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **LowerExp**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Binary**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut T`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## wyz::fmt::FmtOctal

*Struct*

Forwards a type’s `Octal` formatting implementation to `Debug`.

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Trait Implementations:**

- **UpperHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **UpperExp**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Pointer**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Octal**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **LowerExp**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Binary**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut T`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## wyz::fmt::FmtPointer

*Struct*

Forwards a type’s `Pointer` formatting implementation to `Debug`.

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Trait Implementations:**

- **UpperHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **UpperExp**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Pointer**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Octal**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **LowerExp**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Binary**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut T`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## wyz::fmt::FmtUpperExp

*Struct*

Forwards a type’s `UpperExp` formatting implementation to `Debug`.

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Trait Implementations:**

- **UpperHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **UpperExp**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Pointer**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Octal**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **LowerExp**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Binary**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut T`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## wyz::fmt::FmtUpperHex

*Struct*

Forwards a type’s `UpperHex` formatting implementation to `Debug`.

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Trait Implementations:**

- **UpperHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **UpperExp**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Pointer**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Octal**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **LowerHex**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **LowerExp**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **Binary**
  - `fn fmt(self: &Self, fmt: & mut Formatter) -> fmt::Result`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut T`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



