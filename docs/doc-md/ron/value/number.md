**ron > value > number**

# Module: value::number

## Contents

**Structs**

- [`F32`](#f32) - A wrapper for [`f32`], which implements [`Eq`], [`Hash`] and [`Ord`] using [`f32::total_cmp`] for a total order comparison
- [`F64`](#f64) - A wrapper for [`f64`], which implements [`Eq`], [`Hash`] and [`Ord`] using [`f64::total_cmp`] for a total order comparison

**Enums**

- [`Number`](#number) - A wrapper for any numeric primitive type in Rust.

---

## ron::value::number::F32

*Struct*

A wrapper for [`f32`], which implements [`Eq`], [`Hash`] and [`Ord`] using [`f32::total_cmp`] for a total order comparison

**Tuple Struct**: `(f32)`

**Methods:**

- `fn new(v: f32) -> Self` - Construct a new [`F32`].
- `fn get(self: Self) -> f32` - Returns the wrapped [`f32`].

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **From**
  - `fn from(v: f32) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`



## ron::value::number::F64

*Struct*

A wrapper for [`f64`], which implements [`Eq`], [`Hash`] and [`Ord`] using [`f64::total_cmp`] for a total order comparison

**Tuple Struct**: `(f64)`

**Methods:**

- `fn new(v: f64) -> Self` - Construct a new [`F64`].
- `fn get(self: Self) -> f64` - Returns the wrapped [`f64`].

**Traits:** Eq, Copy

**Trait Implementations:**

- **From**
  - `fn from(v: f64) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> Ordering`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`



## ron::value::number::Number

*Enum*

A wrapper for any numeric primitive type in Rust.

Some varints of the `Number` enum are enabled by features:
- `Number::I128` and `Number::U128` by the `integer128` feature

To ensure that feature unification does not break `match`ing over `Number`,
the `Number` enum is non-exhaustive.

<details>
<summary>Exhaustively matching on <code>Number</code> in tests</summary>

If you want to ensure that you exhaustively handle every variant, you can
match on the hidden `Number::__NonExhaustive(x)` variant by using the
`x.never() -> !` method.

<div class="warning">
Matching on this variant means that your code may break when RON is
upgraded or when feature unification enables further variants in the
<code>Number</code> enum than your code expects.
</div>

It is your responsibility to only *ever* match on `Number::__NonExhaustive`
inside tests, e.g. by using `#[cfg(test)]` on the particular match arm, to
ensure that only your tests break (e.g. in CI) when your code is not
exhaustively matching on every variant, e.g. after a version upgrade or
feature unification.
</details>

**Variants:**
- `I8(i8)`
- `I16(i16)`
- `I32(i32)`
- `I64(i64)`
- `U8(u8)`
- `U16(u16)`
- `U32(u32)`
- `U64(u64)`
- `F32(F32)`
- `F64(F64)`

**Methods:**

- `fn new<impl Into<Number>>(v: impl Trait) -> Self` - Construct a new number.
- `fn into_f64(self: Self) -> f64` - Returns the [`f64`] representation of the [`Number`] regardless of
- `fn visit<'de, V, E>(self: &Self, visitor: V) -> Result<<V as >::Value, E>`

**Traits:** Eq, Copy

**Trait Implementations:**

- **From**
  - `fn from(v: i32) -> Number`
- **From**
  - `fn from(v: i8) -> Number`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(v: f64) -> Number`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **From**
  - `fn from(v: u64) -> Number`
- **From**
  - `fn from(v: u16) -> Number`
- **From**
  - `fn from(v: i64) -> Number`
- **From**
  - `fn from(v: i16) -> Number`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(v: f32) -> Number`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(v: u32) -> Number`
- **From**
  - `fn from(v: u8) -> Number`



