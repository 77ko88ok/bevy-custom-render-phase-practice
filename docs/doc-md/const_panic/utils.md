**const_panic > utils**

# Module: utils

## Contents

**Functions**

- [`bytes_up_to`](#bytes_up_to) - Const equivalent of `&buffer[..upto]` with saturating indexing.
- [`max_usize`](#max_usize) - Computes the maximum of `l` and `r`
- [`min_usize`](#min_usize) - Computes the minimum of `l` and `r`

---

## const_panic::utils::bytes_up_to

*Function*

Const equivalent of `&buffer[..upto]` with saturating indexing.

"saturating indexing" means that if `upto > buffer.len()`,
then this returns all of `buffer` instead of panicking.

# Example

```rust
use const_panic::utils::bytes_up_to;

const BYTES: &[u8] = &[3, 5, 8, 13, 21, 34, 55, 89];

const SLICE: &[u8] = bytes_up_to(BYTES, 4);
assert_eq!(SLICE, &[3, 5, 8, 13][..]);

const WHOLE: &[u8] = bytes_up_to(BYTES, usize::MAX);
assert_eq!(WHOLE, &[3, 5, 8, 13, 21, 34, 55, 89][..]);

```

```rust
fn bytes_up_to(buffer: &[u8], upto: usize) -> &[u8]
```



## const_panic::utils::max_usize

*Function*

Computes the maximum of `l` and `r`

```rust
fn max_usize(l: usize, r: usize) -> usize
```



## const_panic::utils::min_usize

*Function*

Computes the minimum of `l` and `r`

```rust
fn min_usize(l: usize, r: usize) -> usize
```



