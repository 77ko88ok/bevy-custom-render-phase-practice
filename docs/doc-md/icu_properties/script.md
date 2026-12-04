**icu_properties > script**

# Module: script

## Contents

**Structs**

- [`ScriptExtensionsSet`](#scriptextensionsset) - A struct that wraps a [`Script`] array, such as in the return value for
- [`ScriptWithExtensions`](#scriptwithextensions) - A struct that represents the data for the Script and `Script_Extensions` properties.
- [`ScriptWithExtensionsBorrowed`](#scriptwithextensionsborrowed) - A borrowed wrapper around script extension data, returned by

---

## icu_properties::script::ScriptExtensionsSet

*Struct*

A struct that wraps a [`Script`] array, such as in the return value for
[`get_script_extensions_val()`](ScriptWithExtensionsBorrowed::get_script_extensions_val).

**Generic Parameters:**
- 'a

**Methods:**

- `fn contains(self: &Self, x: &Script) -> bool` - Returns whether this set contains the given script.
- `fn iter(self: &Self) -> impl Trait` - Gets an iterator over the elements.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## icu_properties::script::ScriptWithExtensions

*Struct*

A struct that represents the data for the Script and `Script_Extensions` properties.

✨ *Enabled with the `compiled_data` Cargo feature.*

[📚 Help choosing a constructor](icu_provider::constructors)

Most useful methods are on [`ScriptWithExtensionsBorrowed`] obtained by calling [`ScriptWithExtensions::as_borrowed()`]

# Examples

```
use icu::properties::script::ScriptWithExtensions;
use icu::properties::props::Script;
let swe = ScriptWithExtensions::new();

// get the `Script` property value
assert_eq!(swe.get_script_val('ـ'), Script::Common); // U+0640 ARABIC TATWEEL
assert_eq!(swe.get_script_val('\u{0650}'), Script::Inherited); // U+0650 ARABIC KASRA
assert_eq!(swe.get_script_val('٠'), Script::Arabic); // // U+0660 ARABIC-INDIC DIGIT ZERO
assert_eq!(swe.get_script_val('ﷲ'), Script::Arabic); // U+FDF2 ARABIC LIGATURE ALLAH ISOLATED FORM

// get the `Script_Extensions` property value
assert_eq!(
    swe.get_script_extensions_val('ـ') // U+0640 ARABIC TATWEEL
        .iter().collect::<Vec<_>>(),
    [Script::Arabic, Script::Syriac, Script::Mandaic, Script::Manichaean,
         Script::PsalterPahlavi, Script::Adlam, Script::HanifiRohingya, Script::Sogdian,
         Script::OldUyghur]
);
assert_eq!(
    swe.get_script_extensions_val('🥳') // U+1F973 FACE WITH PARTY HORN AND PARTY HAT
        .iter().collect::<Vec<_>>(),
    [Script::Common]
);
assert_eq!(
    swe.get_script_extensions_val('\u{200D}') // ZERO WIDTH JOINER
        .iter().collect::<Vec<_>>(),
    [Script::Inherited]
);
assert_eq!(
    swe.get_script_extensions_val('௫') // U+0BEB TAMIL DIGIT FIVE
        .iter().collect::<Vec<_>>(),
    [Script::Tamil, Script::Grantha]
);

// check containment of a `Script` value in the `Script_Extensions` value
// U+0650 ARABIC KASRA
assert!(!swe.has_script('\u{0650}', Script::Inherited)); // main Script value
assert!(swe.has_script('\u{0650}', Script::Arabic));
assert!(swe.has_script('\u{0650}', Script::Syriac));
assert!(!swe.has_script('\u{0650}', Script::Thaana));

// get a `CodePointInversionList` for when `Script` value is contained in `Script_Extensions` value
let syriac = swe.get_script_extensions_set(Script::Syriac);
assert!(syriac.contains('\u{0650}')); // ARABIC KASRA
assert!(!syriac.contains('٠')); // ARABIC-INDIC DIGIT ZERO
assert!(!syriac.contains('ﷲ')); // ARABIC LIGATURE ALLAH ISOLATED FORM
assert!(syriac.contains('܀')); // SYRIAC END OF PARAGRAPH
assert!(syriac.contains('\u{074A}')); // SYRIAC BARREKH
```

**Methods:**

- `fn new() -> ScriptWithExtensionsBorrowed<'static>` - Creates a new instance of `ScriptWithExtensionsBorrowed` using compiled data.
- `fn try_new_unstable<impl DataProvider<PropertyScriptWithExtensionsV1> + ?Sized>(provider: &impl Trait) -> Result<Self, DataError>` - A version of [`Self::new`] that uses custom data provided by a [`DataProvider`].
- `fn as_borrowed(self: &Self) -> ScriptWithExtensionsBorrowed` - Construct a borrowed version of this type that can be queried.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::script::ScriptWithExtensionsBorrowed

*Struct*

A borrowed wrapper around script extension data, returned by
[`ScriptWithExtensions::as_borrowed()`]. More efficient to query.

**Generic Parameters:**
- 'a

**Methods:**

- `fn get_script_val(self: Self, ch: char) -> Script` - Returns the `Script` property value for this code point.
- `fn get_script_val32(self: Self, code_point: u32) -> Script` - See [`Self::get_script_val`].
- `fn get_script_extensions_val(self: Self, ch: char) -> ScriptExtensionsSet<'a>` - Return the `Script_Extensions` property value for this code point.
- `fn get_script_extensions_val32(self: Self, code_point: u32) -> ScriptExtensionsSet<'a>` - See [`Self::get_script_extensions_val`].
- `fn has_script(self: Self, ch: char, script: Script) -> bool` - Returns whether `script` is contained in the `Script_Extensions`
- `fn has_script32(self: Self, code_point: u32, script: Script) -> bool` - See [`Self::has_script`].
- `fn get_script_extensions_ranges(self: Self, script: Script) -> impl Trait` - Returns all of the matching `CodePointMapRange`s for the given [`Script`]
- `fn new() -> Self` - Creates a new instance of `ScriptWithExtensionsBorrowed` using compiled data.
- `fn static_to_owned(self: Self) -> ScriptWithExtensions` - Cheaply converts a [`ScriptWithExtensionsBorrowed<'static>`] into a [`ScriptWithExtensions`].

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



