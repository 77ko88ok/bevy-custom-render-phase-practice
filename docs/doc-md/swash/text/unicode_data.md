**swash > text > unicode_data**

# Module: text::unicode_data

## Contents

**Enums**

- [`BidiClass`](#bidiclass) - Property for the bidirectional algorithm.
- [`Block`](#block) - Unicode block property.
- [`Category`](#category) - Unicode general category property.
- [`ClusterBreak`](#clusterbreak) - Property for the cluster breaking algorithm.
- [`JoiningType`](#joiningtype) - Joining type property.
- [`LineBreak`](#linebreak) - Property for the line breaking algorithm.
- [`Script`](#script) - Unicode script property.
- [`WordBreak`](#wordbreak) - Property for the word breaking algorithm.

**Constants**

- [`UNICODE_VERSION`](#unicode_version) - The version of the Unicode Character Database used to generate character properties.

---

## swash::text::unicode_data::BidiClass

*Enum*

Property for the bidirectional algorithm.

**Variants:**
- `AL`
- `AN`
- `B`
- `BN`
- `CS`
- `EN`
- `ES`
- `ET`
- `FSI`
- `L`
- `LRE`
- `LRI`
- `LRO`
- `NSM`
- `ON`
- `PDF`
- `PDI`
- `R`
- `RLE`
- `RLI`
- `RLO`
- `S`
- `WS`

**Methods:**

- `fn mask(self: Self) -> u32` - Returns the bidi class as a 32 bit bitmask.
- `fn needs_resolution(self: Self) -> bool` - Returns true if the presence of this bidi class requires

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## swash::text::unicode_data::Block

*Enum*

Unicode block property.

**Variants:**
- `Adlam`
- `AegeanNumbers`
- `Ahom`
- `AlchemicalSymbols`
- `AlphabeticPresentationForms`
- `AnatolianHieroglyphs`
- `AncientGreekMusicalNotation`
- `AncientGreekNumbers`
- `AncientSymbols`
- `Arabic`
- `ArabicExtendedA`
- `ArabicMathematicalAlphabeticSymbols`
- `ArabicPresentationFormsA`
- `ArabicPresentationFormsB`
- `ArabicSupplement`
- `Armenian`
- `Arrows`
- `BasicLatin`
- `Avestan`
- `Balinese`
- `Bamum`
- `BamumSupplement`
- `BassaVah`
- `Batak`
- `Bengali`
- `Bhaiksuki`
- `BlockElements`
- `Bopomofo`
- `BopomofoExtended`
- `BoxDrawing`
- `Brahmi`
- `BraillePatterns`
- `Buginese`
- `Buhid`
- `ByzantineMusicalSymbols`
- `Carian`
- `CaucasianAlbanian`
- `Chakma`
- `Cham`
- `Cherokee`
- `CherokeeSupplement`
- `ChessSymbols`
- `Chorasmian`
- `CJKUnifiedIdeographs`
- `CJKCompatibility`
- `CJKCompatibilityForms`
- `CJKCompatibilityIdeographs`
- `CJKCompatibilityIdeographsSupplement`
- `CJKUnifiedIdeographsExtensionA`
- `CJKUnifiedIdeographsExtensionB`
- `CJKUnifiedIdeographsExtensionC`
- `CJKUnifiedIdeographsExtensionD`
- `CJKUnifiedIdeographsExtensionE`
- `CJKUnifiedIdeographsExtensionF`
- `CJKUnifiedIdeographsExtensionG`
- `CJKRadicalsSupplement`
- `CJKStrokes`
- `HangulCompatibilityJamo`
- `ControlPictures`
- `Coptic`
- `CopticEpactNumbers`
- `CountingRodNumerals`
- `Cuneiform`
- `CurrencySymbols`
- `CypriotSyllabary`
- `Cyrillic`
- `CyrillicExtendedA`
- `CyrillicExtendedB`
- `CyrillicExtendedC`
- `CyrillicSupplement`
- `Deseret`
- `Devanagari`
- `DevanagariExtended`
- `CombiningDiacriticalMarks`
- `CombiningDiacriticalMarksExtended`
- `CombiningDiacriticalMarksSupplement`
- `Dingbats`
- `DivesAkuru`
- `Dogra`
- `DominoTiles`
- `Duployan`
- `EarlyDynasticCuneiform`
- `EgyptianHieroglyphFormatControls`
- `EgyptianHieroglyphs`
- `Elbasan`
- `Elymaic`
- `Emoticons`
- `EnclosedAlphanumerics`
- `EnclosedAlphanumericSupplement`
- `EnclosedIdeographicSupplement`
- `Ethiopic`
- `EthiopicExtended`
- `EthiopicExtendedA`
- `EthiopicSupplement`
- `GeometricShapes`
- `GeometricShapesExtended`
- `Georgian`
- `GeorgianExtended`
- `GeorgianSupplement`
- `Glagolitic`
- `GlagoliticSupplement`
- `Gothic`
- `Grantha`
- `GreekExtended`
- `Gujarati`
- `GunjalaGondi`
- `Gurmukhi`
- `CombiningHalfMarks`
- `HangulSyllables`
- `HanifiRohingya`
- `Hanunoo`
- `Hatran`
- `Hebrew`
- `HighPrivateUseSurrogates`
- `HighSurrogates`
- `Hiragana`
- `IdeographicDescriptionCharacters`
- `ImperialAramaic`
- `CommonIndicNumberForms`
- `IndicSiyaqNumbers`
- `InscriptionalPahlavi`
- `InscriptionalParthian`
- `IPAExtensions`
- `HangulJamo`
- `HangulJamoExtendedA`
- `HangulJamoExtendedB`
- `Javanese`
- `Kaithi`
- `KanaExtendedA`
- `KanaSupplement`
- `Kanbun`
- `KangxiRadicals`
- `Kannada`
- `Katakana`
- `KatakanaPhoneticExtensions`
- `KayahLi`
- `Kharoshthi`
- `KhitanSmallScript`
- `Khmer`
- `KhmerSymbols`
- `Khojki`
- `Khudawadi`
- `Lao`
- `Latin1Supplement`
- `LatinExtendedA`
- `LatinExtendedAdditional`
- `LatinExtendedB`
- `LatinExtendedC`
- `LatinExtendedD`
- `LatinExtendedE`
- `Lepcha`
- `LetterlikeSymbols`
- `Limbu`
- `LinearA`
- `LinearBIdeograms`
- `LinearBSyllabary`
- `Lisu`
- `LisuSupplement`
- `LowSurrogates`
- `Lycian`
- `Lydian`
- `Mahajani`
- `MahjongTiles`
- `Makasar`
- `Malayalam`
- `Mandaic`
- `Manichaean`
- `Marchen`
- `MasaramGondi`
- `MathematicalAlphanumericSymbols`
- `MathematicalOperators`
- `MayanNumerals`
- `Medefaidrin`
- `MeeteiMayek`
- `MeeteiMayekExtensions`
- `MendeKikakui`
- `MeroiticCursive`
- `MeroiticHieroglyphs`
- `Miao`
- `MiscellaneousMathematicalSymbolsA`
- `MiscellaneousMathematicalSymbolsB`
- `MiscellaneousSymbols`
- `MiscellaneousTechnical`
- `Modi`
- `SpacingModifierLetters`
- `ModifierToneLetters`
- `Mongolian`
- `MongolianSupplement`
- `Mro`
- `Multani`
- `MusicalSymbols`
- `Myanmar`
- `MyanmarExtendedA`
- `MyanmarExtendedB`
- `Nabataean`
- `Nandinagari`
- `NoBlock`
- `NewTaiLue`
- `Newa`
- `NKo`
- `NumberForms`
- `Nushu`
- `NyiakengPuachueHmong`
- `OpticalCharacterRecognition`
- `Ogham`
- `OlChiki`
- `OldHungarian`
- `OldItalic`
- `OldNorthArabian`
- `OldPermic`
- `OldPersian`
- `OldSogdian`
- `OldSouthArabian`
- `OldTurkic`
- `Oriya`
- `OrnamentalDingbats`
- `Osage`
- `Osmanya`
- `OttomanSiyaqNumbers`
- `PahawhHmong`
- `Palmyrene`
- `PauCinHau`
- `PhaistosDisc`
- `Phoenician`
- `PhoneticExtensions`
- `PhoneticExtensionsSupplement`
- `PlayingCards`
- `PsalterPahlavi`
- `PrivateUseArea`
- `GeneralPunctuation`
- `Rejang`
- `RumiNumeralSymbols`
- `Runic`
- `Samaritan`
- `Saurashtra`
- `Sharada`
- `Shavian`
- `ShorthandFormatControls`
- `Siddham`
- `Sinhala`
- `SinhalaArchaicNumbers`
- `SmallFormVariants`
- `SmallKanaExtension`
- `Sogdian`
- `SoraSompeng`
- `Soyombo`
- `Specials`
- `Sundanese`
- `SundaneseSupplement`
- `SupplementalArrowsA`
- `SupplementalArrowsB`
- `SupplementalArrowsC`
- `SupplementalMathematicalOperators`
- `SupplementaryPrivateUseAreaA`
- `SupplementaryPrivateUseAreaB`
- `SupplementalPunctuation`
- `SuttonSignWriting`
- `SylotiNagri`
- `Syriac`
- `SyriacSupplement`
- `Tagalog`
- `Tagbanwa`
- `Tags`
- `TaiLe`
- `TaiTham`
- `TaiViet`
- `TaiXuanJingSymbols`
- `Takri`
- `Tamil`
- `TamilSupplement`
- `Tangut`
- `TangutComponents`
- `TangutSupplement`
- `Telugu`
- `Thaana`
- `Thai`
- `Tibetan`
- `Tifinagh`
- `Tirhuta`
- `UnifiedCanadianAboriginalSyllabics`
- `UnifiedCanadianAboriginalSyllabicsExtended`
- `Ugaritic`
- `Vai`
- `VedicExtensions`
- `VerticalForms`
- `VariationSelectors`
- `VariationSelectorsSupplement`
- `Wancho`
- `WarangCiti`
- `Yezidi`
- `YiRadicals`
- `YiSyllables`
- `YijingHexagramSymbols`
- `ZanabazarSquare`
- `GreekandCoptic`
- `SuperscriptsandSubscripts`
- `CombiningDiacriticalMarksforSymbols`
- `MiscellaneousSymbolsandArrows`
- `CJKSymbolsandPunctuation`
- `EnclosedCJKLettersandMonths`
- `Phagspa`
- `HalfwidthandFullwidthForms`
- `CuneiformNumbersandPunctuation`
- `IdeographicSymbolsandPunctuation`
- `MiscellaneousSymbolsandPictographs`
- `TransportandMapSymbols`
- `SupplementalSymbolsandPictographs`
- `SymbolsandPictographsExtendedA`
- `SymbolsforLegacyComputing`

**Traits:** Copy, Eq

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
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## swash::text::unicode_data::Category

*Enum*

Unicode general category property.

**Variants:**
- `Other`
- `Control`
- `Format`
- `Unassigned`
- `PrivateUse`
- `Surrogate`
- `Letter`
- `CasedLetter`
- `LowercaseLetter`
- `ModifierLetter`
- `OtherLetter`
- `TitlecaseLetter`
- `UppercaseLetter`
- `Mark`
- `SpacingMark`
- `EnclosingMark`
- `NonspacingMark`
- `Number`
- `DecimalNumber`
- `LetterNumber`
- `OtherNumber`
- `Punctuation`
- `ConnectorPunctuation`
- `DashPunctuation`
- `ClosePunctuation`
- `FinalPunctuation`
- `InitialPunctuation`
- `OtherPunctuation`
- `OpenPunctuation`
- `Symbol`
- `CurrencySymbol`
- `ModifierSymbol`
- `MathSymbol`
- `OtherSymbol`
- `Separator`
- `LineSeparator`
- `ParagraphSeparator`
- `SpaceSeparator`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## swash::text::unicode_data::ClusterBreak

*Enum*

Property for the cluster breaking algorithm.

**Variants:**
- `CN`
- `CR`
- `EX`
- `L`
- `LF`
- `LV`
- `LVT`
- `PP`
- `RI`
- `SM`
- `T`
- `V`
- `XX`
- `ZWJ`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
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



## swash::text::unicode_data::JoiningType

*Enum*

Joining type property.

**Variants:**
- `U`
- `L`
- `R`
- `D`
- `Alaph`
- `DalathRish`
- `T`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## swash::text::unicode_data::LineBreak

*Enum*

Property for the line breaking algorithm.

**Variants:**
- `AI`
- `AL`
- `B2`
- `BA`
- `BB`
- `BK`
- `CB`
- `CJ`
- `CL`
- `CM`
- `CP`
- `CR`
- `EB`
- `EM`
- `EX`
- `GL`
- `H2`
- `H3`
- `HL`
- `HY`
- `ID`
- `IN`
- `IS`
- `JL`
- `JT`
- `JV`
- `LF`
- `NL`
- `NS`
- `NU`
- `OP`
- `PO`
- `PR`
- `QU`
- `RI`
- `SA`
- `SG`
- `SP`
- `SY`
- `WJ`
- `XX`
- `ZW`
- `ZWJ`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## swash::text::unicode_data::Script

*Enum*

Unicode script property.

**Variants:**
- `Adlam`
- `CaucasianAlbanian`
- `Ahom`
- `Arabic`
- `ImperialAramaic`
- `Armenian`
- `Avestan`
- `Balinese`
- `Bamum`
- `BassaVah`
- `Batak`
- `Bengali`
- `Bhaiksuki`
- `Bopomofo`
- `Brahmi`
- `Braille`
- `Buginese`
- `Buhid`
- `Chakma`
- `CanadianAboriginal`
- `Carian`
- `Cham`
- `Cherokee`
- `Chorasmian`
- `Coptic`
- `Cypriot`
- `Cyrillic`
- `Devanagari`
- `DivesAkuru`
- `Dogra`
- `Deseret`
- `Duployan`
- `EgyptianHieroglyphs`
- `Elbasan`
- `Elymaic`
- `Ethiopic`
- `Georgian`
- `Glagolitic`
- `GunjalaGondi`
- `MasaramGondi`
- `Gothic`
- `Grantha`
- `Greek`
- `Gujarati`
- `Gurmukhi`
- `Hangul`
- `Han`
- `Hanunoo`
- `Hatran`
- `Hebrew`
- `Hiragana`
- `AnatolianHieroglyphs`
- `PahawhHmong`
- `NyiakengPuachueHmong`
- `OldHungarian`
- `OldItalic`
- `Javanese`
- `KayahLi`
- `Katakana`
- `Kharoshthi`
- `Khmer`
- `Khojki`
- `KhitanSmallScript`
- `Kannada`
- `Kaithi`
- `TaiTham`
- `Lao`
- `Latin`
- `Lepcha`
- `Limbu`
- `LinearA`
- `LinearB`
- `Lisu`
- `Lycian`
- `Lydian`
- `Mahajani`
- `Makasar`
- `Mandaic`
- `Manichaean`
- `Marchen`
- `Medefaidrin`
- `MendeKikakui`
- `MeroiticCursive`
- `MeroiticHieroglyphs`
- `Malayalam`
- `Modi`
- `Mongolian`
- `Mro`
- `MeeteiMayek`
- `Multani`
- `Myanmar`
- `Nandinagari`
- `OldNorthArabian`
- `Nabataean`
- `Newa`
- `Nko`
- `Nushu`
- `Ogham`
- `OlChiki`
- `OldTurkic`
- `Oriya`
- `Osage`
- `Osmanya`
- `Palmyrene`
- `PauCinHau`
- `OldPermic`
- `PhagsPa`
- `InscriptionalPahlavi`
- `PsalterPahlavi`
- `Phoenician`
- `Miao`
- `InscriptionalParthian`
- `Rejang`
- `HanifiRohingya`
- `Runic`
- `Samaritan`
- `OldSouthArabian`
- `Saurashtra`
- `SignWriting`
- `Shavian`
- `Sharada`
- `Siddham`
- `Khudawadi`
- `Sinhala`
- `Sogdian`
- `OldSogdian`
- `SoraSompeng`
- `Soyombo`
- `Sundanese`
- `SylotiNagri`
- `Syriac`
- `Tagbanwa`
- `Takri`
- `TaiLe`
- `NewTaiLue`
- `Tamil`
- `Tangut`
- `TaiViet`
- `Telugu`
- `Tifinagh`
- `Tagalog`
- `Thaana`
- `Thai`
- `Tibetan`
- `Tirhuta`
- `Ugaritic`
- `Vai`
- `WarangCiti`
- `Wancho`
- `OldPersian`
- `Cuneiform`
- `Yezidi`
- `Yi`
- `ZanabazarSquare`
- `Inherited`
- `Common`
- `Unknown`

**Methods:**

- `fn from_opentype(tag: Tag) -> Option<Self>` - Returns the script associated with the specified OpenType language
- `fn name(self: Self) -> &'static str` - Returns the name of the script.
- `fn is_complex(self: Self) -> bool` - Returns true if the script requires complex shaping.
- `fn is_joined(self: Self) -> bool` - Returns true if the script has cursive joining.
- `fn to_opentype(self: Self) -> Tag` - Returns the script as an OpenType tag.
- `fn is_real(self: Self) -> bool` - True if this is not an inherited/common/unknown script.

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
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## swash::text::unicode_data::UNICODE_VERSION

*Constant*: `(u8, u8, u8)`

The version of the Unicode Character Database used to generate character properties.



## swash::text::unicode_data::WordBreak

*Enum*

Property for the word breaking algorithm.

**Variants:**
- `CR`
- `DQ`
- `EX`
- `Extend`
- `FO`
- `HL`
- `KA`
- `LE`
- `LF`
- `MB`
- `ML`
- `MN`
- `NL`
- `NU`
- `RI`
- `SQ`
- `WSegSpace`
- `XX`
- `ZWJ`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



