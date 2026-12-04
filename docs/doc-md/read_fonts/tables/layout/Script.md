**read_fonts > tables > layout > script**

# Module: tables::layout::script

## Contents

**Structs**

- [`ScriptTags`](#scripttags) - A prioritized list of OpenType script tags mapped from a Unicode script
- [`SelectedScript`](#selectedscript) - A script chosen from a set of candidate tags.

---

## read_fonts::tables::layout::script::ScriptTags

*Struct*

A prioritized list of OpenType script tags mapped from a Unicode script
tag.

This is useful as input to [`ScriptList::select`] when you have a Unicode
script and would like to find the appropriate OpenType script for shaping.

**Methods:**

- `fn from_unicode(unicode_script: Tag) -> Self` - Given a [Unicode script code](https://unicode.org/iso15924/iso15924-codes.html),
- `fn as_slice(self: &Self) -> &[Tag]` - Returns a slice containing the mapped script tags.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## read_fonts::tables::layout::script::SelectedScript

*Struct*

A script chosen from a set of candidate tags.

Returned by the [`ScriptList::select`] method.

**Fields:**
- `tag: super::Tag` - The actual OpenType tag of the chosen script.
- `index: u16` - Index of the script in the [`ScriptList`].
- `is_fallback: bool` - True if a script was chosen that wasn't in the requested list.

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



