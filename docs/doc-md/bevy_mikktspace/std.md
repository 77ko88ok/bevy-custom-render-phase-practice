**bevy_mikktspace > std**

# Module: std

## Contents

**Structs**

- [`StdOps`](#stdops) - Implements [`Ops`](crate::Ops) using the standard library.

---

## bevy_mikktspace::std::StdOps

*Struct*

Implements [`Ops`](crate::Ops) using the standard library.
This is the recommended default when the `std` feature is enabled, as it
it designed to identically match the results provided by the original
mikktspace C library.

**Unit Struct**

**Trait Implementations:**

- **Ops**
  - `fn sqrt(x: f32) -> f32`
  - `fn acos(x: f32) -> f32`



