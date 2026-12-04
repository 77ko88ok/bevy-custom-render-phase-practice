**const_panic > fmt > char_formatting**

# Module: fmt::char_formatting

## Contents

**Structs**

- [`FmtChar`](#fmtchar) - An byte slice with a display/debug formatted `char`.

**Functions**

- [`char_to_debug`](#char_to_debug) - Debug formats a `char`
- [`char_to_display`](#char_to_display) - Display formats a `char`

---

## const_panic::fmt::char_formatting::FmtChar

*Struct*

An byte slice with a display/debug formatted `char`.

To get the encoded character, you need to do
`&fmt_char.encoded()[..fmt_char.len()]`.

**Methods:**

- `fn encoded(self: &Self) -> &[u8; 12]` - Array which contains the display/debug-formatted  `char`,
- `fn len(self: &Self) -> usize` - The length of the subslice that contains the formatted character.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## const_panic::fmt::char_formatting::char_to_debug

*Function*

Debug formats a `char`

```rust
fn char_to_debug(c: char) -> FmtChar
```



## const_panic::fmt::char_formatting::char_to_display

*Function*

Display formats a `char`

```rust
fn char_to_display(char: char) -> FmtChar
```



