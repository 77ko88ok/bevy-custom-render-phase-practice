**naga > front > Typifier**

# Module: front::Typifier

## Contents

**Functions**

- [`grow`](#grow) - Grow this typifier until it contains a type for `expr_handle`.
- [`register_type`](#register_type) - Add an expression's type to an `Arena<Type>`.

---

## naga::front::Typifier::grow

*Function*

Grow this typifier until it contains a type for `expr_handle`.

```rust
fn grow(self: & mut Self, expr_handle: Handle<crate::Expression>, expressions: &Arena<crate::Expression>, ctx: &ResolveContext) -> Result<(), ResolveError>
```



## naga::front::Typifier::register_type

*Function*

Add an expression's type to an `Arena<Type>`.

Add the type of `expr_handle` to `types`, and return a `Handle<Type>`
referring to it.

# Note

If you just need a [`TypeInner`] for `expr_handle`'s type, consider
using `typifier[expression].inner_with(types)` instead. Calling
[`TypeResolution::inner_with`] often lets us avoid adding anything to
the arena, which can significantly reduce the number of types that end
up in the final module.

[`TypeInner`]: crate::TypeInner

```rust
fn register_type(self: &Self, expr_handle: Handle<crate::Expression>, types: & mut UniqueArena<crate::Type>) -> Handle<crate::Type>
```



