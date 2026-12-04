**naga > proc > typifier > ResolveContext**

# Module: proc::typifier::ResolveContext

## Contents

**Functions**

- [`resolve`](#resolve) - Determine the type of `expr`.

---

## naga::proc::typifier::ResolveContext::resolve

*Function*

Determine the type of `expr`.

The `past` argument must be a closure that can resolve the types of any
expressions that `expr` refers to. These can be gathered by caching the
results of prior calls to `resolve`, perhaps as done by the
[`front::Typifier`] utility type.

Type resolution is a read-only process: this method takes `self` by
shared reference. However, this means that we cannot add anything to
`self.types` that we might need to describe `expr`. To work around this,
this method returns a [`TypeResolution`], rather than simply returning a
`Handle<Type>`; see the documentation for [`TypeResolution`] for
details.

[`front::Typifier`]: crate::front::Typifier

```rust
fn resolve<impl Fn(Handle<crate::Expression>) -> Result<&'a TypeResolution, ResolveError>>(self: &Self, expr: &crate::Expression, past: impl Trait) -> Result<TypeResolution, ResolveError>
```



