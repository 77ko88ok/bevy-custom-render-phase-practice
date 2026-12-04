**const_fnv1a_hash**

# Module: const_fnv1a_hash

## Contents

**Functions**

- [`fnv1a_hash_128`](#fnv1a_hash_128) - Computes 128-bits fnv1a hash of the given slice, or up-to limit if provided. If limit is zero or exceeds slice length, slice length is used instead.
- [`fnv1a_hash_16_xor`](#fnv1a_hash_16_xor) - Computes 32-bits fnv1a hash and XORs higher and lower 16-bits.
- [`fnv1a_hash_32`](#fnv1a_hash_32) - Computes 32-bits fnv1a hash of the given slice, or up-to limit if provided. If limit is zero or exceeds slice length, slice length is used instead.
- [`fnv1a_hash_64`](#fnv1a_hash_64) - Computes 64-bits fnv1a hash of the given slice, or up-to limit if provided. If limit is zero or exceeds slice length, slice length is used instead.
- [`fnv1a_hash_str_128`](#fnv1a_hash_str_128) - Computes 128-bit fnv1a hash from a str.
- [`fnv1a_hash_str_16_xor`](#fnv1a_hash_str_16_xor) - Computes 16-bit fnv1a hash from a str using XOR folding.
- [`fnv1a_hash_str_32`](#fnv1a_hash_str_32) - Computes 32-bit fnv1a hash from a str.
- [`fnv1a_hash_str_64`](#fnv1a_hash_str_64) - Computes 64-bit fnv1a hash from a str.

---

## const_fnv1a_hash::fnv1a_hash_128

*Function*

Computes 128-bits fnv1a hash of the given slice, or up-to limit if provided. If limit is zero or exceeds slice length, slice length is used instead.

```rust
fn fnv1a_hash_128(bytes: &[u8], limit: Option<usize>) -> u128
```



## const_fnv1a_hash::fnv1a_hash_16_xor

*Function*

Computes 32-bits fnv1a hash and XORs higher and lower 16-bits.
This results in a 16-bits hash value.
Up to limit if provided, otherwise slice length.
If limit is zero or exceeds slice length, slice length is used instead.

```rust
fn fnv1a_hash_16_xor(bytes: &[u8], limit: Option<usize>) -> u16
```



## const_fnv1a_hash::fnv1a_hash_32

*Function*

Computes 32-bits fnv1a hash of the given slice, or up-to limit if provided. If limit is zero or exceeds slice length, slice length is used instead.

```rust
fn fnv1a_hash_32(bytes: &[u8], limit: Option<usize>) -> u32
```



## const_fnv1a_hash::fnv1a_hash_64

*Function*

Computes 64-bits fnv1a hash of the given slice, or up-to limit if provided. If limit is zero or exceeds slice length, slice length is used instead.

```rust
fn fnv1a_hash_64(bytes: &[u8], limit: Option<usize>) -> u64
```



## const_fnv1a_hash::fnv1a_hash_str_128

*Function*

Computes 128-bit fnv1a hash from a str.

```rust
fn fnv1a_hash_str_128(input: &str) -> u128
```



## const_fnv1a_hash::fnv1a_hash_str_16_xor

*Function*

Computes 16-bit fnv1a hash from a str using XOR folding.

```rust
fn fnv1a_hash_str_16_xor(input: &str) -> u16
```



## const_fnv1a_hash::fnv1a_hash_str_32

*Function*

Computes 32-bit fnv1a hash from a str.

```rust
fn fnv1a_hash_str_32(input: &str) -> u32
```



## const_fnv1a_hash::fnv1a_hash_str_64

*Function*

Computes 64-bit fnv1a hash from a str.

```rust
fn fnv1a_hash_str_64(input: &str) -> u64
```



