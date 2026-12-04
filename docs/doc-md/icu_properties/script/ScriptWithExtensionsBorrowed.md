**icu_properties > script > ScriptWithExtensionsBorrowed**

# Module: script::ScriptWithExtensionsBorrowed

## Contents

**Functions**

- [`get_script_extensions_val`](#get_script_extensions_val) - Return the `Script_Extensions` property value for this code point.
- [`get_script_val`](#get_script_val) - Returns the `Script` property value for this code point.
- [`has_script`](#has_script) - Returns whether `script` is contained in the `Script_Extensions`

---

## icu_properties::script::ScriptWithExtensionsBorrowed::get_script_extensions_val

*Function*

Return the `Script_Extensions` property value for this code point.

If `code_point` has `Script_Extensions`, then return the Script codes in
the `Script_Extensions`. In this case, the [`Script`] property value
(normally `Common` or `Inherited`) is not included in the [`ScriptExtensionsSet`].

If `c` does not have `Script_Extensions`, then the one [`Script`] code is put
into the [`ScriptExtensionsSet`] and also returned.

If `c` is not a valid code point, then return an empty [`ScriptExtensionsSet`].

# Examples

```
use icu::properties::script::ScriptWithExtensions;
use icu::properties::props::Script;

let swe = ScriptWithExtensions::new();

assert_eq!(
    swe.get_script_extensions_val('𐓐') // U+104D0 OSAGE CAPITAL LETTER KHA
        .iter()
        .collect::<Vec<_>>(),
    [Script::Osage]
);
assert_eq!(
    swe.get_script_extensions_val('🥳') // U+1F973 FACE WITH PARTY HORN AND PARTY HAT
        .iter()
        .collect::<Vec<_>>(),
    [Script::Common]
);
assert_eq!(
    swe.get_script_extensions_val('\u{200D}') // ZERO WIDTH JOINER
        .iter()
        .collect::<Vec<_>>(),
    [Script::Inherited]
);
assert_eq!(
    swe.get_script_extensions_val('௫') // U+0BEB TAMIL DIGIT FIVE
        .iter()
        .collect::<Vec<_>>(),
    [Script::Tamil, Script::Grantha]
);
```

```rust
fn get_script_extensions_val(self: Self, ch: char) -> ScriptExtensionsSet<'a>
```



## icu_properties::script::ScriptWithExtensionsBorrowed::get_script_val

*Function*

Returns the `Script` property value for this code point.

# Examples

```
use icu::properties::script::ScriptWithExtensions;
use icu::properties::props::Script;

let swe = ScriptWithExtensions::new();

// U+0640 ARABIC TATWEEL
assert_eq!(swe.get_script_val('ـ'), Script::Common); // main Script value
assert_ne!(swe.get_script_val('ـ'), Script::Arabic);
assert_ne!(swe.get_script_val('ـ'), Script::Syriac);
assert_ne!(swe.get_script_val('ـ'), Script::Thaana);

// U+0650 ARABIC KASRA
assert_eq!(swe.get_script_val('\u{0650}'), Script::Inherited); // main Script value
assert_ne!(swe.get_script_val('\u{0650}'), Script::Arabic);
assert_ne!(swe.get_script_val('\u{0650}'), Script::Syriac);
assert_ne!(swe.get_script_val('\u{0650}'), Script::Thaana);

// U+0660 ARABIC-INDIC DIGIT ZERO
assert_ne!(swe.get_script_val('٠'), Script::Common);
assert_eq!(swe.get_script_val('٠'), Script::Arabic); // main Script value
assert_ne!(swe.get_script_val('٠'), Script::Syriac);
assert_ne!(swe.get_script_val('٠'), Script::Thaana);

// U+FDF2 ARABIC LIGATURE ALLAH ISOLATED FORM
assert_ne!(swe.get_script_val('ﷲ'), Script::Common);
assert_eq!(swe.get_script_val('ﷲ'), Script::Arabic); // main Script value
assert_ne!(swe.get_script_val('ﷲ'), Script::Syriac);
assert_ne!(swe.get_script_val('ﷲ'), Script::Thaana);
```

```rust
fn get_script_val(self: Self, ch: char) -> Script
```



## icu_properties::script::ScriptWithExtensionsBorrowed::has_script

*Function*

Returns whether `script` is contained in the `Script_Extensions`
property value if the `code_point` has `Script_Extensions`, otherwise
if the code point does not have `Script_Extensions` then returns
whether the Script property value matches.

Some characters are commonly used in multiple scripts. For more information,
see UAX #24: <https://www.unicode.org/reports/tr24/>.

# Examples

```
use icu::properties::script::ScriptWithExtensions;
use icu::properties::props::Script;

let swe = ScriptWithExtensions::new();

// U+0650 ARABIC KASRA
assert!(!swe.has_script('\u{0650}', Script::Inherited)); // main Script value
assert!(swe.has_script('\u{0650}', Script::Arabic));
assert!(swe.has_script('\u{0650}', Script::Syriac));
assert!(!swe.has_script('\u{0650}', Script::Thaana));

// U+0660 ARABIC-INDIC DIGIT ZERO
assert!(!swe.has_script('٠', Script::Common)); // main Script value
assert!(swe.has_script('٠', Script::Arabic));
assert!(!swe.has_script('٠', Script::Syriac));
assert!(swe.has_script('٠', Script::Thaana));

// U+FDF2 ARABIC LIGATURE ALLAH ISOLATED FORM
assert!(!swe.has_script('ﷲ', Script::Common));
assert!(swe.has_script('ﷲ', Script::Arabic)); // main Script value
assert!(!swe.has_script('ﷲ', Script::Syriac));
assert!(swe.has_script('ﷲ', Script::Thaana));
```

```rust
fn has_script(self: Self, ch: char, script: Script) -> bool
```



