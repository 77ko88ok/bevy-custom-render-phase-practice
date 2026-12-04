**wyz**

# Module: wyz

## Contents

**Modules**

- [`bidi`](#bidi) - A bidirectional iterator that only checks its direction once.
- [`comu`](#comu) -  Trait-level `co`nst/`mu`table tracking.
- [`fmt`](#fmt) -  Format forwarding
- [`range`](#range) - Range utilities.

---

## Module: bidi

A bidirectional iterator that only checks its direction once.



## Module: comu

 Trait-level `co`nst/`mu`table tracking.

This module provides a system of marker types that can be used to encode write
permissions into type parameters rather than duplicate structures.
!



## Module: fmt

 Format forwarding

This module provides wrapper types for each formatting trait other than `Debug`
which, when `Debug`-formatted, forward to the original trait instead of `Debug`.

Each wrapper type is a tuple struct so that it can be used as a named
constructor, such as in `.map(FmtDisplay)`. In addition, a blanket trait adds
extension methods `.fmt_<trait_name>>()` to provide the corresponding wrap.

Any modifiers in the format template string or struct modifier are passed
through to the desired trait implementation unchanged. The only effect of the
forwarding types in this module is to change the `?` template character to one
of the other trait signifiers.
!



## Module: range

Range utilities.



