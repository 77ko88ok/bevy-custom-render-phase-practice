**taffy > util > resolve**

# Module: util::resolve

## Contents

**Traits**

- [`MaybeResolve`](#mayberesolve) - Trait to encapsulate behaviour where we need to resolve from a
- [`ResolveOrZero`](#resolveorzero) - Trait to encapsulate behaviour where we need to resolve from a

---

## taffy::util::resolve::MaybeResolve

*Trait*

Trait to encapsulate behaviour where we need to resolve from a
potentially context-dependent size or dimension into
a context-independent size or dimension.

Will return a `None` if it unable to resolve.

**Methods:**

- `maybe_resolve`: Resolve a dimension that might be dependent on a context, with `None` as fallback value



## taffy::util::resolve::ResolveOrZero

*Trait*

Trait to encapsulate behaviour where we need to resolve from a
potentially context-dependent size or dimension into
a context-independent size or dimension.

Will return a default value if it unable to resolve.

**Methods:**

- `resolve_or_zero`: Resolve a dimension that might be dependent on a context, with a default fallback value



