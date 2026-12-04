**nu_ansi_term > style**

# Module: style

## Contents

**Structs**

- [`Style`](#style) - A style is a collection of properties that can format a string

**Enums**

- [`Color`](#color) - A color is one specific type of ANSI escape code, and can refer

---

## nu_ansi_term::style::Color

*Enum*

A color is one specific type of ANSI escape code, and can refer
to either the foreground or background color.

These use the standard numeric sequences.
See <http://invisible-island.net/xterm/ctlseqs/ctlseqs.html>

**Variants:**
- `Black` - Color #0 (foreground code `30`, background code `40`).
- `DarkGray` - Color #0 (foreground code `90`, background code `100`).
- `Red` - Color #1 (foreground code `31`, background code `41`).
- `LightRed` - Color #1 (foreground code `91`, background code `101`).
- `Green` - Color #2 (foreground code `32`, background code `42`).
- `LightGreen` - Color #2 (foreground code `92`, background code `102`).
- `Yellow` - Color #3 (foreground code `33`, background code `43`).
- `LightYellow` - Color #3 (foreground code `93`, background code `103`).
- `Blue` - Color #4 (foreground code `34`, background code `44`).
- `LightBlue` - Color #4 (foreground code `94`, background code `104`).
- `Purple` - Color #5 (foreground code `35`, background code `45`).
- `LightPurple` - Color #5 (foreground code `95`, background code `105`).
- `Magenta` - Color #5 (foreground code `35`, background code `45`).
- `LightMagenta` - Color #5 (foreground code `95`, background code `105`).
- `Cyan` - Color #6 (foreground code `36`, background code `46`).
- `LightCyan` - Color #6 (foreground code `96`, background code `106`).
- `White` - Color #7 (foreground code `37`, background code `47`).
- `LightGray` - Color #7 (foreground code `97`, background code `107`).
- `Fixed(u8)` - A color number from 0 to 255, for use in 256-color terminal
- `Rgb(u8, u8, u8)` - A 24-bit Rgb color, as specified by ISO-8613-3.
- `Default` - The default color (foreground code `39`, background codr `49`).

**Methods:**

- `fn paint<'a, I, S>(self: Self, input: I) -> AnsiGenericString<'a, S>` - Paints the given text with this color, returning an ANSI string.
- `fn normal(self: Self) -> Style` - Returns a `Style` with the foreground color set to this color.
- `fn bold(self: Self) -> Style` - Returns a `Style` with the foreground color set to this color and the
- `fn dimmed(self: Self) -> Style` - Returns a `Style` with the foreground color set to this color and the
- `fn italic(self: Self) -> Style` - Returns a `Style` with the foreground color set to this color and the
- `fn underline(self: Self) -> Style` - Returns a `Style` with the foreground color set to this color and the
- `fn blink(self: Self) -> Style` - Returns a `Style` with the foreground color set to this color and the
- `fn reverse(self: Self) -> Style` - Returns a `Style` with the foreground color set to this color and the
- `fn hidden(self: Self) -> Style` - Returns a `Style` with the foreground color set to this color and the
- `fn strikethrough(self: Self) -> Style` - Returns a `Style` with the foreground color set to this color and the
- `fn reset_before_style(self: Self) -> Style` - Returns a `Style` thats resets all styling before applying
- `fn on(self: Self, background: Color) -> Style` - Returns a `Style` with the foreground color set to this color and the
- `fn prefix(self: Self) -> Prefix` - The prefix bytes for this color as a `Style`. These are the bytes
- `fn infix(self: Self, next: Color) -> Infix` - The infix bytes between this color and `next` color. These are the bytes
- `fn suffix(self: Self) -> Suffix` - The suffix for this color as a `Style`. These are the bytes that

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## nu_ansi_term::style::Style

*Struct*

A style is a collection of properties that can format a string
using ANSI escape codes.

# Examples

```
use nu_ansi_term::{Style, Color};

let style = Style::new().bold().on(Color::Black);
println!("{}", style.paint("Bold on black"));
```

**Fields:**
- `foreground: Option<Color>` - The style's foreground color, if it has one.
- `background: Option<Color>` - The style's background color, if it has one.
- `is_bold: bool` - Whether this style is bold.
- `is_dimmed: bool` - Whether this style is dimmed.
- `is_italic: bool` - Whether this style is italic.
- `is_underline: bool` - Whether this style is underlined.
- `is_blink: bool` - Whether this style is blinking.
- `is_reverse: bool` - Whether this style has reverse colors.
- `is_hidden: bool` - Whether this style is hidden.
- `is_strikethrough: bool` - Whether this style is struckthrough.
- `prefix_with_reset: bool` - Wether this style is always displayed starting with a reset code to clear any remaining style artifacts

**Methods:**

- `fn paint<'a, I, S>(self: Self, input: I) -> AnsiGenericString<'a, S>` - Paints the given text with this color, returning an ANSI string.
- `fn new() -> Style` - Creates a new Style with no properties set.
- `fn reset_before_style(self: &Self) -> Style` - Returns a [`Style`] with the `Style.prefix_with_reset` property set.
- `fn bold(self: &Self) -> Style` - Returns a `Style` with the bold property set.
- `fn dimmed(self: &Self) -> Style` - Returns a `Style` with the dimmed property set.
- `fn italic(self: &Self) -> Style` - Returns a `Style` with the italic property set.
- `fn underline(self: &Self) -> Style` - Returns a `Style` with the underline property set.
- `fn blink(self: &Self) -> Style` - Returns a `Style` with the blink property set.
- `fn reverse(self: &Self) -> Style` - Returns a `Style` with the reverse property set.
- `fn hidden(self: &Self) -> Style` - Returns a `Style` with the hidden property set.
- `fn strikethrough(self: &Self) -> Style` - Returns a `Style` with the strikethrough property set.
- `fn fg(self: &Self, foreground: Color) -> Style` - Returns a `Style` with the foreground color property set.
- `fn on(self: &Self, background: Color) -> Style` - Returns a `Style` with the background color property set.
- `fn is_plain(self: Self) -> bool` - Return true if this `Style` has no actual styles, and can be written
- `fn prefix(self: Self) -> Prefix` - The prefix bytes for this style. These are the bytes that tell the
- `fn infix(self: Self, next: Style) -> Infix` - The infix bytes between this style and `next` style. These are the bytes
- `fn suffix(self: Self) -> Suffix` - The suffix for this style. These are the bytes that tell the terminal

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, fmt: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(color: Color) -> Style` - You can turn a `Color` into a `Style` with the foreground color set
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Style` - Returns a style with *no* properties set. Formatting text using this
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



