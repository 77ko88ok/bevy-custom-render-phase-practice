**getrandom**

# Module: getrandom

## Contents

**Functions**

- [`fill`](#fill) - Fill `dest` with random bytes from the system's preferred random number source.
- [`fill_uninit`](#fill_uninit) - Fill potentially uninitialized buffer `dest` with random bytes from
- [`u32`](#u32) - Get random `u32` from the system's preferred random number source.
- [`u64`](#u64) - Get random `u64` from the system's preferred random number source.

---

## getrandom::fill

*Function*

Fill `dest` with random bytes from the system's preferred random number source.

This function returns an error on any failure, including partial reads. We
make no guarantees regarding the contents of `dest` on error. If `dest` is
empty, `getrandom` immediately returns success, making no calls to the
underlying operating system.

Blocking is possible, at least during early boot; see module documentation.

In general, `getrandom` will be fast enough for interactive usage, though
significantly slower than a user-space CSPRNG; for the latter consider
[`rand::thread_rng`](https://docs.rs/rand/*/rand/fn.thread_rng.html).

# Examples

```
# fn main() -> Result<(), getrandom::Error> {
let mut buf = [0u8; 32];
getrandom::fill(&mut buf)?;
# Ok(()) }
```

```rust
fn fill(dest: & mut [u8]) -> Result<(), Error>
```



## getrandom::fill_uninit

*Function*

Fill potentially uninitialized buffer `dest` with random bytes from
the system's preferred random number source and return a mutable
reference to those bytes.

On successful completion this function is guaranteed to return a slice
which points to the same memory as `dest` and has the same length.
In other words, it's safe to assume that `dest` is initialized after
this function has returned `Ok`.

No part of `dest` will ever be de-initialized at any point, regardless
of what is returned.

# Examples

```ignore
# // We ignore this test since `uninit_array` is unstable.
#![feature(maybe_uninit_uninit_array)]
# fn main() -> Result<(), getrandom::Error> {
let mut buf = core::mem::MaybeUninit::uninit_array::<1024>();
let buf: &mut [u8] = getrandom::fill_uninit(&mut buf)?;
# Ok(()) }
```

```rust
fn fill_uninit(dest: & mut [core::mem::MaybeUninit<u8>]) -> Result<& mut [u8], Error>
```



## getrandom::u32

*Function*

Get random `u32` from the system's preferred random number source.

# Examples

```
# fn main() -> Result<(), getrandom::Error> {
let rng_seed = getrandom::u32()?;
# Ok(()) }
```

```rust
fn u32() -> Result<u32, Error>
```



## getrandom::u64

*Function*

Get random `u64` from the system's preferred random number source.

# Examples

```
# fn main() -> Result<(), getrandom::Error> {
let rng_seed = getrandom::u64()?;
# Ok(()) }
```

```rust
fn u64() -> Result<u64, Error>
```



