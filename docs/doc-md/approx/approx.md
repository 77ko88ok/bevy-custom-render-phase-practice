**approx**

# Module: approx

## Contents

**Macros**

- [`abs_diff_eq`](#abs_diff_eq) - Approximate equality of using the absolute difference.
- [`abs_diff_ne`](#abs_diff_ne) - Approximate inequality of using the absolute difference.
- [`assert_abs_diff_eq`](#assert_abs_diff_eq) - An assertion that delegates to [`abs_diff_eq!`], and panics with a helpful error on failure.
- [`assert_abs_diff_ne`](#assert_abs_diff_ne) - An assertion that delegates to [`abs_diff_ne!`], and panics with a helpful error on failure.
- [`assert_relative_eq`](#assert_relative_eq) - An assertion that delegates to [`relative_eq!`], and panics with a helpful error on failure.
- [`assert_relative_ne`](#assert_relative_ne) - An assertion that delegates to [`relative_ne!`], and panics with a helpful error on failure.
- [`assert_ulps_eq`](#assert_ulps_eq) - An assertion that delegates to [`ulps_eq!`], and panics with a helpful error on failure.
- [`assert_ulps_ne`](#assert_ulps_ne) - An assertion that delegates to [`ulps_ne!`], and panics with a helpful error on failure.
- [`relative_eq`](#relative_eq) - Approximate equality using both the absolute difference and relative based comparisons.
- [`relative_ne`](#relative_ne) - Approximate inequality using both the absolute difference and relative based comparisons.
- [`ulps_eq`](#ulps_eq) - Approximate equality using both the absolute difference and ULPs (Units in Last Place).
- [`ulps_ne`](#ulps_ne) - Approximate inequality using both the absolute difference and ULPs (Units in Last Place).

**Structs**

- [`AbsDiff`](#absdiff) - The requisite parameters for testing for approximate equality using a
- [`Relative`](#relative) - The requisite parameters for testing for approximate equality using a
- [`Ulps`](#ulps) - The requisite parameters for testing for approximate equality using an ULPs

---

## approx::AbsDiff

*Struct*

The requisite parameters for testing for approximate equality using a
absolute difference based comparison.

This is not normally used directly, rather via the
`assert_abs_diff_{eq|ne}!` and `abs_diff_{eq|ne}!` macros.

# Example

```rust
use std::f64;
use approx::AbsDiff;

AbsDiff::default().eq(&1.0, &1.0);
AbsDiff::default().epsilon(f64::EPSILON).eq(&1.0, &1.0);
```

**Generic Parameters:**
- A
- B

**Fields:**
- `epsilon: <A as >::Epsilon` - The tolerance to use when testing values that are close together.

**Methods:**

- `fn epsilon(self: Self, epsilon: <A as >::Epsilon) -> AbsDiff<A, B>` - Replace the epsilon value with the one specified.
- `fn eq(self: Self, lhs: &A, rhs: &B) -> bool` - Peform the equality comparison
- `fn ne(self: Self, lhs: &A, rhs: &B) -> bool` - Peform the inequality comparison

**Trait Implementations:**

- **Default**
  - `fn default() -> AbsDiff<A, B>`



## approx::Relative

*Struct*

The requisite parameters for testing for approximate equality using a
relative based comparison.

This is not normally used directly, rather via the
`assert_relative_{eq|ne}!` and `relative_{eq|ne}!` macros.

# Example

```rust
use std::f64;
use approx::Relative;

Relative::default().eq(&1.0, &1.0);
Relative::default().epsilon(f64::EPSILON).eq(&1.0, &1.0);
Relative::default().max_relative(1.0).eq(&1.0, &1.0);
Relative::default().epsilon(f64::EPSILON).max_relative(1.0).eq(&1.0, &1.0);
Relative::default().max_relative(1.0).epsilon(f64::EPSILON).eq(&1.0, &1.0);
```

**Generic Parameters:**
- A
- B

**Fields:**
- `epsilon: <A as >::Epsilon` - The tolerance to use when testing values that are close together.
- `max_relative: <A as >::Epsilon` - The relative tolerance for testing values that are far-apart.

**Methods:**

- `fn epsilon(self: Self, epsilon: <A as >::Epsilon) -> Relative<A, B>` - Replace the epsilon value with the one specified.
- `fn max_relative(self: Self, max_relative: <A as >::Epsilon) -> Relative<A, B>` - Replace the maximum relative value with the one specified.
- `fn eq(self: Self, lhs: &A, rhs: &B) -> bool` - Peform the equality comparison
- `fn ne(self: Self, lhs: &A, rhs: &B) -> bool` - Peform the inequality comparison

**Trait Implementations:**

- **Default**
  - `fn default() -> Relative<A, B>`



## approx::Ulps

*Struct*

The requisite parameters for testing for approximate equality using an ULPs
based comparison.

This is not normally used directly, rather via the `assert_ulps_{eq|ne}!`
and `ulps_{eq|ne}!` macros.

# Example

```rust
use std::f64;
use approx::Ulps;

Ulps::default().eq(&1.0, &1.0);
Ulps::default().epsilon(f64::EPSILON).eq(&1.0, &1.0);
Ulps::default().max_ulps(4).eq(&1.0, &1.0);
Ulps::default().epsilon(f64::EPSILON).max_ulps(4).eq(&1.0, &1.0);
Ulps::default().max_ulps(4).epsilon(f64::EPSILON).eq(&1.0, &1.0);
```

**Generic Parameters:**
- A
- B

**Fields:**
- `epsilon: <A as >::Epsilon` - The tolerance to use when testing values that are close together.
- `max_ulps: u32` - The ULPs to tolerate when testing values that are far-apart.

**Methods:**

- `fn epsilon(self: Self, epsilon: <A as >::Epsilon) -> Ulps<A, B>` - Replace the epsilon value with the one specified.
- `fn max_ulps(self: Self, max_ulps: u32) -> Ulps<A, B>` - Replace the max ulps value with the one specified.
- `fn eq(self: Self, lhs: &A, rhs: &B) -> bool` - Peform the equality comparison
- `fn ne(self: Self, lhs: &A, rhs: &B) -> bool` - Peform the inequality comparison

**Trait Implementations:**

- **Default**
  - `fn default() -> Ulps<A, B>`



## approx::abs_diff_eq

*Declarative Macro*

Approximate equality of using the absolute difference.

```rust
macro_rules! abs_diff_eq {
    ($lhs:expr, $rhs:expr $(, $opt:ident = $val:expr)*) => { ... };
    ($lhs:expr, $rhs:expr $(, $opt:ident = $val:expr)*,) => { ... };
}
```



## approx::abs_diff_ne

*Declarative Macro*

Approximate inequality of using the absolute difference.

```rust
macro_rules! abs_diff_ne {
    ($lhs:expr, $rhs:expr $(, $opt:ident = $val:expr)*) => { ... };
    ($lhs:expr, $rhs:expr $(, $opt:ident = $val:expr)*,) => { ... };
}
```



## approx::assert_abs_diff_eq

*Declarative Macro*

An assertion that delegates to [`abs_diff_eq!`], and panics with a helpful error on failure.

```rust
macro_rules! assert_abs_diff_eq {
    ($given:expr, $expected:expr $(, $opt:ident = $val:expr)*) => { ... };
    ($given:expr, $expected:expr $(, $opt:ident = $val:expr)*,) => { ... };
}
```



## approx::assert_abs_diff_ne

*Declarative Macro*

An assertion that delegates to [`abs_diff_ne!`], and panics with a helpful error on failure.

```rust
macro_rules! assert_abs_diff_ne {
    ($given:expr, $expected:expr $(, $opt:ident = $val:expr)*) => { ... };
    ($given:expr, $expected:expr $(, $opt:ident = $val:expr)*,) => { ... };
}
```



## approx::assert_relative_eq

*Declarative Macro*

An assertion that delegates to [`relative_eq!`], and panics with a helpful error on failure.

```rust
macro_rules! assert_relative_eq {
    ($given:expr, $expected:expr $(, $opt:ident = $val:expr)*) => { ... };
    ($given:expr, $expected:expr $(, $opt:ident = $val:expr)*,) => { ... };
}
```



## approx::assert_relative_ne

*Declarative Macro*

An assertion that delegates to [`relative_ne!`], and panics with a helpful error on failure.

```rust
macro_rules! assert_relative_ne {
    ($given:expr, $expected:expr $(, $opt:ident = $val:expr)*) => { ... };
    ($given:expr, $expected:expr $(, $opt:ident = $val:expr)*,) => { ... };
}
```



## approx::assert_ulps_eq

*Declarative Macro*

An assertion that delegates to [`ulps_eq!`], and panics with a helpful error on failure.

```rust
macro_rules! assert_ulps_eq {
    ($given:expr, $expected:expr $(, $opt:ident = $val:expr)*) => { ... };
    ($given:expr, $expected:expr $(, $opt:ident = $val:expr)*,) => { ... };
}
```



## approx::assert_ulps_ne

*Declarative Macro*

An assertion that delegates to [`ulps_ne!`], and panics with a helpful error on failure.

```rust
macro_rules! assert_ulps_ne {
    ($given:expr, $expected:expr $(, $opt:ident = $val:expr)*) => { ... };
    ($given:expr, $expected:expr $(, $opt:ident = $val:expr)*,) => { ... };
}
```



## approx::relative_eq

*Declarative Macro*

Approximate equality using both the absolute difference and relative based comparisons.

```rust
macro_rules! relative_eq {
    ($lhs:expr, $rhs:expr $(, $opt:ident = $val:expr)*) => { ... };
    ($lhs:expr, $rhs:expr $(, $opt:ident = $val:expr)*,) => { ... };
}
```



## approx::relative_ne

*Declarative Macro*

Approximate inequality using both the absolute difference and relative based comparisons.

```rust
macro_rules! relative_ne {
    ($lhs:expr, $rhs:expr $(, $opt:ident = $val:expr)*) => { ... };
    ($lhs:expr, $rhs:expr $(, $opt:ident = $val:expr)*,) => { ... };
}
```



## approx::ulps_eq

*Declarative Macro*

Approximate equality using both the absolute difference and ULPs (Units in Last Place).

```rust
macro_rules! ulps_eq {
    ($lhs:expr, $rhs:expr $(, $opt:ident = $val:expr)*) => { ... };
    ($lhs:expr, $rhs:expr $(, $opt:ident = $val:expr)*,) => { ... };
}
```



## approx::ulps_ne

*Declarative Macro*

Approximate inequality using both the absolute difference and ULPs (Units in Last Place).

```rust
macro_rules! ulps_ne {
    ($lhs:expr, $rhs:expr $(, $opt:ident = $val:expr)*) => { ... };
    ($lhs:expr, $rhs:expr $(, $opt:ident = $val:expr)*,) => { ... };
}
```



