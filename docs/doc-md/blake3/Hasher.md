**blake3 > Hasher**

# Module: Hasher

## Contents

**Functions**

- [`finalize`](#finalize) - Finalize the hash state and return the [`Hash`](struct.Hash.html) of
- [`finalize_xof`](#finalize_xof) - Finalize the hash state and return an [`OutputReader`], which can
- [`new`](#new) - Construct a new `Hasher` for the regular hash function.
- [`new_derive_key`](#new_derive_key) - Construct a new `Hasher` for the key derivation function. See
- [`new_keyed`](#new_keyed) - Construct a new `Hasher` for the keyed hash function. See
- [`update`](#update) - Add input bytes to the hash state. You can call this any number of times.
- [`update_reader`](#update_reader) - As [`update`](Hasher::update), but reading from a

---

## blake3::Hasher::finalize

*Function*

Finalize the hash state and return the [`Hash`](struct.Hash.html) of
the input.

This method is idempotent. Calling it twice will give the same result.
You can also add more input and finalize again.

```rust
fn finalize(self: &Self) -> Hash
```



## blake3::Hasher::finalize_xof

*Function*

Finalize the hash state and return an [`OutputReader`], which can
supply any number of output bytes.

This method is idempotent. Calling it twice will give the same result.
You can also add more input and finalize again.

[`OutputReader`]: struct.OutputReader.html

```rust
fn finalize_xof(self: &Self) -> OutputReader
```



## blake3::Hasher::new

*Function*

Construct a new `Hasher` for the regular hash function.

```rust
fn new() -> Self
```



## blake3::Hasher::new_derive_key

*Function*

Construct a new `Hasher` for the key derivation function. See
[`derive_key`]. The context string should be hardcoded, globally
unique, and application-specific.

[`derive_key`]: fn.derive_key.html

```rust
fn new_derive_key(context: &str) -> Self
```



## blake3::Hasher::new_keyed

*Function*

Construct a new `Hasher` for the keyed hash function. See
[`keyed_hash`].

[`keyed_hash`]: fn.keyed_hash.html

```rust
fn new_keyed(key: &[u8; 32]) -> Self
```



## blake3::Hasher::update

*Function*

Add input bytes to the hash state. You can call this any number of times.

This method is always single-threaded. For multithreading support, see
[`update_rayon`](#method.update_rayon) (enabled with the `rayon` Cargo feature).

Note that the degree of SIMD parallelism that `update` can use is limited by the size of
this input buffer. See [`update_reader`](#method.update_reader).

```rust
fn update(self: & mut Self, input: &[u8]) -> & mut Self
```



## blake3::Hasher::update_reader

*Function*

As [`update`](Hasher::update), but reading from a
[`std::io::Read`](https://doc.rust-lang.org/std/io/trait.Read.html) implementation.

[`Hasher`] implements
[`std::io::Write`](https://doc.rust-lang.org/std/io/trait.Write.html), so it's possible to
use [`std::io::copy`](https://doc.rust-lang.org/std/io/fn.copy.html) to update a [`Hasher`]
from any reader. Unfortunately, this standard approach can limit performance, because
`copy` currently uses an internal 8 KiB buffer that isn't big enough to take advantage of
all SIMD instruction sets. (In particular, [AVX-512](https://en.wikipedia.org/wiki/AVX-512)
needs a 16 KiB buffer.) `update_reader` avoids this performance problem and is slightly
more convenient.

The internal buffer size this method uses may change at any time, and it may be different
for different targets. The only guarantee is that it will be large enough for all of this
crate's SIMD implementations on the current platform.

The most common implementer of
[`std::io::Read`](https://doc.rust-lang.org/std/io/trait.Read.html) might be
[`std::fs::File`](https://doc.rust-lang.org/std/fs/struct.File.html), but note that memory
mapping can be faster than this method for hashing large files. See
[`update_mmap`](Hasher::update_mmap) and [`update_mmap_rayon`](Hasher::update_mmap_rayon),
which require the `mmap` and (for the latter) `rayon` Cargo features.

This method requires the `std` Cargo feature, which is enabled by default.

# Example

```no_run
# use std::fs::File;
# use std::io;
# fn main() -> io::Result<()> {
// Hash standard input.
let mut hasher = blake3::Hasher::new();
hasher.update_reader(std::io::stdin().lock())?;
println!("{}", hasher.finalize());
# Ok(())
# }
```

```rust
fn update_reader<impl std::io::Read>(self: & mut Self, reader: impl Trait) -> std::io::Result<& mut Self>
```



