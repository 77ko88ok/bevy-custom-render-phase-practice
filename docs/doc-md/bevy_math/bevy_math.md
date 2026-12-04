**bevy_math**

# Module: bevy_math

## Contents

**Modules**

- [`common_traits`](#common_traits) - This module contains abstract mathematical traits shared by types used in `bevy_math`.
- [`ops`](#ops) - This mod re-exports the correct versions of floating-point operations with
- [`prelude`](#prelude) - The math prelude.
- [`sampling`](#sampling) - This module contains tools related to random sampling.

---

## Module: common_traits

This module contains abstract mathematical traits shared by types used in `bevy_math`.



## Module: ops

This mod re-exports the correct versions of floating-point operations with
unspecified precision in the standard library depending on whether the `libm`
crate feature is enabled.

All the functions here are named according to their versions in the standard
library.

It also provides `no_std` compatible alternatives to certain floating-point
operations which are not provided in the [`core`] library.



## Module: prelude

The math prelude.

This includes the most common types in this crate, re-exported for your convenience.



## Module: sampling

This module contains tools related to random sampling.

To use this, the "rand" feature must be enabled.



