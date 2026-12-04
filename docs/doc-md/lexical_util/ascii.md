**lexical_util > ascii**

# Module: ascii

## Contents

**Functions**

- [`is_valid_ascii`](#is_valid_ascii) - Determine if a character is a valid ASCII character for float grammar.
- [`is_valid_ascii_slice`](#is_valid_ascii_slice) - Determine if a slice is all valid ASCII characters for float grammar.
- [`is_valid_letter`](#is_valid_letter) - Determine if a character is a valid ASCII letter.
- [`is_valid_letter_slice`](#is_valid_letter_slice) - Determine if a slice is all valid ASCII letters.

---

## lexical_util::ascii::is_valid_ascii

*Function*

Determine if a character is a valid ASCII character for float grammar.

```rust
fn is_valid_ascii(c: u8) -> bool
```



## lexical_util::ascii::is_valid_ascii_slice

*Function*

Determine if a slice is all valid ASCII characters for float grammar.

```rust
fn is_valid_ascii_slice(slc: &[u8]) -> bool
```



## lexical_util::ascii::is_valid_letter

*Function*

Determine if a character is a valid ASCII letter.

```rust
fn is_valid_letter(c: u8) -> bool
```



## lexical_util::ascii::is_valid_letter_slice

*Function*

Determine if a slice is all valid ASCII letters.

```rust
fn is_valid_letter_slice(slc: &[u8]) -> bool
```



