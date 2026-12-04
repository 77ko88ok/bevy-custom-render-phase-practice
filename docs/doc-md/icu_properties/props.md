**icu_properties > props**

# Module: props

## Contents

**Structs**

- [`Alnum`](#alnum) - Characters with the `Alphabetic` or `Decimal_Number` property.
- [`Alphabetic`](#alphabetic) - Alphabetic characters.
- [`AsciiHexDigit`](#asciihexdigit) - ASCII characters commonly used for the representation of hexadecimal numbers.
- [`BasicEmoji`](#basicemoji) - Characters and character sequences intended for general-purpose, independent, direct input.
- [`BidiClass`](#bidiclass) - Enumerated property `Bidi_Class`
- [`BidiControl`](#bidicontrol) - Format control characters which have specific functions in the Unicode Bidirectional
- [`BidiMirrored`](#bidimirrored) - Characters that are mirrored in bidirectional text.
- [`Blank`](#blank) - Horizontal whitespace characters
- [`Block`](#block) - Enumerated property `Block`.
- [`CanonicalCombiningClass`](#canonicalcombiningclass) - Property `Canonical_Combining_Class`.
- [`CaseIgnorable`](#caseignorable) - Characters which are ignored for casing purposes.
- [`CaseSensitive`](#casesensitive) - Characters that are either the source of a case mapping or in the target of a case
- [`Cased`](#cased) - Uppercase, lowercase, and titlecase characters.
- [`ChangesWhenCasefolded`](#changeswhencasefolded) - Characters whose normalized forms are not stable under case folding.
- [`ChangesWhenCasemapped`](#changeswhencasemapped) - Characters which may change when they undergo case mapping.
- [`ChangesWhenLowercased`](#changeswhenlowercased) - Characters whose normalized forms are not stable under a `toLowercase` mapping.
- [`ChangesWhenNfkcCasefolded`](#changeswhennfkccasefolded) - Characters which are not identical to their `NFKC_Casefold` mapping.
- [`ChangesWhenTitlecased`](#changeswhentitlecased) - Characters whose normalized forms are not stable under a `toTitlecase` mapping.
- [`ChangesWhenUppercased`](#changeswhenuppercased) - Characters whose normalized forms are not stable under a `toUppercase` mapping.
- [`Dash`](#dash) - Punctuation characters explicitly called out as dashes in the Unicode Standard, plus
- [`DefaultIgnorableCodePoint`](#defaultignorablecodepoint) - For programmatic determination of default ignorable code points.
- [`Deprecated`](#deprecated) - Deprecated characters.
- [`Diacritic`](#diacritic) - Characters that linguistically modify the meaning of another character to which they apply.
- [`EastAsianWidth`](#eastasianwidth) - Enumerated property `East_Asian_Width`.
- [`Emoji`](#emoji) - Characters that are emoji.
- [`EmojiComponent`](#emojicomponent) - Characters used in emoji sequences that normally do not appear on emoji keyboards as
- [`EmojiModifier`](#emojimodifier) - Characters that are emoji modifiers.
- [`EmojiModifierBase`](#emojimodifierbase) - Characters that can serve as a base for emoji modifiers.
- [`EmojiPresentation`](#emojipresentation) - Characters that have emoji presentation by default.
- [`ExtendedPictographic`](#extendedpictographic) - Pictographic symbols, as well as reserved ranges in blocks largely associated with
- [`Extender`](#extender) - Characters whose principal function is to extend the value of a preceding alphabetic
- [`FullCompositionExclusion`](#fullcompositionexclusion) - Characters that are excluded from composition.
- [`GeneralCategoryGroup`](#generalcategorygroup) - Groupings of multiple `General_Category` property values.
- [`GeneralCategoryOutOfBoundsError`](#generalcategoryoutofboundserror) - Error value for `impl TryFrom<u8> for GeneralCategory`.
- [`Graph`](#graph) - Invisible characters.
- [`GraphemeBase`](#graphemebase) - Property used together with the definition of Standard Korean Syllable Block to define
- [`GraphemeClusterBreak`](#graphemeclusterbreak) - Enumerated property `Grapheme_Cluster_Break`.
- [`GraphemeExtend`](#graphemeextend) - Property used to define "Grapheme extender".
- [`GraphemeLink`](#graphemelink) - Deprecated property.
- [`HangulSyllableType`](#hangulsyllabletype) - Enumerated property `Hangul_Syllable_Type`
- [`HexDigit`](#hexdigit) - Characters commonly used for the representation of hexadecimal numbers, plus their
- [`Hyphen`](#hyphen) - Deprecated property.
- [`IdCompatMathContinue`](#idcompatmathcontinue) - `ID_Compat_Math_Continue` Property
- [`IdCompatMathStart`](#idcompatmathstart) - `ID_Compat_Math_Start` Property
- [`IdContinue`](#idcontinue) - Characters that can come after the first character in an identifier.
- [`IdStart`](#idstart) - Characters that can begin an identifier.
- [`Ideographic`](#ideographic) - Characters considered to be CJKV (Chinese, Japanese, Korean, and Vietnamese)
- [`IdsBinaryOperator`](#idsbinaryoperator) - Characters used in Ideographic Description Sequences.
- [`IdsTrinaryOperator`](#idstrinaryoperator) - Characters used in Ideographic Description Sequences.
- [`IdsUnaryOperator`](#idsunaryoperator) - `IDS_Unary_Operator` Property
- [`IndicConjunctBreak`](#indicconjunctbreak) - Property `Indic_Conjunct_Break`.
- [`IndicSyllabicCategory`](#indicsyllabiccategory) - Property `Indic_Syllabic_Category`.
- [`JoinControl`](#joincontrol) - Format control characters which have specific functions for control of cursive joining
- [`JoiningGroup`](#joininggroup) - Enumerated property `Joining_Group`.
- [`JoiningType`](#joiningtype) - Enumerated property `Joining_Type`.
- [`LineBreak`](#linebreak) - Enumerated property `Line_Break`.
- [`LogicalOrderException`](#logicalorderexception) - A small number of spacing vowel letters occurring in certain Southeast Asian scripts such as Thai and Lao.
- [`Lowercase`](#lowercase) - Lowercase characters.
- [`Math`](#math) - Characters used in mathematical notation.
- [`ModifierCombiningMark`](#modifiercombiningmark) - `Modifier_Combining_Mark` Property
- [`NfcInert`](#nfcinert) - Characters that are inert under NFC, i.e., they do not interact with adjacent characters.
- [`NfdInert`](#nfdinert) - Characters that are inert under NFD, i.e., they do not interact with adjacent characters.
- [`NfkcInert`](#nfkcinert) - Characters that are inert under NFKC, i.e., they do not interact with adjacent characters.
- [`NfkdInert`](#nfkdinert) - Characters that are inert under NFKD, i.e., they do not interact with adjacent characters.
- [`NoncharacterCodePoint`](#noncharactercodepoint) - Code points permanently reserved for internal use.
- [`NumericType`](#numerictype) - Enumerated property `Numeric_Type`.
- [`PatternSyntax`](#patternsyntax) - Characters used as syntax in patterns (such as regular expressions).
- [`PatternWhiteSpace`](#patternwhitespace) - Characters used as whitespace in patterns (such as regular expressions).
- [`PrependedConcatenationMark`](#prependedconcatenationmark) - A small class of visible format controls, which precede and then span a sequence of
- [`Print`](#print) - Printable characters (visible characters and whitespace).
- [`QuotationMark`](#quotationmark) - Punctuation characters that function as quotation marks.
- [`Radical`](#radical) - Characters used in the definition of Ideographic Description Sequences.
- [`RegionalIndicator`](#regionalindicator) - Regional indicator characters, `U+1F1E6..U+1F1FF`.
- [`Script`](#script) - Enumerated property Script.
- [`SegmentStarter`](#segmentstarter) - Characters that are starters in terms of Unicode normalization and combining character
- [`SentenceBreak`](#sentencebreak) - Enumerated property `Sentence_Break`.
- [`SentenceTerminal`](#sentenceterminal) - Punctuation characters that generally mark the end of sentences.
- [`SoftDotted`](#softdotted) - Characters with a "soft dot", like i or j.
- [`TerminalPunctuation`](#terminalpunctuation) - Punctuation characters that generally mark the end of textual units.
- [`UnifiedIdeograph`](#unifiedideograph) - A property which specifies the exact set of Unified CJK Ideographs in the standard.
- [`Uppercase`](#uppercase) - Uppercase characters.
- [`VariationSelector`](#variationselector) - Characters that are Variation Selectors.
- [`VerticalOrientation`](#verticalorientation) - Property `Vertical_Orientation`
- [`WhiteSpace`](#whitespace) - Spaces, separator characters and other control characters which should be treated by
- [`WordBreak`](#wordbreak) - Enumerated property `Word_Break`.
- [`Xdigit`](#xdigit) - Hexadecimal digits
- [`XidContinue`](#xidcontinue) - Characters that can come after the first character in an identifier.
- [`XidStart`](#xidstart) - Characters that can begin an identifier.

---

## icu_properties::props::Alnum

*Struct*

Characters with the `Alphabetic` or `Decimal_Number` property.

This is defined for POSIX compatibility.

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::Alphabetic

*Struct*

Alphabetic characters.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::Alphabetic;

let alphabetic = CodePointSetData::new::<Alphabetic>();

assert!(!alphabetic.contains('3'));
assert!(!alphabetic.contains('੩'));  // U+0A69 GURMUKHI DIGIT THREE
assert!(alphabetic.contains('A'));
assert!(alphabetic.contains('Ä'));  // U+00C4 LATIN CAPITAL LETTER A WITH DIAERESIS
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::AsciiHexDigit

*Struct*

ASCII characters commonly used for the representation of hexadecimal numbers.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::AsciiHexDigit;

let ascii_hex_digit = CodePointSetData::new::<AsciiHexDigit>();

assert!(ascii_hex_digit.contains('3'));
assert!(!ascii_hex_digit.contains('੩'));  // U+0A69 GURMUKHI DIGIT THREE
assert!(ascii_hex_digit.contains('A'));
assert!(!ascii_hex_digit.contains('Ä'));  // U+00C4 LATIN CAPITAL LETTER A WITH DIAERESIS
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::BasicEmoji

*Struct*

Characters and character sequences intended for general-purpose, independent, direct input.

See [`Unicode Technical Standard #51`](https://unicode.org/reports/tr51/) for more
details.

# Example

```
use icu::properties::EmojiSetData;
use icu::properties::props::BasicEmoji;

let basic_emoji = EmojiSetData::new::<BasicEmoji>();

assert!(!basic_emoji.contains('\u{0020}'));
assert!(!basic_emoji.contains('\n'));
assert!(basic_emoji.contains('🦃')); // U+1F983 TURKEY
assert!(basic_emoji.contains_str("\u{1F983}"));
assert!(basic_emoji.contains_str("\u{1F6E4}\u{FE0F}")); // railway track
assert!(!basic_emoji.contains_str("\u{0033}\u{FE0F}\u{20E3}"));  // Emoji_Keycap_Sequence, keycap 3
```

**Unit Struct**

**Traits:** EmojiSet

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::BidiClass

*Struct*

Enumerated property `Bidi_Class`

These are the categories required by the Unicode Bidirectional Algorithm.
For the property values, see [Bidirectional Class Values](https://unicode.org/reports/tr44/#Bidi_Class_Values).
For more information, see [Unicode Standard Annex #9](https://unicode.org/reports/tr41/tr41-28.html#UAX9).

# Example

```
use icu::properties::{CodePointMapData, props::BidiClass};

assert_eq!(
    CodePointMapData::<BidiClass>::new().get('y'),
    BidiClass::LeftToRight
); // U+0079
assert_eq!(
    CodePointMapData::<BidiClass>::new().get('ع'),
    BidiClass::ArabicLetter
); // U+0639
```

**Tuple Struct**: `()`

**Methods:**

- `fn to_icu4c_value(self: Self) -> u8` - Returns an ICU4C `UBidiClass` value.
- `fn from_icu4c_value(value: u8) -> Self` - Constructor from an ICU4C `UBidiClass` value.

**Traits:** NamedEnumeratedProperty, Eq, EnumeratedProperty, ParseableEnumeratedProperty, Copy

**Trait Implementations:**

- **TrieValue**
  - `fn try_from_u32(i: u32) -> Result<Self, <Self as >::TryFromU32Error>`
  - `fn to_u32(self: Self) -> u32`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`



## icu_properties::props::BidiControl

*Struct*

Format control characters which have specific functions in the Unicode Bidirectional
Algorithm.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::BidiControl;

let bidi_control = CodePointSetData::new::<BidiControl>();

assert!(bidi_control.contains('\u{200F}'));  // RIGHT-TO-LEFT MARK
assert!(!bidi_control.contains('ش'));  // U+0634 ARABIC LETTER SHEEN
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::BidiMirrored

*Struct*

Characters that are mirrored in bidirectional text.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::BidiMirrored;

let bidi_mirrored = CodePointSetData::new::<BidiMirrored>();

assert!(bidi_mirrored.contains('['));
assert!(bidi_mirrored.contains(']'));
assert!(bidi_mirrored.contains('∑'));  // U+2211 N-ARY SUMMATION
assert!(!bidi_mirrored.contains('ཉ'));  // U+0F49 TIBETAN LETTER NYA
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::Blank

*Struct*

Horizontal whitespace characters

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::Block

*Struct*

Enumerated property `Block`.

See Section 3.4, D10B in The Unicode Standard.

# Example

```
use icu::properties::{CodePointMapData, props::Block};

assert_eq!(
    CodePointMapData::<Block>::new().get('α'),
    Block::GreekAndCoptic,
);
assert_eq!(CodePointMapData::<Block>::new().get('a'), Block::BasicLatin,);
```

**Tuple Struct**: `()`

**Methods:**


**Traits:** NamedEnumeratedProperty, ParseableEnumeratedProperty, EnumeratedProperty, Eq, Copy

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **TrieValue**
  - `fn try_from_u32(i: u32) -> Result<Self, <Self as >::TryFromU32Error>`
  - `fn to_u32(self: Self) -> u32`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`



## icu_properties::props::CanonicalCombiningClass

*Struct*

Property `Canonical_Combining_Class`.
See UAX #15:
<https://www.unicode.org/reports/tr15/>.

**Note:** See `icu::normalizer::properties::CanonicalCombiningClassMap` for the preferred API
to look up the `Canonical_Combining_Class` property by scalar value.

# Example

```
use icu::properties::{CodePointMapData, props::CanonicalCombiningClass};

assert_eq!(
    CodePointMapData::<CanonicalCombiningClass>::new().get('a'),
    CanonicalCombiningClass::NotReordered
); // U+0061: LATIN SMALL LETTER A
assert_eq!(
    CodePointMapData::<CanonicalCombiningClass>::new().get('\u{0301}'),
    CanonicalCombiningClass::Above
); // U+0301: COMBINING ACUTE ACCENT
```

**Tuple Struct**: `(u8)`

**Methods:**

- `fn to_icu4c_value(self: Self) -> u8` - Returns an ICU4C `UCanonicalCombiningClass` value.
- `fn from_icu4c_value(value: u8) -> Self` - Constructor from an ICU4C `UCanonicalCombiningClass` value.

**Traits:** ParseableEnumeratedProperty, Eq, Copy, EnumeratedProperty

**Trait Implementations:**

- **TrieValue**
  - `fn try_from_u32(i: u32) -> Result<Self, <Self as >::TryFromU32Error>`
  - `fn to_u32(self: Self) -> u32`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## icu_properties::props::CaseIgnorable

*Struct*

Characters which are ignored for casing purposes.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::CaseIgnorable;

let case_ignorable = CodePointSetData::new::<CaseIgnorable>();

assert!(case_ignorable.contains(':'));
assert!(!case_ignorable.contains('λ'));  // U+03BB GREEK SMALL LETTER LAMBDA
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::CaseSensitive

*Struct*

Characters that are either the source of a case mapping or in the target of a case
mapping.

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::Cased

*Struct*

Uppercase, lowercase, and titlecase characters.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::Cased;

let cased = CodePointSetData::new::<Cased>();

assert!(cased.contains('Ꙡ'));  // U+A660 CYRILLIC CAPITAL LETTER REVERSED TSE
assert!(!cased.contains('ދ'));  // U+078B THAANA LETTER DHAALU
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::ChangesWhenCasefolded

*Struct*

Characters whose normalized forms are not stable under case folding.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::ChangesWhenCasefolded;

let changes_when_casefolded = CodePointSetData::new::<ChangesWhenCasefolded>();

assert!(changes_when_casefolded.contains('ß'));  // U+00DF LATIN SMALL LETTER SHARP S
assert!(!changes_when_casefolded.contains('ᜉ'));  // U+1709 TAGALOG LETTER PA
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::ChangesWhenCasemapped

*Struct*

Characters which may change when they undergo case mapping.

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::ChangesWhenLowercased

*Struct*

Characters whose normalized forms are not stable under a `toLowercase` mapping.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::ChangesWhenLowercased;

let changes_when_lowercased = CodePointSetData::new::<ChangesWhenLowercased>();

assert!(changes_when_lowercased.contains('Ⴔ'));  // U+10B4 GEORGIAN CAPITAL LETTER PHAR
assert!(!changes_when_lowercased.contains('ფ'));  // U+10E4 GEORGIAN LETTER PHAR
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::ChangesWhenNfkcCasefolded

*Struct*

Characters which are not identical to their `NFKC_Casefold` mapping.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::ChangesWhenNfkcCasefolded;

let changes_when_nfkc_casefolded = CodePointSetData::new::<ChangesWhenNfkcCasefolded>();

assert!(changes_when_nfkc_casefolded.contains('🄵'));  // U+1F135 SQUARED LATIN CAPITAL LETTER F
assert!(!changes_when_nfkc_casefolded.contains('f'));
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::ChangesWhenTitlecased

*Struct*

Characters whose normalized forms are not stable under a `toTitlecase` mapping.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::ChangesWhenTitlecased;

let changes_when_titlecased = CodePointSetData::new::<ChangesWhenTitlecased>();

assert!(changes_when_titlecased.contains('æ'));  // U+00E6 LATIN SMALL LETTER AE
assert!(!changes_when_titlecased.contains('Æ'));  // U+00E6 LATIN CAPITAL LETTER AE
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::ChangesWhenUppercased

*Struct*

Characters whose normalized forms are not stable under a `toUppercase` mapping.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::ChangesWhenUppercased;

let changes_when_uppercased = CodePointSetData::new::<ChangesWhenUppercased>();

assert!(changes_when_uppercased.contains('ւ'));  // U+0582 ARMENIAN SMALL LETTER YIWN
assert!(!changes_when_uppercased.contains('Ւ'));  // U+0552 ARMENIAN CAPITAL LETTER YIWN
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::Dash

*Struct*

Punctuation characters explicitly called out as dashes in the Unicode Standard, plus
their compatibility equivalents.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::Dash;

let dash = CodePointSetData::new::<Dash>();

assert!(dash.contains('⸺'));  // U+2E3A TWO-EM DASH
assert!(dash.contains('-'));  // U+002D
assert!(!dash.contains('='));  // U+003D
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::DefaultIgnorableCodePoint

*Struct*

For programmatic determination of default ignorable code points.

New characters that
should be ignored in rendering (unless explicitly supported) will be assigned in these
ranges, permitting programs to correctly handle the default rendering of such
characters when not otherwise supported.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::DefaultIgnorableCodePoint;

let default_ignorable_code_point = CodePointSetData::new::<DefaultIgnorableCodePoint>();

assert!(default_ignorable_code_point.contains('\u{180B}'));  // MONGOLIAN FREE VARIATION SELECTOR ONE
assert!(!default_ignorable_code_point.contains('E'));
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::Deprecated

*Struct*

Deprecated characters.

No characters will ever be removed from the standard, but the
usage of deprecated characters is strongly discouraged.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::Deprecated;

let deprecated = CodePointSetData::new::<Deprecated>();

assert!(deprecated.contains('ឣ'));  // U+17A3 KHMER INDEPENDENT VOWEL QAQ
assert!(!deprecated.contains('A'));
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::Diacritic

*Struct*

Characters that linguistically modify the meaning of another character to which they apply.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::Diacritic;

let diacritic = CodePointSetData::new::<Diacritic>();

assert!(diacritic.contains('\u{05B3}'));  // HEBREW POINT HATAF QAMATS
assert!(!diacritic.contains('א'));  // U+05D0 HEBREW LETTER ALEF
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::EastAsianWidth

*Struct*

Enumerated property `East_Asian_Width`.

See "Definition" in UAX #11 for the summary of each property value:
<https://www.unicode.org/reports/tr11/#Definitions>

# Example

```
use icu::properties::{CodePointMapData, props::EastAsianWidth};

assert_eq!(
    CodePointMapData::<EastAsianWidth>::new().get('ｱ'),
    EastAsianWidth::Halfwidth
); // U+FF71: Halfwidth Katakana Letter A
assert_eq!(
    CodePointMapData::<EastAsianWidth>::new().get('ア'),
    EastAsianWidth::Wide
); //U+30A2: Katakana Letter A
```

**Tuple Struct**: `()`

**Methods:**

- `fn to_icu4c_value(self: Self) -> u8` - Returns an ICU4C `UEastAsianWidth` value.
- `fn from_icu4c_value(value: u8) -> Self` - Constructor from an ICU4C `UEastAsianWidth` value.

**Traits:** EnumeratedProperty, NamedEnumeratedProperty, ParseableEnumeratedProperty, Eq, Copy

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **TrieValue**
  - `fn try_from_u32(i: u32) -> Result<Self, <Self as >::TryFromU32Error>`
  - `fn to_u32(self: Self) -> u32`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`



## icu_properties::props::Emoji

*Struct*

Characters that are emoji.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::Emoji;

let emoji = CodePointSetData::new::<Emoji>();

assert!(emoji.contains('🔥'));  // U+1F525 FIRE
assert!(!emoji.contains('V'));
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::EmojiComponent

*Struct*

Characters used in emoji sequences that normally do not appear on emoji keyboards as
separate choices, such as base characters for emoji keycaps.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::EmojiComponent;

let emoji_component = CodePointSetData::new::<EmojiComponent>();

assert!(emoji_component.contains('🇹'));  // U+1F1F9 REGIONAL INDICATOR SYMBOL LETTER T
assert!(emoji_component.contains('\u{20E3}'));  // COMBINING ENCLOSING KEYCAP
assert!(emoji_component.contains('7'));
assert!(!emoji_component.contains('T'));
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::EmojiModifier

*Struct*

Characters that are emoji modifiers.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::EmojiModifier;

let emoji_modifier = CodePointSetData::new::<EmojiModifier>();

assert!(emoji_modifier.contains('\u{1F3FD}'));  // EMOJI MODIFIER FITZPATRICK TYPE-4
assert!(!emoji_modifier.contains('\u{200C}'));  // ZERO WIDTH NON-JOINER
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::EmojiModifierBase

*Struct*

Characters that can serve as a base for emoji modifiers.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::EmojiModifierBase;

let emoji_modifier_base = CodePointSetData::new::<EmojiModifierBase>();

assert!(emoji_modifier_base.contains('✊'));  // U+270A RAISED FIST
assert!(!emoji_modifier_base.contains('⛰'));  // U+26F0 MOUNTAIN
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::EmojiPresentation

*Struct*

Characters that have emoji presentation by default.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::EmojiPresentation;

let emoji_presentation = CodePointSetData::new::<EmojiPresentation>();

assert!(emoji_presentation.contains('🦬')); // U+1F9AC BISON
assert!(!emoji_presentation.contains('♻'));  // U+267B BLACK UNIVERSAL RECYCLING SYMBOL
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::ExtendedPictographic

*Struct*

Pictographic symbols, as well as reserved ranges in blocks largely associated with
emoji characters

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::ExtendedPictographic;

let extended_pictographic = CodePointSetData::new::<ExtendedPictographic>();

assert!(extended_pictographic.contains('🥳')); // U+1F973 FACE WITH PARTY HORN AND PARTY HAT
assert!(!extended_pictographic.contains('🇪'));  // U+1F1EA REGIONAL INDICATOR SYMBOL LETTER E
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::Extender

*Struct*

Characters whose principal function is to extend the value of a preceding alphabetic
character or to extend the shape of adjacent characters.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::Extender;

let extender = CodePointSetData::new::<Extender>();

assert!(extender.contains('ヾ'));  // U+30FE KATAKANA VOICED ITERATION MARK
assert!(extender.contains('ー'));  // U+30FC KATAKANA-HIRAGANA PROLONGED SOUND MARK
assert!(!extender.contains('・'));  // U+30FB KATAKANA MIDDLE DOT
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::FullCompositionExclusion

*Struct*

Characters that are excluded from composition.

See <https://unicode.org/Public/UNIDATA/CompositionExclusions.txt>

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::GeneralCategoryGroup

*Struct*

Groupings of multiple `General_Category` property values.

Instances of `GeneralCategoryGroup` represent the defined multi-category
values that are useful for users in certain contexts, such as regex. In
other words, unlike [`GeneralCategory`], this supports groups of general
categories: for example, `Letter` /// is the union of `UppercaseLetter`,
`LowercaseLetter`, etc.

See <https://www.unicode.org/reports/tr44/> .

The discriminants correspond to the `U_GC_XX_MASK` constants in ICU4C.
Unlike [`GeneralCategory`], this supports groups of general categories: for example, `Letter`
is the union of `UppercaseLetter`, `LowercaseLetter`, etc.

See `UCharCategory` and `U_GET_GC_MASK` in ICU4C.

**Tuple Struct**: `()`

**Methods:**

- `fn contains(self: Self, val: GeneralCategory) -> bool` - Return whether the code point belongs in the provided multi-value category.
- `fn complement(self: Self) -> Self` - Produce a `GeneralCategoryGroup` that is the inverse of this one
- `fn all() -> Self` - Return the group representing all `GeneralCategory` values
- `fn empty() -> Self` - Return the empty group
- `fn union(self: Self, other: Self) -> Self` - Take the union of two groups
- `fn intersection(self: Self, other: Self) -> Self` - Take the intersection of two groups

**Traits:** ParseableEnumeratedProperty, Eq, Copy

**Trait Implementations:**

- **From**
  - `fn from(subcategory: GeneralCategory) -> Self`
- **TrieValue**
  - `fn try_from_u32(i: u32) -> Result<Self, <Self as >::TryFromU32Error>`
  - `fn to_u32(self: Self) -> u32`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(mask: u32) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(ule: <Self as >::ULE) -> Self`



## icu_properties::props::GeneralCategoryOutOfBoundsError

*Struct*

Error value for `impl TryFrom<u8> for GeneralCategory`.

**Unit Struct**

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::Graph

*Struct*

Invisible characters.

This is defined for POSIX compatibility.

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::GraphemeBase

*Struct*

Property used together with the definition of Standard Korean Syllable Block to define
"Grapheme base".

See D58 in Chapter 3, Conformance in the Unicode Standard.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::GraphemeBase;

let grapheme_base = CodePointSetData::new::<GraphemeBase>();

assert!(grapheme_base.contains('ക'));  // U+0D15 MALAYALAM LETTER KA
assert!(grapheme_base.contains('\u{0D3F}'));  // U+0D3F MALAYALAM VOWEL SIGN I
assert!(!grapheme_base.contains('\u{0D3E}'));  // U+0D3E MALAYALAM VOWEL SIGN AA
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::GraphemeClusterBreak

*Struct*

Enumerated property `Grapheme_Cluster_Break`.

See "Default Grapheme Cluster Boundary Specification" in UAX #29 for the
summary of each property value:
<https://www.unicode.org/reports/tr29/#Default_Grapheme_Cluster_Table>

**Note:** Use `icu::segmenter` for an all-in-one break iterator implementation.

# Example

```
use icu::properties::{CodePointMapData, props::GraphemeClusterBreak};

assert_eq!(
    CodePointMapData::<GraphemeClusterBreak>::new().get('🇦'),
    GraphemeClusterBreak::RegionalIndicator
); // U+1F1E6: Regional Indicator Symbol Letter A
assert_eq!(
    CodePointMapData::<GraphemeClusterBreak>::new().get('ำ'),
    GraphemeClusterBreak::SpacingMark
); //U+0E33: Thai Character Sara Am
```

**Tuple Struct**: `()`

**Methods:**

- `fn to_icu4c_value(self: Self) -> u8` - Returns an ICU4C `UGraphemeClusterBreak` value.
- `fn from_icu4c_value(value: u8) -> Self` - Constructor from an ICU4C `UGraphemeClusterBreak` value.

**Traits:** ParseableEnumeratedProperty, Eq, Copy, EnumeratedProperty, NamedEnumeratedProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **TrieValue**
  - `fn try_from_u32(i: u32) -> Result<Self, <Self as >::TryFromU32Error>`
  - `fn to_u32(self: Self) -> u32`



## icu_properties::props::GraphemeExtend

*Struct*

Property used to define "Grapheme extender".

See D59 in Chapter 3, Conformance in the
Unicode Standard.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::GraphemeExtend;

let grapheme_extend = CodePointSetData::new::<GraphemeExtend>();

assert!(!grapheme_extend.contains('ക'));  // U+0D15 MALAYALAM LETTER KA
assert!(!grapheme_extend.contains('\u{0D3F}'));  // U+0D3F MALAYALAM VOWEL SIGN I
assert!(grapheme_extend.contains('\u{0D3E}'));  // U+0D3E MALAYALAM VOWEL SIGN AA
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::GraphemeLink

*Struct*

Deprecated property.

Formerly proposed for programmatic determination of grapheme
cluster boundaries.

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::HangulSyllableType

*Struct*

Enumerated property `Hangul_Syllable_Type`

The Unicode standard provides both precomposed Hangul syllables and conjoining Jamo to compose
arbitrary Hangul syllables. This property provides that ontology of Hangul code points.

For more information, see the [Unicode Korean FAQ](https://www.unicode.org/faq/korean.html).

# Example

```
use icu::properties::{CodePointMapData, props::HangulSyllableType};

assert_eq!(
    CodePointMapData::<HangulSyllableType>::new().get('ᄀ'),
    HangulSyllableType::LeadingJamo
); // U+1100
assert_eq!(
    CodePointMapData::<HangulSyllableType>::new().get('가'),
    HangulSyllableType::LVSyllable
); // U+AC00
```

**Tuple Struct**: `()`

**Methods:**

- `fn to_icu4c_value(self: Self) -> u8` - Returns an ICU4C `UHangulSyllableType` value.
- `fn from_icu4c_value(value: u8) -> Self` - Constructor from an ICU4C `UHangulSyllableType` value.

**Traits:** ParseableEnumeratedProperty, Eq, Copy, EnumeratedProperty, NamedEnumeratedProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **TrieValue**
  - `fn try_from_u32(i: u32) -> Result<Self, <Self as >::TryFromU32Error>`
  - `fn to_u32(self: Self) -> u32`



## icu_properties::props::HexDigit

*Struct*

Characters commonly used for the representation of hexadecimal numbers, plus their
compatibility equivalents.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::HexDigit;

let hex_digit = CodePointSetData::new::<HexDigit>();

assert!(hex_digit.contains('0'));
assert!(!hex_digit.contains('੩'));  // U+0A69 GURMUKHI DIGIT THREE
assert!(hex_digit.contains('f'));
assert!(hex_digit.contains('ｆ'));  // U+FF46 FULLWIDTH LATIN SMALL LETTER F
assert!(hex_digit.contains('Ｆ'));  // U+FF26 FULLWIDTH LATIN CAPITAL LETTER F
assert!(!hex_digit.contains('Ä'));  // U+00C4 LATIN CAPITAL LETTER A WITH DIAERESIS
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::Hyphen

*Struct*

Deprecated property.

Dashes which are used to mark connections between pieces of
words, plus the Katakana middle dot.

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::IdCompatMathContinue

*Struct*

`ID_Compat_Math_Continue` Property

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::IdCompatMathStart

*Struct*

`ID_Compat_Math_Start` Property

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::IdContinue

*Struct*

Characters that can come after the first character in an identifier.

If using NFKC to
fold differences between characters, use [`XidContinue`] instead.  See
[`Unicode Standard Annex #31`](https://www.unicode.org/reports/tr31/tr31-35.html) for
more details.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::IdContinue;

let id_continue = CodePointSetData::new::<IdContinue>();

assert!(id_continue.contains('x'));
assert!(id_continue.contains('1'));
assert!(id_continue.contains('_'));
assert!(id_continue.contains('ߝ'));  // U+07DD NKO LETTER FA
assert!(!id_continue.contains('ⓧ'));  // U+24E7 CIRCLED LATIN SMALL LETTER X
assert!(id_continue.contains('\u{FC5E}'));  // ARABIC LIGATURE SHADDA WITH DAMMATAN ISOLATED FORM
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::IdStart

*Struct*

Characters that can begin an identifier.

If using NFKC to fold differences between
characters, use [`XidStart`] instead.  See [`Unicode Standard Annex
#31`](https://www.unicode.org/reports/tr31/tr31-35.html) for more details.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::IdStart;

let id_start = CodePointSetData::new::<IdStart>();

assert!(id_start.contains('x'));
assert!(!id_start.contains('1'));
assert!(!id_start.contains('_'));
assert!(id_start.contains('ߝ'));  // U+07DD NKO LETTER FA
assert!(!id_start.contains('ⓧ'));  // U+24E7 CIRCLED LATIN SMALL LETTER X
assert!(id_start.contains('\u{FC5E}'));  // ARABIC LIGATURE SHADDA WITH DAMMATAN ISOLATED FORM
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::Ideographic

*Struct*

Characters considered to be CJKV (Chinese, Japanese, Korean, and Vietnamese)
ideographs, or related siniform ideographs

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::Ideographic;

let ideographic = CodePointSetData::new::<Ideographic>();

assert!(ideographic.contains('川'));  // U+5DDD CJK UNIFIED IDEOGRAPH-5DDD
assert!(!ideographic.contains('밥'));  // U+BC25 HANGUL SYLLABLE BAB
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::IdsBinaryOperator

*Struct*

Characters used in Ideographic Description Sequences.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::IdsBinaryOperator;

let ids_binary_operator = CodePointSetData::new::<IdsBinaryOperator>();

assert!(ids_binary_operator.contains('\u{2FF5}'));  // IDEOGRAPHIC DESCRIPTION CHARACTER SURROUND FROM ABOVE
assert!(!ids_binary_operator.contains('\u{3006}'));  // IDEOGRAPHIC CLOSING MARK
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::IdsTrinaryOperator

*Struct*

Characters used in Ideographic Description Sequences.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::IdsTrinaryOperator;

let ids_trinary_operator = CodePointSetData::new::<IdsTrinaryOperator>();

assert!(ids_trinary_operator.contains('\u{2FF2}'));  // IDEOGRAPHIC DESCRIPTION CHARACTER LEFT TO MIDDLE AND RIGHT
assert!(ids_trinary_operator.contains('\u{2FF3}'));  // IDEOGRAPHIC DESCRIPTION CHARACTER ABOVE TO MIDDLE AND BELOW
assert!(!ids_trinary_operator.contains('\u{2FF4}'));
assert!(!ids_trinary_operator.contains('\u{2FF5}'));  // IDEOGRAPHIC DESCRIPTION CHARACTER SURROUND FROM ABOVE
assert!(!ids_trinary_operator.contains('\u{3006}'));  // IDEOGRAPHIC CLOSING MARK
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::IdsUnaryOperator

*Struct*

`IDS_Unary_Operator` Property

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::IndicConjunctBreak

*Struct*

Property `Indic_Conjunct_Break`.
See UAX #44:
<https://www.unicode.org/reports/tr44/#Indic_Conjunct_Break>.

# Example

```
use icu::properties::{CodePointMapData, props::IndicConjunctBreak};

assert_eq!(
    CodePointMapData::<IndicConjunctBreak>::new().get('a'),
    IndicConjunctBreak::None
);
assert_eq!(
    CodePointMapData::<IndicConjunctBreak>::new().get('\u{094d}'),
    IndicConjunctBreak::Linker
);
assert_eq!(
    CodePointMapData::<IndicConjunctBreak>::new().get('\u{0915}'),
    IndicConjunctBreak::Consonant
);
assert_eq!(
    CodePointMapData::<IndicConjunctBreak>::new().get('\u{0300}'),
    IndicConjunctBreak::Extend
);
```

**Tuple Struct**: `()`

**Methods:**

- `fn to_icu4c_value(self: Self) -> u8` - Returns an ICU4C `UIndicConjunctBreak` value.
- `fn from_icu4c_value(value: u8) -> Self` - Constructor from an ICU4C `UIndicConjunctBreak` value.

**Traits:** ParseableEnumeratedProperty, Eq, NamedEnumeratedProperty, EnumeratedProperty, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **TrieValue**
  - `fn try_from_u32(i: u32) -> Result<Self, <Self as >::TryFromU32Error>`
  - `fn to_u32(self: Self) -> u32`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`



## icu_properties::props::IndicSyllabicCategory

*Struct*

Property `Indic_Syllabic_Category`.
See UAX #44:
<https://www.unicode.org/reports/tr44/#Indic_Syllabic_Category>.

# Example

```
use icu::properties::{CodePointMapData, props::IndicSyllabicCategory};

assert_eq!(
    CodePointMapData::<IndicSyllabicCategory>::new().get('a'),
    IndicSyllabicCategory::Other
);
assert_eq!(
    CodePointMapData::<IndicSyllabicCategory>::new().get('\u{0900}'),
    IndicSyllabicCategory::Bindu
); // U+0900: DEVANAGARI SIGN INVERTED CANDRABINDU
```

**Tuple Struct**: `()`

**Methods:**

- `fn to_icu4c_value(self: Self) -> u8` - Returns an ICU4C `UIndicSyllabicCategory` value.
- `fn from_icu4c_value(value: u8) -> Self` - Constructor from an ICU4C `UIndicSyllabicCategory` value.

**Traits:** Copy, ParseableEnumeratedProperty, EnumeratedProperty, NamedEnumeratedProperty, Eq

**Trait Implementations:**

- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **TrieValue**
  - `fn try_from_u32(i: u32) -> Result<Self, <Self as >::TryFromU32Error>`
  - `fn to_u32(self: Self) -> u32`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## icu_properties::props::JoinControl

*Struct*

Format control characters which have specific functions for control of cursive joining
and ligation.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::JoinControl;

let join_control = CodePointSetData::new::<JoinControl>();

assert!(join_control.contains('\u{200C}'));  // ZERO WIDTH NON-JOINER
assert!(join_control.contains('\u{200D}'));  // ZERO WIDTH JOINER
assert!(!join_control.contains('\u{200E}'));
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::JoiningGroup

*Struct*

Enumerated property `Joining_Group`.

See Section 9.2, Arabic Joining Groups in The Unicode Standard for the summary of
each property value.

```
use icu::properties::{CodePointMapData, props::JoiningGroup};

assert_eq!(
    CodePointMapData::<JoiningGroup>::new().get('ع'),
    JoiningGroup::Ain,
); // U+0639: Arabic Letter Ain
assert_eq!(
    CodePointMapData::<JoiningGroup>::new().get('ظ'),
    JoiningGroup::Tah,
); // U+0638: Arabic Letter Zah
```

**Tuple Struct**: `()`

**Methods:**

- `fn to_icu4c_value(self: Self) -> u8` - Returns an ICU4C `UJoiningType` value.
- `fn from_icu4c_value(value: u8) -> Self` - Constructor from an ICU4C `UJoiningType` value.

**Traits:** EnumeratedProperty, Eq, ParseableEnumeratedProperty, Copy, NamedEnumeratedProperty

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **TrieValue**
  - `fn try_from_u32(i: u32) -> Result<Self, <Self as >::TryFromU32Error>`
  - `fn to_u32(self: Self) -> u32`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`



## icu_properties::props::JoiningType

*Struct*

Enumerated property `Joining_Type`.

See Section 9.2, Arabic Cursive Joining in The Unicode Standard for the summary of
each property value.

# Example

```
use icu::properties::{CodePointMapData, props::JoiningType};

assert_eq!(
    CodePointMapData::<JoiningType>::new().get('ؠ'),
    JoiningType::DualJoining
); // U+0620: Arabic Letter Kashmiri Yeh
assert_eq!(
    CodePointMapData::<JoiningType>::new().get('𐫍'),
    JoiningType::LeftJoining
); // U+10ACD: Manichaean Letter Heth
```

**Tuple Struct**: `()`

**Methods:**

- `fn to_icu4c_value(self: Self) -> u8` - Returns an ICU4C `UJoiningType` value.
- `fn from_icu4c_value(value: u8) -> Self` - Constructor from an ICU4C `UJoiningType` value.

**Traits:** Eq, EnumeratedProperty, Copy, ParseableEnumeratedProperty, NamedEnumeratedProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **TrieValue**
  - `fn try_from_u32(i: u32) -> Result<Self, <Self as >::TryFromU32Error>`
  - `fn to_u32(self: Self) -> u32`



## icu_properties::props::LineBreak

*Struct*

Enumerated property `Line_Break`.

See "Line Breaking Properties" in UAX #14 for the summary of each property
value: <https://www.unicode.org/reports/tr14/#Properties>

The numeric value is compatible with `ULineBreak` in ICU4C.

**Note:** Use `icu::segmenter` for an all-in-one break iterator implementation.

# Example

```
use icu::properties::{CodePointMapData, props::LineBreak};

assert_eq!(
    CodePointMapData::<LineBreak>::new().get(')'),
    LineBreak::CloseParenthesis
); // U+0029: Right Parenthesis
assert_eq!(
    CodePointMapData::<LineBreak>::new().get('ぁ'),
    LineBreak::ConditionalJapaneseStarter
); //U+3041: Hiragana Letter Small A
```

**Tuple Struct**: `()`

**Methods:**

- `fn to_icu4c_value(self: Self) -> u8` - Returns an ICU4C `ULineBreak` value.
- `fn from_icu4c_value(value: u8) -> Self` - Constructor from an ICU4C `ULineBreak` value.

**Traits:** EnumeratedProperty, NamedEnumeratedProperty, Eq, Copy, ParseableEnumeratedProperty

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **TrieValue**
  - `fn try_from_u32(i: u32) -> Result<Self, <Self as >::TryFromU32Error>`
  - `fn to_u32(self: Self) -> u32`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`



## icu_properties::props::LogicalOrderException

*Struct*

A small number of spacing vowel letters occurring in certain Southeast Asian scripts such as Thai and Lao.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::LogicalOrderException;

let logical_order_exception = CodePointSetData::new::<LogicalOrderException>();

assert!(logical_order_exception.contains('ແ'));  // U+0EC1 LAO VOWEL SIGN EI
assert!(!logical_order_exception.contains('ະ'));  // U+0EB0 LAO VOWEL SIGN A
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::Lowercase

*Struct*

Lowercase characters.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::Lowercase;

let lowercase = CodePointSetData::new::<Lowercase>();

assert!(lowercase.contains('a'));
assert!(!lowercase.contains('A'));
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::Math

*Struct*

Characters used in mathematical notation.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::Math;

let math = CodePointSetData::new::<Math>();

assert!(math.contains('='));
assert!(math.contains('+'));
assert!(!math.contains('-'));
assert!(math.contains('−'));  // U+2212 MINUS SIGN
assert!(!math.contains('/'));
assert!(math.contains('∕'));  // U+2215 DIVISION SLASH
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::ModifierCombiningMark

*Struct*

`Modifier_Combining_Mark` Property

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::NfcInert

*Struct*

Characters that are inert under NFC, i.e., they do not interact with adjacent characters.

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::NfdInert

*Struct*

Characters that are inert under NFD, i.e., they do not interact with adjacent characters.

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::NfkcInert

*Struct*

Characters that are inert under NFKC, i.e., they do not interact with adjacent characters.

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::NfkdInert

*Struct*

Characters that are inert under NFKD, i.e., they do not interact with adjacent characters.

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::NoncharacterCodePoint

*Struct*

Code points permanently reserved for internal use.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::NoncharacterCodePoint;

let noncharacter_code_point = CodePointSetData::new::<NoncharacterCodePoint>();

assert!(noncharacter_code_point.contains('\u{FDD0}'));
assert!(noncharacter_code_point.contains('\u{FFFF}'));
assert!(!noncharacter_code_point.contains('\u{10000}'));
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::NumericType

*Struct*

Enumerated property `Numeric_Type`.

See Section 4.6, Numeric Value in The Unicode Standard for the summary of
each property value.

# Example

```
use icu::properties::{CodePointMapData, props::NumericType};

assert_eq!(
    CodePointMapData::<NumericType>::new().get('0'),
    NumericType::Decimal,
); // U+0030
assert_eq!(
    CodePointMapData::<NumericType>::new().get('½'),
    NumericType::Numeric,
); // U+00BD
```

**Tuple Struct**: `()`

**Methods:**

- `fn to_icu4c_value(self: Self) -> u8` - Returns an ICU4C `UNumericType` value.
- `fn from_icu4c_value(value: u8) -> Self` - Constructor from an ICU4C `UNumericType` value.

**Traits:** Eq, Copy, NamedEnumeratedProperty, ParseableEnumeratedProperty, EnumeratedProperty

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **TrieValue**
  - `fn try_from_u32(i: u32) -> Result<Self, <Self as >::TryFromU32Error>`
  - `fn to_u32(self: Self) -> u32`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`



## icu_properties::props::PatternSyntax

*Struct*

Characters used as syntax in patterns (such as regular expressions).

See [`Unicode
Standard Annex #31`](https://www.unicode.org/reports/tr31/tr31-35.html) for more
details.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::PatternSyntax;

let pattern_syntax = CodePointSetData::new::<PatternSyntax>();

assert!(pattern_syntax.contains('{'));
assert!(pattern_syntax.contains('⇒'));  // U+21D2 RIGHTWARDS DOUBLE ARROW
assert!(!pattern_syntax.contains('0'));
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::PatternWhiteSpace

*Struct*

Characters used as whitespace in patterns (such as regular expressions).

See
[`Unicode Standard Annex #31`](https://www.unicode.org/reports/tr31/tr31-35.html) for
more details.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::PatternWhiteSpace;

let pattern_white_space = CodePointSetData::new::<PatternWhiteSpace>();

assert!(pattern_white_space.contains(' '));
assert!(pattern_white_space.contains('\u{2029}'));  // PARAGRAPH SEPARATOR
assert!(pattern_white_space.contains('\u{000A}'));  // NEW LINE
assert!(!pattern_white_space.contains('\u{00A0}'));  // NO-BREAK SPACE
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::PrependedConcatenationMark

*Struct*

A small class of visible format controls, which precede and then span a sequence of
other characters, usually digits.

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::Print

*Struct*

Printable characters (visible characters and whitespace).

This is defined for POSIX compatibility.

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::QuotationMark

*Struct*

Punctuation characters that function as quotation marks.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::QuotationMark;

let quotation_mark = CodePointSetData::new::<QuotationMark>();

assert!(quotation_mark.contains('\''));
assert!(quotation_mark.contains('„'));  // U+201E DOUBLE LOW-9 QUOTATION MARK
assert!(!quotation_mark.contains('<'));
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::Radical

*Struct*

Characters used in the definition of Ideographic Description Sequences.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::Radical;

let radical = CodePointSetData::new::<Radical>();

assert!(radical.contains('⺆'));  // U+2E86 CJK RADICAL BOX
assert!(!radical.contains('丹'));  // U+F95E CJK COMPATIBILITY IDEOGRAPH-F95E
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::RegionalIndicator

*Struct*

Regional indicator characters, `U+1F1E6..U+1F1FF`.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::RegionalIndicator;

let regional_indicator = CodePointSetData::new::<RegionalIndicator>();

assert!(regional_indicator.contains('🇹'));  // U+1F1F9 REGIONAL INDICATOR SYMBOL LETTER T
assert!(!regional_indicator.contains('Ⓣ'));  // U+24C9 CIRCLED LATIN CAPITAL LETTER T
assert!(!regional_indicator.contains('T'));
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::Script

*Struct*

Enumerated property Script.

This is used with both the Script and `Script_Extensions` Unicode properties.
Each character is assigned a single Script, but characters that are used in
a particular subset of scripts will be in more than one `Script_Extensions` set.
For example, `DEVANAGARI DIGIT NINE` has `Script=Devanagari`, but is also in the
`Script_Extensions` set for `Dogra`, `Kaithi`, and `Mahajani`. If you are trying to
determine whether a code point belongs to a certain script, you should use
[`ScriptWithExtensionsBorrowed::has_script`].

For more information, see UAX #24: <https://www.unicode.org/reports/tr24/>.

Additional constants are provided for ISO 15924 script codes, even if these are not encoded in
Unicode. For example, `Han` is a Unicode script (corresponding to the ISO 15924 code `Hani`),
but ISO 15924 also defines `Hans` and `Hant` for simplified and traditional Han.

Such constants are documented as non-Unicode constants, and are not returned as the `Script`
property for any code point.

# Example

```
use icu::properties::{CodePointMapData, props::Script};

assert_eq!(CodePointMapData::<Script>::new().get('木'), Script::Han);  // U+6728
assert_eq!(CodePointMapData::<Script>::new().get('🎃'), Script::Common);  // U+1F383 JACK-O-LANTERN
```
[`ScriptWithExtensionsBorrowed::has_script`]: crate::script::ScriptWithExtensionsBorrowed::has_script

**Tuple Struct**: `()`

**Methods:**

- `fn to_icu4c_value(self: Self) -> u16` - Returns an ICU4C `UScriptCode` value.
- `fn from_icu4c_value(value: u16) -> Self` - Constructor from an ICU4C `UScriptCode` value.

**Traits:** Eq, Copy, EnumeratedProperty, NamedEnumeratedProperty, ParseableEnumeratedProperty

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **From**
  - `fn from(value: icu_locale_core::subtags::Script) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **TrieValue**
  - `fn try_from_u32(i: u32) -> Result<Self, <Self as >::TryFromU32Error>`
  - `fn to_u32(self: Self) -> u32`



## icu_properties::props::SegmentStarter

*Struct*

Characters that are starters in terms of Unicode normalization and combining character
sequences.

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::SentenceBreak

*Struct*

Enumerated property `Sentence_Break`.

See "Default Sentence Boundary Specification" in UAX #29 for the summary of
each property value:
<https://www.unicode.org/reports/tr29/#Default_Word_Boundaries>.

**Note:** Use `icu::segmenter` for an all-in-one break iterator implementation.

# Example

```
use icu::properties::{CodePointMapData, props::SentenceBreak};

assert_eq!(
    CodePointMapData::<SentenceBreak>::new().get('９'),
    SentenceBreak::Numeric
); // U+FF19: Fullwidth Digit Nine
assert_eq!(
    CodePointMapData::<SentenceBreak>::new().get(','),
    SentenceBreak::SContinue
); // U+002C: Comma
```

**Tuple Struct**: `()`

**Methods:**

- `fn to_icu4c_value(self: Self) -> u8` - Returns an ICU4C `USentenceBreak` value.
- `fn from_icu4c_value(value: u8) -> Self` - Constructor from an ICU4C `USentenceBreak` value.

**Traits:** Eq, NamedEnumeratedProperty, EnumeratedProperty, Copy, ParseableEnumeratedProperty

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **TrieValue**
  - `fn try_from_u32(i: u32) -> Result<Self, <Self as >::TryFromU32Error>`
  - `fn to_u32(self: Self) -> u32`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::SentenceTerminal

*Struct*

Punctuation characters that generally mark the end of sentences.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::SentenceTerminal;

let sentence_terminal = CodePointSetData::new::<SentenceTerminal>();

assert!(sentence_terminal.contains('.'));
assert!(sentence_terminal.contains('?'));
assert!(sentence_terminal.contains('᪨'));  // U+1AA8 TAI THAM SIGN KAAN
assert!(!sentence_terminal.contains(','));
assert!(!sentence_terminal.contains('¿'));  // U+00BF INVERTED QUESTION MARK
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::SoftDotted

*Struct*

Characters with a "soft dot", like i or j.

An accent placed on these characters causes
the dot to disappear.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::SoftDotted;

let soft_dotted = CodePointSetData::new::<SoftDotted>();

assert!(soft_dotted.contains('і'));  //U+0456 CYRILLIC SMALL LETTER BYELORUSSIAN-UKRAINIAN I
assert!(!soft_dotted.contains('ı'));  // U+0131 LATIN SMALL LETTER DOTLESS I
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::TerminalPunctuation

*Struct*

Punctuation characters that generally mark the end of textual units.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::TerminalPunctuation;

let terminal_punctuation = CodePointSetData::new::<TerminalPunctuation>();

assert!(terminal_punctuation.contains('.'));
assert!(terminal_punctuation.contains('?'));
assert!(terminal_punctuation.contains('᪨'));  // U+1AA8 TAI THAM SIGN KAAN
assert!(terminal_punctuation.contains(','));
assert!(!terminal_punctuation.contains('¿'));  // U+00BF INVERTED QUESTION MARK
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::UnifiedIdeograph

*Struct*

A property which specifies the exact set of Unified CJK Ideographs in the standard.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::UnifiedIdeograph;

let unified_ideograph = CodePointSetData::new::<UnifiedIdeograph>();

assert!(unified_ideograph.contains('川'));  // U+5DDD CJK UNIFIED IDEOGRAPH-5DDD
assert!(unified_ideograph.contains('木'));  // U+6728 CJK UNIFIED IDEOGRAPH-6728
assert!(!unified_ideograph.contains('𛅸'));  // U+1B178 NUSHU CHARACTER-1B178
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::Uppercase

*Struct*

Uppercase characters.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::Uppercase;

let uppercase = CodePointSetData::new::<Uppercase>();

assert!(uppercase.contains('U'));
assert!(!uppercase.contains('u'));
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::VariationSelector

*Struct*

Characters that are Variation Selectors.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::VariationSelector;

let variation_selector = CodePointSetData::new::<VariationSelector>();

assert!(variation_selector.contains('\u{180D}'));  // MONGOLIAN FREE VARIATION SELECTOR THREE
assert!(!variation_selector.contains('\u{303E}'));  // IDEOGRAPHIC VARIATION INDICATOR
assert!(variation_selector.contains('\u{FE0F}'));  // VARIATION SELECTOR-16
assert!(!variation_selector.contains('\u{FE10}'));  // PRESENTATION FORM FOR VERTICAL COMMA
assert!(variation_selector.contains('\u{E01EF}'));  // VARIATION SELECTOR-256
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::VerticalOrientation

*Struct*

Property `Vertical_Orientation`

See UTR #50:
<https://www.unicode.org/reports/tr50/#vo>

# Example

```
use icu::properties::{CodePointMapData, props::VerticalOrientation};

assert_eq!(
    CodePointMapData::<VerticalOrientation>::new().get('a'),
    VerticalOrientation::Rotated
);
assert_eq!(
    CodePointMapData::<VerticalOrientation>::new().get('§'),
    VerticalOrientation::Upright
);
assert_eq!(
    CodePointMapData::<VerticalOrientation>::new().get32(0x2329),
    VerticalOrientation::TransformedRotated
);
assert_eq!(
    CodePointMapData::<VerticalOrientation>::new().get32(0x3001),
    VerticalOrientation::TransformedUpright
);
```

**Tuple Struct**: `()`

**Methods:**

- `fn to_icu4c_value(self: Self) -> u8` - Returns an ICU4C `UVerticalOrientation` value.
- `fn from_icu4c_value(value: u8) -> Self` - Constructor from an ICU4C `UVerticalOrientation` value.

**Traits:** ParseableEnumeratedProperty, NamedEnumeratedProperty, Eq, Copy, EnumeratedProperty

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **TrieValue**
  - `fn try_from_u32(i: u32) -> Result<Self, <Self as >::TryFromU32Error>`
  - `fn to_u32(self: Self) -> u32`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## icu_properties::props::WhiteSpace

*Struct*

Spaces, separator characters and other control characters which should be treated by
programming languages as "white space" for the purpose of parsing elements.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::WhiteSpace;

let white_space = CodePointSetData::new::<WhiteSpace>();

assert!(white_space.contains(' '));
assert!(white_space.contains('\u{000A}'));  // NEW LINE
assert!(white_space.contains('\u{00A0}'));  // NO-BREAK SPACE
assert!(!white_space.contains('\u{200B}'));  // ZERO WIDTH SPACE
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::WordBreak

*Struct*

Enumerated property `Word_Break`.

See "Default Word Boundary Specification" in UAX #29 for the summary of
each property value:
<https://www.unicode.org/reports/tr29/#Default_Word_Boundaries>.

**Note:** Use `icu::segmenter` for an all-in-one break iterator implementation.

# Example

```
use icu::properties::{CodePointMapData, props::WordBreak};

assert_eq!(
    CodePointMapData::<WordBreak>::new().get('.'),
    WordBreak::MidNumLet
); // U+002E: Full Stop
assert_eq!(
    CodePointMapData::<WordBreak>::new().get('，'),
    WordBreak::MidNum
); // U+FF0C: Fullwidth Comma
```

**Tuple Struct**: `()`

**Methods:**

- `fn to_icu4c_value(self: Self) -> u8` - Returns an ICU4C `UWordBreak` value.
- `fn from_icu4c_value(value: u8) -> Self` - Constructor from an ICU4C `UWordBreak` value.

**Traits:** NamedEnumeratedProperty, EnumeratedProperty, Eq, ParseableEnumeratedProperty, Copy

**Trait Implementations:**

- **TrieValue**
  - `fn try_from_u32(i: u32) -> Result<Self, <Self as >::TryFromU32Error>`
  - `fn to_u32(self: Self) -> u32`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **AsULE**
  - `fn to_unaligned(self: Self) -> <Self as >::ULE`
  - `fn from_unaligned(unaligned: <Self as >::ULE) -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## icu_properties::props::Xdigit

*Struct*

Hexadecimal digits

This is defined for POSIX compatibility.

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::XidContinue

*Struct*

Characters that can come after the first character in an identifier.

See [`Unicode Standard Annex
#31`](https://www.unicode.org/reports/tr31/tr31-35.html) for more details.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::XidContinue;

let xid_continue = CodePointSetData::new::<XidContinue>();

assert!(xid_continue.contains('x'));
assert!(xid_continue.contains('1'));
assert!(xid_continue.contains('_'));
assert!(xid_continue.contains('ߝ'));  // U+07DD NKO LETTER FA
assert!(!xid_continue.contains('ⓧ'));  // U+24E7 CIRCLED LATIN SMALL LETTER X
assert!(!xid_continue.contains('\u{FC5E}'));  // ARABIC LIGATURE SHADDA WITH DAMMATAN ISOLATED FORM
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::props::XidStart

*Struct*

Characters that can begin an identifier.

See [`Unicode
Standard Annex #31`](https://www.unicode.org/reports/tr31/tr31-35.html) for more
details.

# Example

```
use icu::properties::CodePointSetData;
use icu::properties::props::XidStart;

let xid_start = CodePointSetData::new::<XidStart>();

assert!(xid_start.contains('x'));
assert!(!xid_start.contains('1'));
assert!(!xid_start.contains('_'));
assert!(xid_start.contains('ߝ'));  // U+07DD NKO LETTER FA
assert!(!xid_start.contains('ⓧ'));  // U+24E7 CIRCLED LATIN SMALL LETTER X
assert!(!xid_start.contains('\u{FC5E}'));  // ARABIC LIGATURE SHADDA WITH DAMMATAN ISOLATED FORM
```

**Unit Struct**

**Traits:** BinaryProperty

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



