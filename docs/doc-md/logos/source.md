**logos > source**

# Module: source

## Contents

**Traits**

- [`Chunk`](#chunk) - A fixed, statically sized chunk of data that can be read from the `Source`.
- [`Source`](#source) - Trait for types the `Lexer` can read from.

---

## logos::source::Chunk

*Trait*

A fixed, statically sized chunk of data that can be read from the `Source`.

This is implemented for `u8`, as well as byte arrays `&[u8; 1]` to `&[u8; 32]`.

**Methods:**

- `SIZE`: Size of the chunk being accessed in bytes.
- `from_ptr`: Create a chunk from a raw byte pointer.



## logos::source::Source

*Trait*

Trait for types the `Lexer` can read from.

Most notably this is implemented for `&str`. It is unlikely you will
ever want to use this Trait yourself, unless implementing a new `Source`
the `Lexer` can use.

SAFETY: Unless the unsafe functions of this trait are disabled with the `forbid_unsafe`
feature, the correctness of the unsafe functions of this trait depend on the correct
implementation of the `len` and `find_boundary` functions so generated code does not request
out-of-bounds access.

**Methods:**

- `Slice`: A type this `Source` can be sliced into.
- `len`: Length of the source
- `read`: Read a chunk of bytes into an array. Returns `None` when reading
- `slice`: Get a slice of the source at given range. This is analogous to
- `slice_unchecked`: Get a slice of the source at given range. This is analogous to
- `find_boundary`: For `&str` sources attempts to find the closest `char` boundary at which source
- `is_boundary`: Check if `index` is valid for this `Source`, that is:



