**naga > proc > overloads > rule**

# Module: proc::overloads::rule

## Contents

**Structs**

- [`MissingSpecialType`](#missingspecialtype)
- [`Rule`](#rule) - A single type rule.

**Enums**

- [`Conclusion`](#conclusion) - The result type of a [`Rule`].

---

## naga::proc::overloads::rule::Conclusion

*Enum*

The result type of a [`Rule`].

A `Conclusion` value represents the return type of some operation
in the builtin function database.

This is very similar to [`TypeInner`], except that it represents
predeclared types using [`PredeclaredType`], so that overload
resolution can delegate registering predeclared types to its users.

[`TypeInner`]: ir::TypeInner
[`PredeclaredType`]: ir::PredeclaredType

**Variants:**
- `Value(ir::TypeInner)` - A type that can be entirely characterized by a [`TypeInner`] value.
- `Predeclared(ir::PredeclaredType)` - A type that should be registered in the module's

**Methods:**

- `fn for_frexp_modf(function: ir::MathFunction, size: ConstructorSize, scalar: ir::Scalar) -> Self`
- `fn into_resolution(self: Self, special_types: &ir::SpecialTypes) -> Result<TypeResolution, MissingSpecialType>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## naga::proc::overloads::rule::MissingSpecialType

*Struct*

**Unit Struct**

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## naga::proc::overloads::rule::Rule

*Struct*

A single type rule.

**Fields:**
- `arguments: alloc::vec::Vec<crate::proc::TypeResolution>`
- `conclusion: Conclusion`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



