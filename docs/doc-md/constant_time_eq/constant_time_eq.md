**constant_time_eq**

# Module: constant_time_eq

## Contents

**Functions**

- [`constant_time_eq`](#constant_time_eq) - Compares two equal-sized byte strings in constant time.
- [`constant_time_eq_16`](#constant_time_eq_16) - Compares two 128-bit byte strings in constant time.
- [`constant_time_eq_32`](#constant_time_eq_32) - Compares two 256-bit byte strings in constant time.
- [`constant_time_eq_64`](#constant_time_eq_64) - Compares two 512-bit byte strings in constant time.
- [`constant_time_eq_n`](#constant_time_eq_n) - Compares two fixed-size byte strings in constant time.

---

## constant_time_eq::constant_time_eq

*Function*

Compares two equal-sized byte strings in constant time.

# Examples

```
use constant_time_eq::constant_time_eq;

assert!(constant_time_eq(b"foo", b"foo"));
assert!(!constant_time_eq(b"foo", b"bar"));
assert!(!constant_time_eq(b"bar", b"baz"));
# assert!(constant_time_eq(b"", b""));

// Not equal-sized, so won't take constant time.
assert!(!constant_time_eq(b"foo", b""));
assert!(!constant_time_eq(b"foo", b"quux"));
```

```rust
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool
```



## constant_time_eq::constant_time_eq_16

*Function*

Compares two 128-bit byte strings in constant time.

# Examples

```
use constant_time_eq::constant_time_eq_16;

assert!(constant_time_eq_16(&[3; 16], &[3; 16]));
assert!(!constant_time_eq_16(&[3; 16], &[7; 16]));
```

```rust
fn constant_time_eq_16(a: &[u8; 16], b: &[u8; 16]) -> bool
```



## constant_time_eq::constant_time_eq_32

*Function*

Compares two 256-bit byte strings in constant time.

# Examples

```
use constant_time_eq::constant_time_eq_32;

assert!(constant_time_eq_32(&[3; 32], &[3; 32]));
assert!(!constant_time_eq_32(&[3; 32], &[7; 32]));
```

```rust
fn constant_time_eq_32(a: &[u8; 32], b: &[u8; 32]) -> bool
```



## constant_time_eq::constant_time_eq_64

*Function*

Compares two 512-bit byte strings in constant time.

# Examples

```
use constant_time_eq::constant_time_eq_64;

assert!(constant_time_eq_64(&[3; 64], &[3; 64]));
assert!(!constant_time_eq_64(&[3; 64], &[7; 64]));
```

```rust
fn constant_time_eq_64(a: &[u8; 64], b: &[u8; 64]) -> bool
```



## constant_time_eq::constant_time_eq_n

*Function*

Compares two fixed-size byte strings in constant time.

# Examples

```
use constant_time_eq::constant_time_eq_n;

assert!(constant_time_eq_n(&[3; 20], &[3; 20]));
assert!(!constant_time_eq_n(&[3; 20], &[7; 20]));
```

```rust
fn constant_time_eq_n<const N>(a: &[u8; N], b: &[u8; N]) -> bool
```



