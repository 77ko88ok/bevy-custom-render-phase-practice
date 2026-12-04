**lexical_util > algorithm**

# Module: algorithm

## Contents

**Functions**

- [`cannot_overflow`](#cannot_overflow) - Check to see if parsing the float cannot possible overflow.
- [`copy_to_dst`](#copy_to_dst) - Copy bytes from source to destination.
- [`ltrim_char_count`](#ltrim_char_count) - Count the number of leading characters equal to a given value.
- [`rtrim_char_count`](#rtrim_char_count) - Count the number of trailing characters equal to a given value.

---

## lexical_util::algorithm::cannot_overflow

*Function*

Check to see if parsing the float cannot possible overflow.

This allows major optimizations for those types, since we can skip checked
arithmetic. Adapted from the rust [corelib][`core`].

[`core`]: <https://doc.rust-lang.org/1.81.0/src/core/num/mod.rs.html#1389>

```rust
fn cannot_overflow<T>(length: usize, radix: u32) -> bool
```



## lexical_util::algorithm::copy_to_dst

*Function*

Copy bytes from source to destination.

This is only used in our compact and radix integer formatted, so
performance isn't the highest consideration here.

```rust
fn copy_to_dst<T, Bytes>(dst: & mut [T], src: Bytes) -> usize
```



## lexical_util::algorithm::ltrim_char_count

*Function*

Count the number of leading characters equal to a given value.

```rust
fn ltrim_char_count(slc: &[u8], c: u8) -> usize
```



## lexical_util::algorithm::rtrim_char_count

*Function*

Count the number of trailing characters equal to a given value.

```rust
fn rtrim_char_count(slc: &[u8], c: u8) -> usize
```



