**icu_properties > emoji > EmojiSetDataBorrowed**

# Module: emoji::EmojiSetDataBorrowed

## Contents

**Functions**

- [`contains`](#contains) - Check if the set contains the code point.
- [`contains_str`](#contains_str) - Check if the set contains the string. Strings consisting of one character

---

## icu_properties::emoji::EmojiSetDataBorrowed::contains

*Function*

Check if the set contains the code point.

```rust
fn contains(self: Self, ch: char) -> bool
```



## icu_properties::emoji::EmojiSetDataBorrowed::contains_str

*Function*

Check if the set contains the string. Strings consisting of one character
are treated as a character/code point.

This matches ICU behavior for ICU's `UnicodeSet`.

```rust
fn contains_str(self: Self, s: &str) -> bool
```



