**icu_properties > code_point_set > CodePointSetData**

# Module: code_point_set::CodePointSetData

## Contents

**Functions**

- [`as_borrowed`](#as_borrowed) - Construct a borrowed version of this type that can be queried.
- [`new`](#new) - Creates a new [`CodePointSetDataBorrowed`] for a [`BinaryProperty`].
- [`new_for_ecma262`](#new_for_ecma262) - Returns a type capable of looking up values for a property specified as a string, as long as it is a

---

## icu_properties::code_point_set::CodePointSetData::as_borrowed

*Function*

Construct a borrowed version of this type that can be queried.

This owned version if returned by functions that use a runtime data provider.

```rust
fn as_borrowed(self: &Self) -> CodePointSetDataBorrowed
```



## icu_properties::code_point_set::CodePointSetData::new

*Function*

Creates a new [`CodePointSetDataBorrowed`] for a [`BinaryProperty`].

✨ *Enabled with the `compiled_data` Cargo feature.*

[📚 Help choosing a constructor](icu_provider::constructors)

```rust
fn new<P>() -> CodePointSetDataBorrowed<'static>
```



## icu_properties::code_point_set::CodePointSetData::new_for_ecma262

*Function*

Returns a type capable of looking up values for a property specified as a string, as long as it is a
[binary property listed in ECMA-262][ecma], using strict matching on the names in the spec.

This handles every property required by ECMA-262 `/u` regular expressions, except for:

- `Script` and `General_Category`: handle these directly using property values parsed via
  [`PropertyParser<GeneralCategory>`] and [`PropertyParser<Script>`]
  if necessary.
- `Script_Extensions`: handle this directly using APIs from [`crate::script::ScriptWithExtensions`]
- `General_Category` mask values: Handle this alongside `General_Category` using [`GeneralCategoryGroup`],
  using property values parsed via [`PropertyParser<GeneralCategory>`] if necessary
- `Assigned`, `All`, and `ASCII` pseudoproperties: Handle these using their equivalent sets:
   - `Any` can be expressed as the range `[\u{0}-\u{10FFFF}]`
   - `Assigned` can be expressed as the inverse of the set `gc=Cn` (i.e., `\P{gc=Cn}`).
   - `ASCII` can be expressed as the range `[\u{0}-\u{7F}]`
- `General_Category` property values can themselves be treated like properties using a shorthand in ECMA262,
  simply create the corresponding `GeneralCategory` set.

✨ *Enabled with the `compiled_data` Cargo feature.*

[📚 Help choosing a constructor](icu_provider::constructors)

```
use icu::properties::CodePointSetData;

let emoji = CodePointSetData::new_for_ecma262(b"Emoji")
    .expect("is an ECMA-262 property");

assert!(emoji.contains('🔥')); // U+1F525 FIRE
assert!(!emoji.contains('V'));
```

[ecma]: https://tc39.es/ecma262/#table-binary-unicode-properties

```rust
fn new_for_ecma262(prop: &[u8]) -> Option<crate::CodePointSetDataBorrowed<'static>>
```



