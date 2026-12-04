**gilrs > ff > time**

# Module: ff::time

## Contents

**Structs**

- [`Ticks`](#ticks) - Represents duration.

**Enums**

- [`Repeat`](#repeat) - Describes how long effect should be played.

---

## gilrs::ff::time::Repeat

*Enum*

Describes how long effect should be played.

**Variants:**
- `Infinitely` - Play effect until stop() is called.
- `For(Ticks)` - Play effect for specified time.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gilrs::ff::time::Ticks

*Struct*

Represents duration.

This type is only useful as input parameter for other functions in force feedback module. To
create it, use `from_ms()` method. Keep in mind that `Ticks` **is not precise** representation
of time.

# Example

```rust
use gilrs::ff::Ticks;
use std::time::Duration;

let t1 = Ticks::from_ms(110);
let t2 = Ticks::from(Duration::from_millis(130));

/// `Ticks` is not precise.
assert_eq!(t1, t2);
```

**Tuple Struct**: `()`

**Methods:**

- `fn from_ms(dur: u32) -> Self`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Add**
  - `fn add(self: Self, rhs: Ticks) -> <Self as >::Output`
- **From**
  - `fn from(dur: Duration) -> Self`
- **MulAssign**
  - `fn mul_assign(self: & mut Self, rhs: u32)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Sub**
  - `fn sub(self: Self, rhs: Ticks) -> <Self as >::Output`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **AddAssign**
  - `fn add_assign(self: & mut Self, rhs: Ticks)`
- **Default**
  - `fn default() -> Self`
- **Mul**
  - `fn mul(self: Self, rhs: u32) -> <Self as >::Output`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, rhs: Ticks)`
- **Rem**
  - `fn rem(self: Self, rhs: Ticks) -> <Self as >::Output`



