**swash > text > analyze**

# Module: text::analyze

## Contents

**Structs**

- [`Analyze`](#analyze) - Iterator that yields Unicode properties and boundary analysis.

**Enums**

- [`WordBreakStrength`](#wordbreakstrength) - Word breaking strength (corresponds to <https://drafts.csswg.org/css-text/#word-break-property>).

**Functions**

- [`analyze`](#analyze) - Returns an iterator yielding unicode properties and boundary analysis for

---

## swash::text::analyze::Analyze

*Struct*

Iterator that yields Unicode properties and boundary analysis.
This iterator is created by the [`analyze`] function.

**Generic Parameters:**
- I

**Methods:**

- `fn needs_bidi_resolution(self: &Self) -> bool` - Returns true if the analysis indicates that bidi resolution is
- `fn set_break_strength(self: & mut Self, strength: WordBreakStrength)` - Sets the word breaking strength that will be used to analyze the next character.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## swash::text::analyze::WordBreakStrength

*Enum*

Word breaking strength (corresponds to <https://drafts.csswg.org/css-text/#word-break-property>).

**Variants:**
- `Normal` - Words can be broken according to their normal Unicode rules.
- `BreakAll` - Breaking treats numeric, alphabetic, and Southeast Asian classes as Ideographic. Note that this does not affect
- `KeepAll` - Breaking between typographic letter units or the NU, AL, AI, or ID classes is prohibited.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## swash::text::analyze::analyze

*Function*

Returns an iterator yielding unicode properties and boundary analysis for
each character in the specified sequence.

```rust
fn analyze<I>(chars: I) -> Analyze<<I as >::IntoIter>
```



