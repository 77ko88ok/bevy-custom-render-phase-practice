**naga > proc**

# Module: proc

## Contents

**Modules**

- [`index`](#index) - Definitions for index bounds checking.

**Structs**

- [`GlobalCtx`](#globalctx)
- [`RayTracingUses`](#raytracinguses)

**Enums**

- [`ConstValueError`](#constvalueerror)
- [`HashableLiteral`](#hashableliteral)
- [`ResolveArraySizeError`](#resolvearraysizeerror)

**Functions**

- [`flatten_compose`](#flatten_compose) - Return an iterator over the individual components assembled by a

---

## naga::proc::ConstValueError

*Enum*

**Variants:**
- `NonConst`
- `Negative`
- `InvalidType`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(_: core::convert::Infallible) -> Self`



## naga::proc::GlobalCtx

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `types: &'a crate::UniqueArena<crate::Type>`
- `constants: &'a crate::Arena<crate::Constant>`
- `overrides: &'a crate::Arena<crate::Override>`
- `global_expressions: &'a crate::Arena<crate::Expression>`

**Methods:**

- `fn compare_types(self: &Self, lhs: &TypeResolution, rhs: &TypeResolution) -> bool`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **TypeContext**
  - `fn lookup_type(self: &Self, handle: Handle<crate::Type>) -> &crate::Type`
  - `fn type_name(self: &Self, handle: Handle<crate::Type>) -> &str`
  - `fn write_unnamed_struct<W>(self: &Self, _: &TypeInner, out: & mut W) -> core::fmt::Result`
  - `fn write_override<W>(self: &Self, handle: Handle<crate::Override>, out: & mut W) -> core::fmt::Result`



## naga::proc::HashableLiteral

*Enum*

**Variants:**
- `F64(u64)`
- `F32(u32)`
- `F16(u16)`
- `U16(u16)`
- `I16(i16)`
- `U32(u32)`
- `I32(i32)`
- `U64(u64)`
- `I64(i64)`
- `Bool(bool)`
- `AbstractInt(i64)`
- `AbstractFloat(u64)`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(l: crate::Literal) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## naga::proc::RayTracingUses

*Struct*

**Fields:**
- `pipelines: bool`
- `queries: bool`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## naga::proc::ResolveArraySizeError

*Enum*

**Variants:**
- `ExpectedPositiveArrayLength`
- `NonConstArrayLength`

**Traits:** Copy, Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## naga::proc::flatten_compose

*Function*

Return an iterator over the individual components assembled by a
`Compose` expression.

Given `ty` and `components` from an `Expression::Compose`, return an
iterator over the components of the resulting value.

Normally, this would just be an iterator over `components`. However,
`Compose` expressions can concatenate vectors, in which case the i'th
value being composed is not generally the i'th element of `components`.
This function consults `ty` to decide if this concatenation is occurring,
and returns an iterator that produces the components of the result of
the `Compose` expression in either case.

```rust
fn flatten_compose<'arenas>(ty: crate::Handle<crate::Type>, components: &'arenas [crate::Handle<crate::Expression>], expressions: &'arenas crate::Arena<crate::Expression>, types: &'arenas crate::UniqueArena<crate::Type>) -> impl Trait
```



## Module: index

Definitions for index bounds checking.



