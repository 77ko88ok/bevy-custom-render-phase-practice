**lexical_util > digit**

# Module: digit

## Contents

**Functions**

- [`char_is_digit`](#char_is_digit) - Determine if a character is a digit.
- [`char_is_digit_const`](#char_is_digit_const) - Determine if a character is a digit with a radix known at compile time.
- [`char_to_digit`](#char_to_digit) - Convert a character to a digit.
- [`char_to_digit_const`](#char_to_digit_const) - Convert a character to a digit with a radix known at compile time.
- [`char_to_valid_digit_const`](#char_to_valid_digit_const) - Unchecked, highly optimized algorithm to convert a char to a digit.
- [`digit_to_char`](#digit_to_char) - Convert a digit to a character. This uses a pre-computed table to avoid
- [`digit_to_char_const`](#digit_to_char_const) - Convert a digit to a character with a radix known at compile time.

---

## lexical_util::digit::char_is_digit

*Function*

Determine if a character is a digit.

```rust
fn char_is_digit(c: u8, radix: u32) -> bool
```



## lexical_util::digit::char_is_digit_const

*Function*

Determine if a character is a digit with a radix known at compile time.

```rust
fn char_is_digit_const(c: u8, radix: u32) -> bool
```



## lexical_util::digit::char_to_digit

*Function*

Convert a character to a digit.

```rust
fn char_to_digit(c: u8, radix: u32) -> Option<u32>
```



## lexical_util::digit::char_to_digit_const

*Function*

Convert a character to a digit with a radix known at compile time.

This optimizes for cases where radix is <= 10, and uses a decent,
match-based fallback algorithm.

```rust
fn char_to_digit_const(c: u8, radix: u32) -> Option<u32>
```



## lexical_util::digit::char_to_valid_digit_const

*Function*

Unchecked, highly optimized algorithm to convert a char to a digit.
This only works if the input character is known to be a valid digit.

```rust
fn char_to_valid_digit_const(c: u8, radix: u32) -> u32
```



## lexical_util::digit::digit_to_char

*Function*

Convert a digit to a character. This uses a pre-computed table to avoid
branching.

# Panics

Panics if `digit >= 36`.

```rust
fn digit_to_char(digit: u32) -> u8
```



## lexical_util::digit::digit_to_char_const

*Function*

Convert a digit to a character with a radix known at compile time.

This optimizes for cases where radix is <= 10, and uses a decent,
match-based fallback algorithm.

```rust
fn digit_to_char_const(digit: u32, radix: u32) -> u8
```



