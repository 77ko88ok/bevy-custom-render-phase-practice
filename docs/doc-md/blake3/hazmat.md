**blake3 > hazmat**

# Module: hazmat

## Contents

**Enums**

- [`Mode`](#mode) - The `mode` argument to [`merge_subtrees_root`] and friends

**Functions**

- [`hash_derive_key_context`](#hash_derive_key_context) - Hash a [`derive_key`](crate::derive_key) context string and return a [`ContextKey`].
- [`left_subtree_len`](#left_subtree_len) - Given the length in bytes of either a complete input or a subtree input, return the number of
- [`max_subtree_len`](#max_subtree_len) - The maximum length of a subtree in bytes, given its starting offset in bytes
- [`merge_subtrees_non_root`](#merge_subtrees_non_root) - Compute a non-root parent node chaining value from two child chaining values.
- [`merge_subtrees_root`](#merge_subtrees_root) - Compute a root hash from two child chaining values.
- [`merge_subtrees_root_xof`](#merge_subtrees_root_xof) - Build a root [`OutputReader`](crate::OutputReader) from two child chaining values.

**Traits**

- [`HasherExt`](#hasherext) - Extension methods for [`Hasher`]. This is the main entrypoint to the `hazmat` module.

**Type Aliases**

- [`ChainingValue`](#chainingvalue) - "Chaining value" is the academic term for a non-root or non-final hash.
- [`ContextKey`](#contextkey) - An alias to distinguish [`hash_derive_key_context`] outputs from other keys.

---

## blake3::hazmat::ChainingValue

*Type Alias*: `[u8; 32]`

"Chaining value" is the academic term for a non-root or non-final hash.

Besides just sounding fancy, it turns out there are [security
reasons](https://jacko.io/tree_hashing.html) to be careful about the difference between
(root/final) hashes and (non-root/non-final) chaining values.



## blake3::hazmat::ContextKey

*Type Alias*: `[u8; 32]`

An alias to distinguish [`hash_derive_key_context`] outputs from other keys.



## blake3::hazmat::HasherExt

*Trait*

Extension methods for [`Hasher`]. This is the main entrypoint to the `hazmat` module.

**Methods:**

- `new_from_context_key`: Similar to [`Hasher::new_derive_key`] but using a pre-hashed [`ContextKey`] from
- `set_input_offset`: Configure the `Hasher` to process a chunk or subtree starting at `offset` bytes into the
- `finalize_non_root`: Finalize the non-root hash ("chaining value") of the current chunk or subtree.



## blake3::hazmat::Mode

*Enum*

The `mode` argument to [`merge_subtrees_root`] and friends

See the [module level examples](index.html#examples).

**Generic Parameters:**
- 'a

**Variants:**
- `Hash` - The default [`hash`][crate::hash] mode. Subtrees must be hashed with [`Hasher::new`].
- `KeyedHash(&'a [u8; 32])` - The [`keyed_hash`][crate::keyed_hash] mode. Subtrees must be hashed with
- `DeriveKeyMaterial(&'a ContextKey)` - The [`derive_key`][crate::derive_key] mode. Subtrees must be hashed with either

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## blake3::hazmat::hash_derive_key_context

*Function*

Hash a [`derive_key`](crate::derive_key) context string and return a [`ContextKey`].

This has the same security requirement as [`derive_key`](crate::derive_key). **The context
string should be hardcoded, globally unique, and application-specific.**

The _only_ valid uses for the returned [`ContextKey`] are
[`new_from_context_key`](HasherExt::new_from_context_key) and [`Mode::DeriveKeyMaterial`]
(together with the merge subtree functions).

# Example

```
use blake3::Hasher;
use blake3::hazmat::HasherExt;

let context_key = blake3::hazmat::hash_derive_key_context("foo");
let mut hasher = Hasher::new_from_context_key(&context_key);
hasher.update(b"bar");
let derived_key = *hasher.finalize().as_bytes();

assert_eq!(derived_key, blake3::derive_key("foo", b"bar"));
```

```rust
fn hash_derive_key_context(context: &str) -> ContextKey
```



## blake3::hazmat::left_subtree_len

*Function*

Given the length in bytes of either a complete input or a subtree input, return the number of
bytes that belong to its left child subtree. The rest belong to its right child subtree.

Concretely, this function returns the largest power-of-two number of bytes that's strictly less
than `input_len`. This leads to a tree where all left subtrees are "complete" and at least as
large as their sibling right subtrees, as specified in section 2.1 of [the BLAKE3
paper](https://github.com/BLAKE3-team/BLAKE3-specs/blob/master/blake3.pdf). For example, if an
input is exactly two chunks, the left subtree gets the first chunk and the right subtree gets
the second chunk. But if an input is two chunks plus one more byte, then its left subtree gets
two chunks, and its right subtree only gets one byte.

This function isn't meaningful for one chunk of input, because chunks don't have children. It
currently panics in debug mode if `input_len <= CHUNK_LEN`.

# Example

Hash a input of random length as two subtrees:

```
# #[cfg(feature = "std")] {
use blake3::hazmat::{left_subtree_len, merge_subtrees_root, HasherExt, Mode};
use blake3::{Hasher, CHUNK_LEN};

// Generate a random-length input. Note that to be split into two subtrees, the input length
// must be greater than CHUNK_LEN.
let input_len = rand::random_range(CHUNK_LEN + 1..1_000_000);
let mut input = vec![0; input_len];
rand::fill(&mut input[..]);

// Compute the left and right subtree hashes and then the root hash. left_subtree_len() tells
// us exactly where to split the input. Any other split would either panic (if we're lucky) or
// lead to an incorrect root hash.
let left_len = left_subtree_len(input_len as u64) as usize;
let left_subtree_cv = Hasher::new()
    .update(&input[..left_len])
    .finalize_non_root();
let right_subtree_cv = Hasher::new()
    .set_input_offset(left_len as u64)
    .update(&input[left_len..])
    .finalize_non_root();
let root_hash = merge_subtrees_root(&left_subtree_cv, &right_subtree_cv, Mode::Hash);

// Double check the answer.
assert_eq!(root_hash, blake3::hash(&input));
# }
```

```rust
fn left_subtree_len(input_len: u64) -> u64
```



## blake3::hazmat::max_subtree_len

*Function*

The maximum length of a subtree in bytes, given its starting offset in bytes

If you try to hash more than this many bytes as one subtree, you'll end up merging parent nodes
that shouldn't be merged, and your output will be garbage. [`Hasher::update`] will currently
panic in this case, but this is not guaranteed.

For input offset zero (the default), there is no maximum length, and this function returns
`None`. For all other offsets it returns `Some`. Note that valid offsets must be a multiple of
[`CHUNK_LEN`] (1024); it's not possible to start hashing a chunk in the middle.

In the example tree below, chunks are numbered by their _0-based index_. The subtree that
_starts_ with chunk 3, i.e. `input_offset = 3 * CHUNK_LEN`, includes only that one chunk, so
its max length is `Some(CHUNK_LEN)`. The subtree that starts with chunk 6 includes chunk 7 but
not chunk 8, so its max length is `Some(2 * CHUNK_LEN)`. The subtree that starts with chunk 12
includes chunks 13, 14, and 15, but if the tree were bigger it would not include chunk 16, so
its max length is `Some(4 * CHUNK_LEN)`. One way to think about the rule here is that, if you
go beyond the max subtree length from a given starting offset, you start dealing with subtrees
that include chunks _to the left_ of where you started.

```text
                          root
                /                       \
             .                             .
       /           \                 /           \
      .             .               .             .
   /    \         /    \         /    \         /    \
  .      .       .      .       .      .       .      .
 / \    / \     / \    / \     / \    / \     / \    / \
0  1   2  3    4  5   6  7    8  9   10 11   12 13  14 15
```

The general rule turns out to be that for a subtree starting at a 0-based chunk index N greater
than zero, the maximum number of chunks in that subtree is the largest power-of-two that
divides N, which is given by `1 << N.trailing_zeros()`.

This function can be useful for writing tests or debug assertions, but it's actually rare to
use this for real control flow. Callers who split their input recursively using
[`left_subtree_len`] will automatically satisfy the `max_subtree_len` bound and don't
necessarily need to check. It's also common to choose some fixed power-of-two subtree size, say
64 chunks, and divide your input up into slices of that fixed length (with the final slice
possibly short). This approach also automatically satisfies the `max_subtree_len` bound and
doesn't need to check. Proving that this is true can be an interesting exercise. Note that
chunks 0, 4, 8, and 12 all begin subtrees of at least 4 chunks in the example tree above.

# Panics

This function currently panics if `input_offset` is not a multiple of `CHUNK_LEN`. This is not
guaranteed.

```rust
fn max_subtree_len(input_offset: u64) -> Option<u64>
```



## blake3::hazmat::merge_subtrees_non_root

*Function*

Compute a non-root parent node chaining value from two child chaining values.

See the [module level examples](index.html#examples), particularly the discussion of valid tree
structures. The left and right child chaining values can come from either
[`Hasher::finalize_non_root`](HasherExt::finalize_non_root) or other calls to
`merge_subtrees_non_root`. "Chaining value" is the academic term for a non-root or non-final
hash.

```rust
fn merge_subtrees_non_root(left_child: &ChainingValue, right_child: &ChainingValue, mode: Mode) -> ChainingValue
```



## blake3::hazmat::merge_subtrees_root

*Function*

Compute a root hash from two child chaining values.

See the [module level examples](index.html#examples), particularly the discussion of valid tree
structures. The left and right child chaining values can come from either
[`Hasher::finalize_non_root`](HasherExt::finalize_non_root) or [`merge_subtrees_non_root`].
"Chaining value" is the academic term for a non-root or non-final hash.

Note that inputs of [`CHUNK_LEN`] or less don't produce any parent nodes and can't be hashed
using this function. In that case you must get the root hash from [`Hasher::finalize`] (or just
[`blake3::hash`](crate::hash)).

```rust
fn merge_subtrees_root(left_child: &ChainingValue, right_child: &ChainingValue, mode: Mode) -> crate::Hash
```



## blake3::hazmat::merge_subtrees_root_xof

*Function*

Build a root [`OutputReader`](crate::OutputReader) from two child chaining values.

See also the [module level examples](index.html#examples), particularly the discussion of valid
tree structures. The left and right child chaining values can come from either
[`Hasher::finalize_non_root`](HasherExt::finalize_non_root) or [`merge_subtrees_non_root`].
"Chaining value" is the academic term for a non-root or non-final hash.

Note that inputs of [`CHUNK_LEN`] or less don't produce any parent nodes and can't be hashed
using this function. In that case you must get the `OutputReader` from
[`Hasher::finalize_xof`].

# Example

```
use blake3::hazmat::{merge_subtrees_root_xof, HasherExt, Mode};
use blake3::{Hasher, CHUNK_LEN};

// Hash a 2-chunk subtree in steps. Note that only
// the final chunk can be shorter than CHUNK_LEN.
let chunk0 = &[42; CHUNK_LEN];
let chunk1 = b"hello world";
let chunk0_cv = Hasher::new()
    .update(chunk0)
    .finalize_non_root();
let chunk1_cv = Hasher::new()
    .set_input_offset(CHUNK_LEN as u64)
    .update(chunk1)
    .finalize_non_root();

// Obtain a blake3::OutputReader at the root and extract 1000 bytes.
let mut output_reader = merge_subtrees_root_xof(&chunk0_cv, &chunk1_cv, Mode::Hash);
let mut output_bytes = [0; 1_000];
output_reader.fill(&mut output_bytes);

// Double check the answer.
let mut hasher = Hasher::new();
hasher.update(chunk0);
hasher.update(chunk1);
let mut expected = [0; 1_000];
hasher.finalize_xof().fill(&mut expected);
assert_eq!(output_bytes, expected);
```

```rust
fn merge_subtrees_root_xof(left_child: &ChainingValue, right_child: &ChainingValue, mode: Mode) -> crate::OutputReader
```



