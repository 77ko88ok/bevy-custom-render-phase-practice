**fastrand**

# Module: fastrand

## Contents

**Structs**

- [`Rng`](#rng) - A random number generator.

---

## fastrand::Rng

*Struct*

A random number generator.

**Tuple Struct**: `()`

**Methods:**

- `fn with_seed(seed: u64) -> Self` - Creates a new random number generator with the initial seed.
- `fn fork(self: & mut Self) -> Self` - Clones the generator by deterministically deriving a new generator based on the initial
- `fn alphabetic(self: & mut Self) -> char` - Generates a random `char` in range a-z and A-Z.
- `fn alphanumeric(self: & mut Self) -> char` - Generates a random `char` in range a-z, A-Z and 0-9.
- `fn bool(self: & mut Self) -> bool` - Generates a random `bool`.
- `fn digit(self: & mut Self, base: u32) -> char` - Generates a random digit in the given `base`.
- `fn f32_inclusive(self: & mut Self) -> f32` - Generates a random `f32` in range `0..=1`.
- `fn f32(self: & mut Self) -> f32` - Generates a random `f32` in range `0..1`.
- `fn f64_inclusive(self: & mut Self) -> f64` - Generates a random `f64` in range `0..=1`.
- `fn f64(self: & mut Self) -> f64` - Generates a random `f64` in range `0..1`.
- `fn choose_multiple<I>(self: & mut Self, source: I, amount: usize) -> Vec<<I as >::Item>` - Collects `amount` values at random from the iterable into a vector.
- `fn i8<impl RangeBounds<i8>>(self: & mut Self, range: impl Trait) -> i8` - Generates a random `i8` in the given range.
- `fn i16<impl RangeBounds<i16>>(self: & mut Self, range: impl Trait) -> i16` - Generates a random `i16` in the given range.
- `fn i32<impl RangeBounds<i32>>(self: & mut Self, range: impl Trait) -> i32` - Generates a random `i32` in the given range.
- `fn i64<impl RangeBounds<i64>>(self: & mut Self, range: impl Trait) -> i64` - Generates a random `i64` in the given range.
- `fn i128<impl RangeBounds<i128>>(self: & mut Self, range: impl Trait) -> i128` - Generates a random `i128` in the given range.
- `fn isize<impl RangeBounds<isize>>(self: & mut Self, range: impl Trait) -> isize` - Generates a random `isize` in the given range.
- `fn lowercase(self: & mut Self) -> char` - Generates a random `char` in range a-z.
- `fn seed(self: & mut Self, seed: u64)` - Initializes this generator with the given seed.
- `fn get_seed(self: &Self) -> u64` - Gives back **current** seed that is being held by this generator.
- `fn choice<I>(self: & mut Self, iter: I) -> Option<<I as >::Item>` - Choose an item from an iterator at random.
- `fn shuffle<T>(self: & mut Self, slice: & mut [T])` - Shuffles a slice randomly.
- `fn fill(self: & mut Self, slice: & mut [u8])` - Fill a byte slice with random data.
- `fn u8<impl RangeBounds<u8>>(self: & mut Self, range: impl Trait) -> u8` - Generates a random `u8` in the given range.
- `fn u16<impl RangeBounds<u16>>(self: & mut Self, range: impl Trait) -> u16` - Generates a random `u16` in the given range.
- `fn u32<impl RangeBounds<u32>>(self: & mut Self, range: impl Trait) -> u32` - Generates a random `u32` in the given range.
- `fn u64<impl RangeBounds<u64>>(self: & mut Self, range: impl Trait) -> u64` - Generates a random `u64` in the given range.
- `fn u128<impl RangeBounds<u128>>(self: & mut Self, range: impl Trait) -> u128` - Generates a random `u128` in the given range.
- `fn usize<impl RangeBounds<usize>>(self: & mut Self, range: impl Trait) -> usize` - Generates a random `usize` in the given range.
- `fn uppercase(self: & mut Self) -> char` - Generates a random `char` in range A-Z.
- `fn char<impl RangeBounds<char>>(self: & mut Self, range: impl Trait) -> char` - Generates a random `char` in the given range.
- `fn new() -> Rng` - Creates a new random number generator.

**Traits:** Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Rng` - Initialize the `Rng` from the system's random number generator.
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Rng` - Clones the generator by creating a new generator with the same seed.



