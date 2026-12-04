**blake3**

# Module: blake3

## Contents

**Modules**

- [`hazmat`](#hazmat) - Low-level tree manipulations and other sharp tools

**Structs**

- [`Hash`](#hash) - An output of the default size, 32 bytes, which provides constant-time
- [`Hasher`](#hasher) - An incremental hash state that can accept any number of writes.
- [`HexError`](#hexerror) - The error type for [`Hash::from_hex`].
- [`OutputReader`](#outputreader) - An incremental reader for extended output, returned by

**Functions**

- [`derive_key`](#derive_key) - The key derivation function.
- [`hash`](#hash) - The default hash function.
- [`keyed_hash`](#keyed_hash) - The keyed hash function.

**Constants**

- [`BLOCK_LEN`](#block_len) - The number of bytes in a block, 64.
- [`CHUNK_LEN`](#chunk_len) - The number of bytes in a chunk, 1024.
- [`KEY_LEN`](#key_len) - The number of bytes in a key, 32.
- [`OUT_LEN`](#out_len) - The number of bytes in a [`Hash`](struct.Hash.html), 32.

---

## blake3::BLOCK_LEN

*Constant*: `usize`

The number of bytes in a block, 64.

You don't usually need to think about this number. One case where it matters is calling
[`OutputReader::fill`] in a loop, where using a `buf` argument that's a multiple of `BLOCK_LEN`
avoids repeating work.



## blake3::CHUNK_LEN

*Constant*: `usize`

The number of bytes in a chunk, 1024.

You don't usually need to think about this number, but it often comes up in benchmarks, because
the maximum degree of parallelism used by the implementation equals the number of chunks.



## blake3::Hash

*Struct*

An output of the default size, 32 bytes, which provides constant-time
equality checking.

`Hash` implements [`From`] and [`Into`] for `[u8; 32]`, and it provides
[`from_bytes`] and [`as_bytes`] for explicit conversions between itself and
`[u8; 32]`. However, byte arrays and slices don't provide constant-time
equality checking, which is often a security requirement in software that
handles private data. `Hash` doesn't implement [`Deref`] or [`AsRef`], to
avoid situations where a type conversion happens implicitly and the
constant-time property is accidentally lost.

`Hash` provides the [`to_hex`] and [`from_hex`] methods for converting to
and from hexadecimal. It also implements [`Display`] and [`FromStr`].

[`From`]: https://doc.rust-lang.org/std/convert/trait.From.html
[`Into`]: https://doc.rust-lang.org/std/convert/trait.Into.html
[`as_bytes`]: #method.as_bytes
[`from_bytes`]: #method.from_bytes
[`Deref`]: https://doc.rust-lang.org/stable/std/ops/trait.Deref.html
[`AsRef`]: https://doc.rust-lang.org/std/convert/trait.AsRef.html
[`to_hex`]: #method.to_hex
[`from_hex`]: #method.from_hex
[`Display`]: https://doc.rust-lang.org/std/fmt/trait.Display.html
[`FromStr`]: https://doc.rust-lang.org/std/str/trait.FromStr.html

**Tuple Struct**: `()`

**Methods:**

- `fn as_bytes(self: &Self) -> &[u8; 32]` - The raw bytes of the `Hash`. Note that byte arrays don't provide
- `fn from_bytes(bytes: [u8; 32]) -> Self` - Create a `Hash` from its raw bytes representation.
- `fn as_slice(self: &Self) -> &[u8]` - The raw bytes of the `Hash`, as a slice. Useful for serialization. Note that byte arrays
- `fn from_slice(bytes: &[u8]) -> Result<Self, core::array::TryFromSliceError>` - Create a `Hash` from its raw bytes representation as a slice.
- `fn to_hex(self: &Self) -> ArrayString<{ _ }>` - Encode a `Hash` in lowercase hexadecimal.
- `fn from_hex<impl AsRef<[u8]>>(hex: impl Trait) -> Result<Self, HexError>` - Decode a `Hash` from hexadecimal. Both uppercase and lowercase ASCII

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &[u8; 32]) -> bool`
- **PartialEq**
  - `fn eq(self: &Self, other: &Hash) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, <Self as >::Err>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &[u8]) -> bool`
- **From**
  - `fn from(bytes: [u8; 32]) -> Self`



## blake3::Hasher

*Struct*

An incremental hash state that can accept any number of writes.

The `rayon` and `mmap` Cargo features enable additional methods on this
type related to multithreading and memory-mapped IO.

When the `traits-preview` Cargo feature is enabled, this type implements
several commonly used traits from the
[`digest`](https://crates.io/crates/digest) crate. However, those
traits aren't stable, and they're expected to change in incompatible ways
before that crate reaches 1.0. For that reason, this crate makes no SemVer
guarantees for this feature, and callers who use it should expect breaking
changes between patch versions.

# Examples

```
# fn main() -> Result<(), Box<dyn std::error::Error>> {
// Hash an input incrementally.
let mut hasher = blake3::Hasher::new();
hasher.update(b"foo");
hasher.update(b"bar");
hasher.update(b"baz");
assert_eq!(hasher.finalize(), blake3::hash(b"foobarbaz"));

// Extended output. OutputReader also implements Read and Seek.
# #[cfg(feature = "std")] {
let mut output = [0; 1000];
let mut output_reader = hasher.finalize_xof();
output_reader.fill(&mut output);
assert_eq!(&output[..32], blake3::hash(b"foobarbaz").as_bytes());
# }
# Ok(())
# }
```

**Methods:**

- `fn new() -> Self` - Construct a new `Hasher` for the regular hash function.
- `fn new_keyed(key: &[u8; 32]) -> Self` - Construct a new `Hasher` for the keyed hash function. See
- `fn new_derive_key(context: &str) -> Self` - Construct a new `Hasher` for the key derivation function. See
- `fn reset(self: & mut Self) -> & mut Self` - Reset the `Hasher` to its initial state.
- `fn update(self: & mut Self, input: &[u8]) -> & mut Self` - Add input bytes to the hash state. You can call this any number of times.
- `fn finalize(self: &Self) -> Hash` - Finalize the hash state and return the [`Hash`](struct.Hash.html) of
- `fn finalize_xof(self: &Self) -> OutputReader` - Finalize the hash state and return an [`OutputReader`], which can
- `fn count(self: &Self) -> u64` - Return the total number of bytes hashed so far.
- `fn update_reader<impl std::io::Read>(self: & mut Self, reader: impl Trait) -> std::io::Result<& mut Self>` - As [`update`](Hasher::update), but reading from a

**Trait Implementations:**

- **Write**
  - `fn write(self: & mut Self, input: &[u8]) -> std::io::Result<usize>` - This is equivalent to [`update`](#method.update).
  - `fn flush(self: & mut Self) -> std::io::Result<()>`
- **HasherExt**
  - `fn new_from_context_key(context_key: &[u8; 32]) -> Hasher`
  - `fn set_input_offset(self: & mut Self, offset: u64) -> & mut Hasher`
  - `fn finalize_non_root(self: &Self) -> ChainingValue`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## blake3::HexError

*Struct*

The error type for [`Hash::from_hex`].

The `.to_string()` representation of this error currently distinguishes between bad length
errors and bad character errors. This is to help with logging and debugging, but it isn't a
stable API detail, and it may change at any time.

**Tuple Struct**: `()`

**Traits:** Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## blake3::KEY_LEN

*Constant*: `usize`

The number of bytes in a key, 32.



## blake3::OUT_LEN

*Constant*: `usize`

The number of bytes in a [`Hash`](struct.Hash.html), 32.



## blake3::OutputReader

*Struct*

An incremental reader for extended output, returned by
[`Hasher::finalize_xof`](struct.Hasher.html#method.finalize_xof).

Shorter BLAKE3 outputs are prefixes of longer ones, and explicitly requesting a short output is
equivalent to truncating the default-length output. Note that this is a difference between
BLAKE2 and BLAKE3.

# Security notes

Outputs shorter than the default length of 32 bytes (256 bits) provide less security. An N-bit
BLAKE3 output is intended to provide N bits of first and second preimage resistance and N/2
bits of collision resistance, for any N up to 256. Longer outputs don't provide any additional
security.

Avoid relying on the secrecy of the output offset, that is, the number of output bytes read or
the arguments to [`seek`](struct.OutputReader.html#method.seek) or
[`set_position`](struct.OutputReader.html#method.set_position). [_Block-Cipher-Based Tree
Hashing_ by Aldo Gunsing](https://eprint.iacr.org/2022/283) shows that an attacker who knows
both the message and the key (if any) can easily determine the offset of an extended output.
For comparison, AES-CTR has a similar property: if you know the key, you can decrypt a block
from an unknown position in the output stream to recover its block index. Callers with strong
secret keys aren't affected in practice, but secret offsets are a [design
smell](https://en.wikipedia.org/wiki/Design_smell) in any case.

**Methods:**

- `fn fill(self: & mut Self, buf: & mut [u8])` - Fill a buffer with output bytes and advance the position of the
- `fn position(self: &Self) -> u64` - Return the current read position in the output stream. This is
- `fn set_position(self: & mut Self, position: u64)` - Seek to a new read position in the output stream. This is equivalent to

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Seek**
  - `fn seek(self: & mut Self, pos: std::io::SeekFrom) -> std::io::Result<u64>`
- **Read**
  - `fn read(self: & mut Self, buf: & mut [u8]) -> std::io::Result<usize>`



## blake3::derive_key

*Function*

The key derivation function.

Given cryptographic key material of any length and a context string of any
length, this function outputs a 32-byte derived subkey. **The context string
should be hardcoded, globally unique, and application-specific.** A good
default format for such strings is `"[application] [commit timestamp]
[purpose]"`, e.g., `"example.com 2019-12-25 16:18:03 session tokens v1"`.

Key derivation is important when you want to use the same key in multiple
algorithms or use cases. Using the same key with different cryptographic
algorithms is generally forbidden, and deriving a separate subkey for each
use case protects you from bad interactions. Derived keys also mitigate the
damage from one part of your application accidentally leaking its key.

As a rare exception to that general rule, however, it is possible to use
`derive_key` itself with key material that you are already using with
another algorithm. You might need to do this if you're adding features to
an existing application, which does not yet use key derivation internally.
However, you still must not share key material with algorithms that forbid
key reuse entirely, like a one-time pad. For more on this, see sections 6.2
and 7.8 of the [BLAKE3 paper](https://github.com/BLAKE3-team/BLAKE3-specs/blob/master/blake3.pdf).

Note that BLAKE3 is not a password hash, and **`derive_key` should never be
used with passwords.** Instead, use a dedicated password hash like
[Argon2]. Password hashes are entirely different from generic hash
functions, with opposite design requirements.

For an incremental version that accepts multiple writes, see [`Hasher::new_derive_key`],
[`Hasher::update`], and [`Hasher::finalize`]. These two statements are equivalent:

```
# const CONTEXT: &str = "example.com 2019-12-25 16:18:03 session tokens v1";
let key = blake3::derive_key(CONTEXT, b"key material, not a password");
# let key1 = key;

let key: [u8; 32] = blake3::Hasher::new_derive_key(CONTEXT)
    .update(b"key material, not a password")
    .finalize()
    .into();
# let key2 = key;
# assert_eq!(key1, key2);
```

For output sizes other than 32 bytes, see [`Hasher::finalize_xof`], and [`OutputReader`].

This function is always single-threaded. For multithreading support, see
[`Hasher::update_rayon`](struct.Hasher.html#method.update_rayon).

[Argon2]: https://en.wikipedia.org/wiki/Argon2

```rust
fn derive_key(context: &str, key_material: &[u8]) -> [u8; 32]
```



## blake3::hash

*Function*

The default hash function.

For an incremental version that accepts multiple writes, see [`Hasher::new`],
[`Hasher::update`], and [`Hasher::finalize`]. These two lines are equivalent:

```
let hash = blake3::hash(b"foo");
# let hash1 = hash;

let hash = blake3::Hasher::new().update(b"foo").finalize();
# let hash2 = hash;
# assert_eq!(hash1, hash2);
```

For output sizes other than 32 bytes, see [`Hasher::finalize_xof`] and
[`OutputReader`].

This function is always single-threaded. For multithreading support, see
[`Hasher::update_rayon`](struct.Hasher.html#method.update_rayon).

```rust
fn hash(input: &[u8]) -> Hash
```



## Module: hazmat

Low-level tree manipulations and other sharp tools

The target audience for this module is projects like [Bao](https://github.com/oconnor663/bao),
which work directly with the interior hashes ("chaining values") of BLAKE3 chunks and subtrees.
For example, you could use these functions to implement a BitTorrent-like protocol using the
BLAKE3 tree structure, or to hash an input that's distributed across different machines. These
use cases are advanced, and most applications don't need this module. Also:

<div class="warning">

**Warning:** This module is *hazardous material*. If you've heard folks say *don't roll your
own crypto,* this is the sort of thing they're talking about. These functions have complicated
requirements, and any mistakes will give you garbage output and/or break the security
properties that BLAKE3 is supposed to have. Read section 2.1 of [the BLAKE3
paper](https://github.com/BLAKE3-team/BLAKE3-specs/blob/master/blake3.pdf) to understand the
tree structure you need to maintain. Test your code against [`blake3::hash`](../fn.hash.html)
and make sure you can get the same outputs for [lots of different
inputs](https://github.com/BLAKE3-team/BLAKE3/blob/master/test_vectors/test_vectors.json).

</div>

On the other hand:

<div class="warning">

**Encouragement:** Playing with these functions is a great way to learn how BLAKE3 works on the
inside. Have fun!

</div>

The main entrypoint for this module is the [`HasherExt`] trait, particularly the
[`set_input_offset`](HasherExt::set_input_offset) and
[`finalize_non_root`](HasherExt::finalize_non_root) methods. These let you compute the chaining
values of individual chunks or subtrees. You then combine these chaining values into larger
subtrees using [`merge_subtrees_non_root`] and finally (once at the very top)
[`merge_subtrees_root`] or [`merge_subtrees_root_xof`].

# Examples

Here's an example of computing all the interior hashes in a 3-chunk tree:

```text
           root
         /      \
     parent      \
   /       \      \
chunk0  chunk1  chunk2
```

```
# fn main() {
use blake3::{Hasher, CHUNK_LEN};
use blake3::hazmat::{merge_subtrees_non_root, merge_subtrees_root, Mode};
use blake3::hazmat::HasherExt; // an extension trait for Hasher

let chunk0 = [b'a'; CHUNK_LEN];
let chunk1 = [b'b'; CHUNK_LEN];
let chunk2 = [b'c'; 42]; // The final chunk can be short.

// Compute the non-root hashes ("chaining values") of all three chunks. Chunks or subtrees
// that don't begin at the start of the input use `set_input_offset` to say where they begin.
let chunk0_cv = Hasher::new()
    // .set_input_offset(0) is the default.
    .update(&chunk0)
    .finalize_non_root();
let chunk1_cv = Hasher::new()
    .set_input_offset(CHUNK_LEN as u64)
    .update(&chunk1)
    .finalize_non_root();
let chunk2_cv = Hasher::new()
    .set_input_offset(2 * CHUNK_LEN as u64)
    .update(&chunk2)
    .finalize_non_root();

// Join the first two chunks with a non-root parent node and compute its chaining value.
let parent_cv = merge_subtrees_non_root(&chunk0_cv, &chunk1_cv, Mode::Hash);

// Join that parent node and the third chunk with a root parent node and compute the hash.
let root_hash = merge_subtrees_root(&parent_cv, &chunk2_cv, Mode::Hash);

// Double check that we got the right answer.
let mut combined_input = Vec::new();
combined_input.extend_from_slice(&chunk0);
combined_input.extend_from_slice(&chunk1);
combined_input.extend_from_slice(&chunk2);
assert_eq!(root_hash, blake3::hash(&combined_input));
# }
```

Hashing many chunks together is important for performance, because it allows the implementation
to use SIMD parallelism internally. ([AVX-512](https://en.wikipedia.org/wiki/AVX-512) for
example needs 16 chunks to really get going.) We can reproduce `parent_cv` by hashing `chunk0`
and `chunk1` at the same time:

```
# fn main() {
# use blake3::{Hasher, CHUNK_LEN};
# use blake3::hazmat::{Mode, HasherExt, merge_subtrees_non_root, merge_subtrees_root};
# let chunk0 = [b'a'; CHUNK_LEN];
# let chunk1 = [b'b'; CHUNK_LEN];
# let chunk0_cv = Hasher::new().update(&chunk0).finalize_non_root();
# let chunk1_cv = Hasher::new().set_input_offset(CHUNK_LEN as u64).update(&chunk1).finalize_non_root();
# let parent_cv = merge_subtrees_non_root(&chunk0_cv, &chunk1_cv, Mode::Hash);
# let mut combined_input = Vec::new();
# combined_input.extend_from_slice(&chunk0);
# combined_input.extend_from_slice(&chunk1);
let left_subtree_cv = Hasher::new()
    // .set_input_offset(0) is the default.
    .update(&combined_input[..2 * CHUNK_LEN])
    .finalize_non_root();
assert_eq!(left_subtree_cv, parent_cv);

// Using multiple updates gives the same answer, though it's not as efficient.
let mut subtree_hasher = Hasher::new();
// Again, .set_input_offset(0) is the default.
subtree_hasher.update(&chunk0);
subtree_hasher.update(&chunk1);
assert_eq!(left_subtree_cv, subtree_hasher.finalize_non_root());
# }
```

However, hashing multiple chunks together **must** respect the overall tree structure. Hashing
`chunk0` and `chunk1` together is valid, but hashing `chunk1` and `chunk2` together is
incorrect and gives a garbage result that will never match a standard BLAKE3 hash. The
implementation includes a few best-effort asserts to catch some of these mistakes, but these
checks aren't guaranteed. For example, this second call to `update` currently panics:

```should_panic
# fn main() {
# use blake3::{Hasher, CHUNK_LEN};
# use blake3::hazmat::HasherExt;
# let chunk0 = [b'a'; CHUNK_LEN];
# let chunk1 = [b'b'; CHUNK_LEN];
# let chunk2 = [b'c'; 42];
let oops = Hasher::new()
    .set_input_offset(CHUNK_LEN as u64)
    .update(&chunk1)
    // PANIC: "the subtree starting at 1024 contains at most 1024 bytes"
    .update(&chunk2)
    .finalize_non_root();
# }
```

For more on valid tree structures, see the docs for and [`left_subtree_len`] and
[`max_subtree_len`], and see section 2.1 of [the BLAKE3
paper](https://github.com/BLAKE3-team/BLAKE3-specs/blob/master/blake3.pdf). Note that the
merging functions ([`merge_subtrees_root`] and friends) don't know the shape of the left and
right subtrees you're giving them, and they can't help you catch mistakes. The best way to
catch mistakes with these is to compare your root output to the [`blake3::hash`](crate::hash)
of the same input.



## blake3::keyed_hash

*Function*

The keyed hash function.

This is suitable for use as a message authentication code, for example to
replace an HMAC instance. In that use case, the constant-time equality
checking provided by [`Hash`](struct.Hash.html) is almost always a security
requirement, and callers need to be careful not to compare MACs as raw
bytes.

For an incremental version that accepts multiple writes, see [`Hasher::new_keyed`],
[`Hasher::update`], and [`Hasher::finalize`]. These two lines are equivalent:

```
# const KEY: &[u8; 32] = &[0; 32];
let mac = blake3::keyed_hash(KEY, b"foo");
# let mac1 = mac;

let mac = blake3::Hasher::new_keyed(KEY).update(b"foo").finalize();
# let mac2 = mac;
# assert_eq!(mac1, mac2);
```

For output sizes other than 32 bytes, see [`Hasher::finalize_xof`], and [`OutputReader`].

This function is always single-threaded. For multithreading support, see
[`Hasher::update_rayon`](struct.Hasher.html#method.update_rayon).

```rust
fn keyed_hash(key: &[u8; 32], input: &[u8]) -> Hash
```



