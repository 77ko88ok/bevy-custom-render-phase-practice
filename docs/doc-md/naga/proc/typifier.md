**naga > proc > typifier**

# Module: proc::typifier

## Contents

**Structs**

- [`ResolveContext`](#resolvecontext)

**Enums**

- [`ResolveError`](#resolveerror)
- [`TypeResolution`](#typeresolution) - The result of computing an expression's type.

**Functions**

- [`compare_types`](#compare_types) - Compare two types.

---

## naga::proc::typifier::ResolveContext

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `constants: &'a crate::Arena<crate::Constant>`
- `overrides: &'a crate::Arena<crate::Override>`
- `types: &'a crate::UniqueArena<crate::Type>`
- `special_types: &'a crate::SpecialTypes`
- `global_vars: &'a crate::Arena<crate::GlobalVariable>`
- `local_vars: &'a crate::Arena<crate::LocalVariable>`
- `functions: &'a crate::Arena<crate::Function>`
- `arguments: &'a [crate::FunctionArgument]`

**Methods:**

- `fn with_locals(module: &'a crate::Module, local_vars: &'a Arena<crate::LocalVariable>, arguments: &'a [crate::FunctionArgument]) -> Self` - Initialize a resolve context from the module.
- `fn resolve<impl Fn(Handle<crate::Expression>) -> Result<&'a TypeResolution, ResolveError>>(self: &Self, expr: &crate::Expression, past: impl Trait) -> Result<TypeResolution, ResolveError>` - Determine the type of `expr`.



## naga::proc::typifier::ResolveError

*Enum*

**Variants:**
- `OutOfBoundsIndex{ expr: crate::Handle<crate::Expression>, index: u32 }`
- `InvalidAccess{ expr: crate::Handle<crate::Expression>, indexed: bool }`
- `InvalidSubAccess{ ty: crate::Handle<crate::Type>, indexed: bool }`
- `InvalidScalar(crate::Handle<crate::Expression>)`
- `InvalidVector(crate::Handle<crate::Expression>)`
- `InvalidPointer(crate::Handle<crate::Expression>)`
- `InvalidImage(crate::Handle<crate::Expression>)`
- `FunctionNotDefined{ name: alloc::string::String }`
- `FunctionReturnsVoid`
- `IncompatibleOperands(alloc::string::String)`
- `FunctionArgumentNotFound(u32)`
- `MissingSpecialType`
- `BuiltinArgumentsInvalid(alloc::string::String)`

**Traits:** Error

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(_unit_struct: crate::proc::MissingSpecialType) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## naga::proc::typifier::TypeResolution

*Enum*

The result of computing an expression's type.

This is the (Rust) type returned by [`ResolveContext::resolve`] to represent
the (Naga) type it ascribes to some expression.

You might expect such a function to simply return a `Handle<Type>`. However,
we want type resolution to be a read-only process, and that would limit the
possible results to types already present in the expression's associated
`UniqueArena<Type>`. Naga IR does have certain expressions whose types are
not certain to be present.

So instead, type resolution returns a `TypeResolution` enum: either a
[`Handle`], referencing some type in the arena, or a [`Value`], holding a
free-floating [`TypeInner`]. This extends the range to cover anything that
can be represented with a `TypeInner` referring to the existing arena.

What sorts of expressions can have types not available in the arena?

-   An [`Access`] or [`AccessIndex`] expression applied to a [`Vector`] or
    [`Matrix`] must have a [`Scalar`] or [`Vector`] type. But since `Vector`
    and `Matrix` represent their element and column types implicitly, not
    via a handle, there may not be a suitable type in the expression's
    associated arena. Instead, resolving such an expression returns a
    `TypeResolution::Value(TypeInner::X { ... })`, where `X` is `Scalar` or
    `Vector`.

-   Similarly, the type of an [`Access`] or [`AccessIndex`] expression
    applied to a *pointer to* a vector or matrix must produce a *pointer to*
    a scalar or vector type. These cannot be represented with a
    [`TypeInner::Pointer`], since the `Pointer`'s `base` must point into the
    arena, and as before, we cannot assume that a suitable scalar or vector
    type is there. So we take things one step further and provide
    [`TypeInner::ValuePointer`], specifically for the case of pointers to
    scalars or vectors. This type fits in a `TypeInner` and is exactly
    equivalent to a `Pointer` to a `Vector` or `Scalar`.

So, for example, the type of an `Access` expression applied to a value of type:

```ignore
TypeInner::Matrix { columns, rows, width }
```

might be:

```ignore
TypeResolution::Value(TypeInner::Vector {
    size: rows,
    kind: ScalarKind::Float,
    width,
})
```

and the type of an access to a pointer of address space `space` to such a
matrix might be:

```ignore
TypeResolution::Value(TypeInner::ValuePointer {
    size: Some(rows),
    kind: ScalarKind::Float,
    width,
    space,
})
```

[`Handle`]: TypeResolution::Handle
[`Value`]: TypeResolution::Value

[`Access`]: crate::Expression::Access
[`AccessIndex`]: crate::Expression::AccessIndex

[`TypeInner`]: crate::TypeInner
[`Matrix`]: crate::TypeInner::Matrix
[`Pointer`]: crate::TypeInner::Pointer
[`Scalar`]: crate::TypeInner::Scalar
[`ValuePointer`]: crate::TypeInner::ValuePointer
[`Vector`]: crate::TypeInner::Vector

[`TypeInner::Pointer`]: crate::TypeInner::Pointer
[`TypeInner::ValuePointer`]: crate::TypeInner::ValuePointer

**Variants:**
- `Handle(crate::Handle<crate::Type>)` - A type stored in the associated arena.
- `Value(crate::TypeInner)` - A free-floating [`TypeInner`], representing a type that may not be

**Methods:**

- `fn handle(self: &Self) -> Option<Handle<crate::Type>>`
- `fn inner_with<'a>(self: &'a Self, arena: &'a UniqueArena<crate::Type>) -> &'a crate::TypeInner`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## naga::proc::typifier::compare_types

*Function*

Compare two types.

This is the most general way of comparing two types, as it can distinguish
two structs with different names but the same members. For other ways, see
[`TypeInner::non_struct_equivalent`] and [`TypeInner::eq`].

In Naga code, this is usually called via the like-named methods on [`Module`],
[`GlobalCtx`], and `BlockContext`.

[`TypeInner::non_struct_equivalent`]: crate::ir::TypeInner::non_struct_equivalent
[`TypeInner::eq`]: crate::ir::TypeInner
[`Module`]: crate::ir::Module
[`GlobalCtx`]: crate::proc::GlobalCtx

```rust
fn compare_types(lhs: &TypeResolution, rhs: &TypeResolution, types: &crate::UniqueArena<crate::Type>) -> bool
```



