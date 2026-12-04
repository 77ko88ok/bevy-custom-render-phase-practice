**swash > text > unicode**

# Module: text::unicode

## Contents

**Structs**

- [`Properties`](#properties) - Compact, constant time reference to Unicode properties for a character.

**Enums**

- [`BracketType`](#brackettype) - Bracket type of a character.

**Traits**

- [`Codepoint`](#codepoint) - Trait that exposes Unicode properties for the `char` type.

---

## swash::text::unicode::BracketType

*Enum*

Bracket type of a character.

**Variants:**
- `None` - Not a bracket.
- `Open(char)` - An opening bracket with the associated closing bracket.
- `Close(char)` - A closing bracket with the associated opening bracket.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## swash::text::unicode::Codepoint

*Trait*

Trait that exposes Unicode properties for the `char` type.

**Methods:**

- `properties`: Returns the codepoint properties.
- `category`: Returns the category of the character.
- `block`: Returns the unicode block that contains the character.
- `script`: Returns the script to which the character belongs.
- `combining_class`: Returns the canonical combining class of the character.
- `bidi_class`: Returns the bidirectional type of the character.
- `joining_type`: Returns the joining type of the character.
- `cluster_break`: Returns the cluster break property for the character.
- `word_break`: Returns the word break property for the character.
- `line_break`: Returns the line break property for the character.
- `is_emoji`: Returns true if the character is an emoji.
- `is_extended_pictographic`: Returns true if the character is an extended pictographic symbol.
- `bracket_type`: Returns the bracket type of the character.
- `opening_bracket`: If the character is a closing bracket, returns its opening bracket
- `closing_bracket`: If the character is an opening bracket, returns its closing bracket
- `mirror`: Returns the mirror of the character, if any.
- `compose`: Returns the composition of two characters, if any.
- `decompose`: Returns the canonical decomposition of the character.
- `decompose_compatible`: Returns the compatibility decomposition of the character.



## swash::text::unicode::Properties

*Struct*

Compact, constant time reference to Unicode properties for a character.

**Tuple Struct**: `()`

**Methods:**

- `fn category(self: Self) -> Category` - Returns the category of the character.
- `fn block(self: Self) -> Block` - Returns the unicode block that contains the character.
- `fn script(self: Self) -> Script` - Returns the script to which the character belongs.
- `fn combining_class(self: Self) -> u8` - Returns the canonical combining class of the character.
- `fn bidi_class(self: Self) -> BidiClass` - Returns the bidirectional type of the character.
- `fn joining_type(self: Self) -> JoiningType` - Returns the joining type of the character.
- `fn cluster_break(self: Self) -> ClusterBreak` - Returns the cluster break property for the character.
- `fn word_break(self: Self) -> WordBreak` - Returns the word break property for the character.
- `fn line_break(self: Self) -> LineBreak` - Returns the line break property for the character.
- `fn is_emoji(self: Self) -> bool` - Returns true if the character is an emoji.
- `fn is_extended_pictographic(self: Self) -> bool` - Returns true if the character is an extended pictographic symbol.
- `fn is_open_bracket(self: Self) -> bool` - Returns true if the character is an opening bracket.
- `fn is_close_bracket(self: Self) -> bool` - Returns true if the character is a closing bracket.

**Traits:** Eq, Copy

**Trait Implementations:**

- **From**
  - `fn from(ch: u32) -> Self`
- **From**
  - `fn from(a: &CharInfo) -> Self`
- **From**
  - `fn from(ch: &char) -> Self`
- **From**
  - `fn from(a: CharInfo) -> Self`
- **From**
  - `fn from(ch: char) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(ch: &u32) -> Self`
- **Default**
  - `fn default() -> Self`



