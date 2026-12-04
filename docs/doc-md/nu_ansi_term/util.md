**nu_ansi_term > util**

# Module: util

## Contents

**Functions**

- [`sub_string`](#sub_string) - Return a substring of the given AnsiStrings sequence, while keeping the formatting.
- [`unstyle`](#unstyle) - Return a concatenated copy of `strs` without the formatting, as an allocated `String`.
- [`unstyled_len`](#unstyled_len) - Return the unstyled length of AnsiStrings. This is equaivalent to `unstyle(strs).len()`.

---

## nu_ansi_term::util::sub_string

*Function*

Return a substring of the given AnsiStrings sequence, while keeping the formatting.

```rust
fn sub_string(start: usize, len: usize, strs: &crate::display::AnsiStrings) -> alloc::vec::Vec<crate::display::AnsiString<'static>>
```



## nu_ansi_term::util::unstyle

*Function*

Return a concatenated copy of `strs` without the formatting, as an allocated `String`.

```rust
fn unstyle(strs: &crate::display::AnsiStrings) -> alloc::string::String
```



## nu_ansi_term::util::unstyled_len

*Function*

Return the unstyled length of AnsiStrings. This is equaivalent to `unstyle(strs).len()`.

```rust
fn unstyled_len(strs: &crate::display::AnsiStrings) -> usize
```



