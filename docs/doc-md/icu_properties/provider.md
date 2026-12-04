**icu_properties > provider**

# Module: provider

## Contents

**Modules**

- [`names`](#names) - 🚧 \[Unstable\] Property names-related data for this component

**Structs**

- [`Baked`](#baked) - Baked data
- [`PropertyBinaryAlnumV1`](#propertybinaryalnumv1) - `PropertyBinaryAlnumV1`
- [`PropertyBinaryAlphabeticV1`](#propertybinaryalphabeticv1) - `PropertyBinaryAlphabeticV1`
- [`PropertyBinaryAsciiHexDigitV1`](#propertybinaryasciihexdigitv1) - `PropertyBinaryAsciiHexDigitV1`
- [`PropertyBinaryBasicEmojiV1`](#propertybinarybasicemojiv1) - `PropertyBinaryBasicEmojiV1`
- [`PropertyBinaryBidiControlV1`](#propertybinarybidicontrolv1) - `PropertyBinaryBidiControlV1`
- [`PropertyBinaryBidiMirroredV1`](#propertybinarybidimirroredv1) - `PropertyBinaryBidiMirroredV1`
- [`PropertyBinaryBlankV1`](#propertybinaryblankv1) - `PropertyBinaryBlankV1`
- [`PropertyBinaryCaseIgnorableV1`](#propertybinarycaseignorablev1) - `PropertyBinaryCaseIgnorableV1`
- [`PropertyBinaryCaseSensitiveV1`](#propertybinarycasesensitivev1) - `PropertyBinaryCaseSensitiveV1`
- [`PropertyBinaryCasedV1`](#propertybinarycasedv1) - `PropertyBinaryCasedV1`
- [`PropertyBinaryChangesWhenCasefoldedV1`](#propertybinarychangeswhencasefoldedv1) - `PropertyBinaryChangesWhenCasefoldedV1`
- [`PropertyBinaryChangesWhenCasemappedV1`](#propertybinarychangeswhencasemappedv1) - `PropertyBinaryChangesWhenCasemappedV1`
- [`PropertyBinaryChangesWhenLowercasedV1`](#propertybinarychangeswhenlowercasedv1) - `PropertyBinaryChangesWhenLowercasedV1`
- [`PropertyBinaryChangesWhenNfkcCasefoldedV1`](#propertybinarychangeswhennfkccasefoldedv1) - `PropertyBinaryChangesWhenNfkcCasefoldedV1`
- [`PropertyBinaryChangesWhenTitlecasedV1`](#propertybinarychangeswhentitlecasedv1) - `PropertyBinaryChangesWhenTitlecasedV1`
- [`PropertyBinaryChangesWhenUppercasedV1`](#propertybinarychangeswhenuppercasedv1) - `PropertyBinaryChangesWhenUppercasedV1`
- [`PropertyBinaryDashV1`](#propertybinarydashv1) - `PropertyBinaryDashV1`
- [`PropertyBinaryDefaultIgnorableCodePointV1`](#propertybinarydefaultignorablecodepointv1) - `PropertyBinaryDefaultIgnorableCodePointV1`
- [`PropertyBinaryDeprecatedV1`](#propertybinarydeprecatedv1) - `PropertyBinaryDeprecatedV1`
- [`PropertyBinaryDiacriticV1`](#propertybinarydiacriticv1) - `PropertyBinaryDiacriticV1`
- [`PropertyBinaryEmojiComponentV1`](#propertybinaryemojicomponentv1) - `PropertyBinaryEmojiComponentV1`
- [`PropertyBinaryEmojiModifierBaseV1`](#propertybinaryemojimodifierbasev1) - `PropertyBinaryEmojiModifierBaseV1`
- [`PropertyBinaryEmojiModifierV1`](#propertybinaryemojimodifierv1) - `PropertyBinaryEmojiModifierV1`
- [`PropertyBinaryEmojiPresentationV1`](#propertybinaryemojipresentationv1) - `PropertyBinaryEmojiPresentationV1`
- [`PropertyBinaryEmojiV1`](#propertybinaryemojiv1) - `PropertyBinaryEmojiV1`
- [`PropertyBinaryExtendedPictographicV1`](#propertybinaryextendedpictographicv1) - `PropertyBinaryExtendedPictographicV1`
- [`PropertyBinaryExtenderV1`](#propertybinaryextenderv1) - `PropertyBinaryExtenderV1`
- [`PropertyBinaryFullCompositionExclusionV1`](#propertybinaryfullcompositionexclusionv1) - `PropertyBinaryFullCompositionExclusionV1`
- [`PropertyBinaryGraphV1`](#propertybinarygraphv1) - `PropertyBinaryGraphV1`
- [`PropertyBinaryGraphemeBaseV1`](#propertybinarygraphemebasev1) - `PropertyBinaryGraphemeBaseV1`
- [`PropertyBinaryGraphemeExtendV1`](#propertybinarygraphemeextendv1) - `PropertyBinaryGraphemeExtendV1`
- [`PropertyBinaryGraphemeLinkV1`](#propertybinarygraphemelinkv1) - `PropertyBinaryGraphemeLinkV1`
- [`PropertyBinaryHexDigitV1`](#propertybinaryhexdigitv1) - `PropertyBinaryHexDigitV1`
- [`PropertyBinaryHyphenV1`](#propertybinaryhyphenv1) - `PropertyBinaryHyphenV1`
- [`PropertyBinaryIdCompatMathContinueV1`](#propertybinaryidcompatmathcontinuev1) - `PropertyBinaryIdCompatMathContinueV1`
- [`PropertyBinaryIdCompatMathStartV1`](#propertybinaryidcompatmathstartv1) - `PropertyBinaryIdCompatMathStartV1`
- [`PropertyBinaryIdContinueV1`](#propertybinaryidcontinuev1) - `PropertyBinaryIdContinueV1`
- [`PropertyBinaryIdStartV1`](#propertybinaryidstartv1) - `PropertyBinaryIdStartV1`
- [`PropertyBinaryIdeographicV1`](#propertybinaryideographicv1) - `PropertyBinaryIdeographicV1`
- [`PropertyBinaryIdsBinaryOperatorV1`](#propertybinaryidsbinaryoperatorv1) - `PropertyBinaryIdsBinaryOperatorV1`
- [`PropertyBinaryIdsTrinaryOperatorV1`](#propertybinaryidstrinaryoperatorv1) - `PropertyBinaryIdsTrinaryOperatorV1`
- [`PropertyBinaryIdsUnaryOperatorV1`](#propertybinaryidsunaryoperatorv1) - `PropertyBinaryIdsUnaryOperatorV1`
- [`PropertyBinaryJoinControlV1`](#propertybinaryjoincontrolv1) - `PropertyBinaryJoinControlV1`
- [`PropertyBinaryLogicalOrderExceptionV1`](#propertybinarylogicalorderexceptionv1) - `PropertyBinaryLogicalOrderExceptionV1`
- [`PropertyBinaryLowercaseV1`](#propertybinarylowercasev1) - `PropertyBinaryLowercaseV1`
- [`PropertyBinaryMathV1`](#propertybinarymathv1) - `PropertyBinaryMathV1`
- [`PropertyBinaryModifierCombiningMarkV1`](#propertybinarymodifiercombiningmarkv1) - `PropertyBinaryModifierCombiningMarkV1`
- [`PropertyBinaryNfcInertV1`](#propertybinarynfcinertv1) - `PropertyBinaryNfcInertV1`
- [`PropertyBinaryNfdInertV1`](#propertybinarynfdinertv1) - `PropertyBinaryNfdInertV1`
- [`PropertyBinaryNfkcInertV1`](#propertybinarynfkcinertv1) - `PropertyBinaryNfkcInertV1`
- [`PropertyBinaryNfkdInertV1`](#propertybinarynfkdinertv1) - `PropertyBinaryNfkdInertV1`
- [`PropertyBinaryNoncharacterCodePointV1`](#propertybinarynoncharactercodepointv1) - `PropertyBinaryNoncharacterCodePointV1`
- [`PropertyBinaryPatternSyntaxV1`](#propertybinarypatternsyntaxv1) - `PropertyBinaryPatternSyntaxV1`
- [`PropertyBinaryPatternWhiteSpaceV1`](#propertybinarypatternwhitespacev1) - `PropertyBinaryPatternWhiteSpaceV1`
- [`PropertyBinaryPrependedConcatenationMarkV1`](#propertybinaryprependedconcatenationmarkv1) - `PropertyBinaryPrependedConcatenationMarkV1`
- [`PropertyBinaryPrintV1`](#propertybinaryprintv1) - `PropertyBinaryPrintV1`
- [`PropertyBinaryQuotationMarkV1`](#propertybinaryquotationmarkv1) - `PropertyBinaryQuotationMarkV1`
- [`PropertyBinaryRadicalV1`](#propertybinaryradicalv1) - `PropertyBinaryRadicalV1`
- [`PropertyBinaryRegionalIndicatorV1`](#propertybinaryregionalindicatorv1) - `PropertyBinaryRegionalIndicatorV1`
- [`PropertyBinarySegmentStarterV1`](#propertybinarysegmentstarterv1) - `PropertyBinarySegmentStarterV1`
- [`PropertyBinarySentenceTerminalV1`](#propertybinarysentenceterminalv1) - `PropertyBinarySentenceTerminalV1`
- [`PropertyBinarySoftDottedV1`](#propertybinarysoftdottedv1) - `PropertyBinarySoftDottedV1`
- [`PropertyBinaryTerminalPunctuationV1`](#propertybinaryterminalpunctuationv1) - `PropertyBinaryTerminalPunctuationV1`
- [`PropertyBinaryUnifiedIdeographV1`](#propertybinaryunifiedideographv1) - `PropertyBinaryUnifiedIdeographV1`
- [`PropertyBinaryUppercaseV1`](#propertybinaryuppercasev1) - `PropertyBinaryUppercaseV1`
- [`PropertyBinaryVariationSelectorV1`](#propertybinaryvariationselectorv1) - `PropertyBinaryVariationSelectorV1`
- [`PropertyBinaryWhiteSpaceV1`](#propertybinarywhitespacev1) - `PropertyBinaryWhiteSpaceV1`
- [`PropertyBinaryXdigitV1`](#propertybinaryxdigitv1) - `PropertyBinaryXdigitV1`
- [`PropertyBinaryXidContinueV1`](#propertybinaryxidcontinuev1) - `PropertyBinaryXidContinueV1`
- [`PropertyBinaryXidStartV1`](#propertybinaryxidstartv1) - `PropertyBinaryXidStartV1`
- [`PropertyEnumBidiClassV1`](#propertyenumbidiclassv1) - Data marker for the 'BidiClass' Unicode property
- [`PropertyEnumBidiMirroringGlyphV1`](#propertyenumbidimirroringglyphv1) - Data marker for the 'BidiMirroringGlyph' Unicode property
- [`PropertyEnumBlockV1`](#propertyenumblockv1) - Data marker for the 'Block' Unicode property
- [`PropertyEnumCanonicalCombiningClassV1`](#propertyenumcanonicalcombiningclassv1) - Data marker for the 'CanonicalCombiningClass' Unicode property
- [`PropertyEnumEastAsianWidthV1`](#propertyenumeastasianwidthv1) - Data marker for the 'EastAsianWidth' Unicode property
- [`PropertyEnumGeneralCategoryV1`](#propertyenumgeneralcategoryv1) - Data marker for the 'GeneralCategory' Unicode property
- [`PropertyEnumGraphemeClusterBreakV1`](#propertyenumgraphemeclusterbreakv1) - Data marker for the 'GraphemeClusterBreak' Unicode property
- [`PropertyEnumHangulSyllableTypeV1`](#propertyenumhangulsyllabletypev1) - Data marker for the 'HangulSyllableType' Unicode property
- [`PropertyEnumIndicConjunctBreakV1`](#propertyenumindicconjunctbreakv1) - Data marker for the 'IndicConjunctBreak' Unicode property
- [`PropertyEnumIndicSyllabicCategoryV1`](#propertyenumindicsyllabiccategoryv1) - Data marker for the 'IndicSyllabicCategory' Unicode property
- [`PropertyEnumJoiningGroupV1`](#propertyenumjoininggroupv1) - Data marker for the 'JoiningGroup' Unicode property
- [`PropertyEnumJoiningTypeV1`](#propertyenumjoiningtypev1) - Data marker for the 'JoiningType' Unicode property
- [`PropertyEnumLineBreakV1`](#propertyenumlinebreakv1) - Data marker for the 'LineBreak' Unicode property
- [`PropertyEnumNumericTypeV1`](#propertyenumnumerictypev1) - Data marker for the 'NumericValue' Unicode property
- [`PropertyEnumScriptV1`](#propertyenumscriptv1) - Data marker for the 'Script' Unicode property
- [`PropertyEnumSentenceBreakV1`](#propertyenumsentencebreakv1) - Data marker for the 'SentenceBreak' Unicode property
- [`PropertyEnumVerticalOrientationV1`](#propertyenumverticalorientationv1) - Data marker for the 'Vertical_Orientation' Unicode property
- [`PropertyEnumWordBreakV1`](#propertyenumwordbreakv1) - Data marker for the 'WordBreak' Unicode property
- [`PropertyScriptWithExtensionsV1`](#propertyscriptwithextensionsv1) - `PropertyScriptWithExtensionsV1`
- [`ScriptWithExtensionsProperty`](#scriptwithextensionsproperty) - A struct that efficiently stores `Script` and `Script_Extensions` property data.

**Enums**

- [`PropertyCodePointMap`](#propertycodepointmap) - A map efficiently storing data about individual characters.
- [`PropertyCodePointSet`](#propertycodepointset) - A set of characters which share a particular property value.
- [`PropertyUnicodeSet`](#propertyunicodeset) - A set of characters and strings which share a particular property value.

**Constants**

- [`MARKERS`](#markers) - All data keys in this module.

---

## icu_properties::provider::Baked

*Struct*

Baked data

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. In particular, the `DataProvider` implementations are only
guaranteed to match with this version's `*_unstable` providers. Use with caution.
</div>

**Unit Struct**

**Trait Implementations:**

- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameParseBidiClassV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameShortHangulSyllableTypeV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameLongVerticalOrientationV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryChangesWhenNfkcCasefoldedV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyEnumGeneralCategoryV1>, icu_provider::DataError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinarySoftDottedV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameParseEastAsianWidthV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyEnumGraphemeClusterBreakV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: $crate::DataRequest) -> Result<$crate::DataResponse<$crate::marker::NeverMarker<Y>>, $crate::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryHexDigitV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryDashV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameLongEastAsianWidthV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameLongLineBreakV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyEnumHangulSyllableTypeV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryAlnumV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryHyphenV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryUppercaseV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameParseLineBreakV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyEnumIndicConjunctBreakV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryIdCompatMathContinueV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryDiacriticV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyEnumIndicSyllabicCategoryV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameShortIndicSyllabicCategoryV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameLongWordBreakV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryIdCompatMathStartV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryNoncharacterCodePointV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyEnumJoiningGroupV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameParseGeneralCategoryV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryBidiControlV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryXidContinueV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryEmojiModifierV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyEnumJoiningTypeV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryIdeographicV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameLongGeneralCategoryV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameShortNumericTypeV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyEnumLineBreakV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameParseScriptV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryExtendedPictographicV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyEnumNumericTypeV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameShortIndicConjunctBreakV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryQuotationMarkV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyEnumScriptV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryCasedV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryJoinControlV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameParseHangulSyllableTypeV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyEnumSentenceBreakV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameLongGraphemeClusterBreakV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyEnumVerticalOrientationV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameLongScriptV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryChangesWhenLowercasedV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryMathV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryGraphemeExtendV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinarySentenceTerminalV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyEnumWordBreakV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameParseVerticalOrientationV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryModifierCombiningMarkV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryGraphemeLinkV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyScriptWithExtensionsV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameShortBidiClassV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryChangesWhenUppercasedV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameShortJoiningGroupV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryNfcInertV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryUnifiedIdeographV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameParseIndicConjunctBreakV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryNfdInertV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryDeprecatedV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryNfkcInertV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameLongHangulSyllableTypeV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameShortSentenceBreakV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryAsciiHexDigitV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryWhiteSpaceV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryNfkdInertV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameParseCanonicalCombiningClassV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryBasicEmojiV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryXdigitV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryEmojiModifierBaseV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameShortBlockV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryIdStartV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameShortJoiningTypeV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryPatternWhiteSpaceV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameParseJoiningTypeV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryEmojiV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryPrependedConcatenationMarkV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryCaseIgnorableV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryIdsTrinaryOperatorV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameLongIndicSyllabicCategoryV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameShortVerticalOrientationV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryPrintV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryCaseSensitiveV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryIdsUnaryOperatorV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameParseGeneralCategoryMaskV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameShortScriptV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameShortEastAsianWidthV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryRegionalIndicatorV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameLongNumericTypeV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryChangesWhenCasemappedV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryLowercaseV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryGraphemeBaseV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinarySegmentStarterV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameParseNumericTypeV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameLongIndicConjunctBreakV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryChangesWhenTitlecasedV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameShortWordBreakV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryTerminalPunctuationV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameParseGraphemeClusterBreakV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryDefaultIgnorableCodePointV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameShortGeneralCategoryV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameShortLineBreakV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryAlphabeticV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryVariationSelectorV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameParseSentenceBreakV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryEmojiComponentV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameLongBidiClassV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameLongJoiningGroupV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryIdContinueV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryPatternSyntaxV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryBidiMirroredV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameParseIndicSyllabicCategoryV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryXidStartV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryEmojiPresentationV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryBlankV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryIdsBinaryOperatorV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyEnumBidiClassV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameShortGraphemeClusterBreakV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameLongSentenceBreakV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyEnumBlockV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameParseBlockV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameParseWordBreakV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryExtenderV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyEnumBidiMirroringGlyphV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameLongBlockV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryFullCompositionExclusionV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameLongJoiningTypeV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryRadicalV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryChangesWhenCasefoldedV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryLogicalOrderExceptionV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyEnumCanonicalCombiningClassV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyBinaryGraphV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyNameParseJoiningGroupV1>, icu_provider::DataError>`
- **DataProvider**
  - `fn load(self: &Self, req: icu_provider::DataRequest) -> Result<icu_provider::DataResponse<icu::properties::provider::PropertyEnumEastAsianWidthV1>, icu_provider::DataError>`



## icu_properties::provider::MARKERS

*Constant*: `&[DataMarkerInfo]`

All data keys in this module.



## icu_properties::provider::PropertyBinaryAlnumV1

*Struct*

`PropertyBinaryAlnumV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryAlphabeticV1

*Struct*

`PropertyBinaryAlphabeticV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinaryAsciiHexDigitV1

*Struct*

`PropertyBinaryAsciiHexDigitV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryBasicEmojiV1

*Struct*

`PropertyBinaryBasicEmojiV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryBidiControlV1

*Struct*

`PropertyBinaryBidiControlV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinaryBidiMirroredV1

*Struct*

`PropertyBinaryBidiMirroredV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryBlankV1

*Struct*

`PropertyBinaryBlankV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinaryCaseIgnorableV1

*Struct*

`PropertyBinaryCaseIgnorableV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinaryCaseSensitiveV1

*Struct*

`PropertyBinaryCaseSensitiveV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryCasedV1

*Struct*

`PropertyBinaryCasedV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryChangesWhenCasefoldedV1

*Struct*

`PropertyBinaryChangesWhenCasefoldedV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryChangesWhenCasemappedV1

*Struct*

`PropertyBinaryChangesWhenCasemappedV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryChangesWhenLowercasedV1

*Struct*

`PropertyBinaryChangesWhenLowercasedV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryChangesWhenNfkcCasefoldedV1

*Struct*

`PropertyBinaryChangesWhenNfkcCasefoldedV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryChangesWhenTitlecasedV1

*Struct*

`PropertyBinaryChangesWhenTitlecasedV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryChangesWhenUppercasedV1

*Struct*

`PropertyBinaryChangesWhenUppercasedV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinaryDashV1

*Struct*

`PropertyBinaryDashV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryDefaultIgnorableCodePointV1

*Struct*

`PropertyBinaryDefaultIgnorableCodePointV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinaryDeprecatedV1

*Struct*

`PropertyBinaryDeprecatedV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryDiacriticV1

*Struct*

`PropertyBinaryDiacriticV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinaryEmojiComponentV1

*Struct*

`PropertyBinaryEmojiComponentV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryEmojiModifierBaseV1

*Struct*

`PropertyBinaryEmojiModifierBaseV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinaryEmojiModifierV1

*Struct*

`PropertyBinaryEmojiModifierV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryEmojiPresentationV1

*Struct*

`PropertyBinaryEmojiPresentationV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryEmojiV1

*Struct*

`PropertyBinaryEmojiV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryExtendedPictographicV1

*Struct*

`PropertyBinaryExtendedPictographicV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryExtenderV1

*Struct*

`PropertyBinaryExtenderV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryFullCompositionExclusionV1

*Struct*

`PropertyBinaryFullCompositionExclusionV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryGraphV1

*Struct*

`PropertyBinaryGraphV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryGraphemeBaseV1

*Struct*

`PropertyBinaryGraphemeBaseV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinaryGraphemeExtendV1

*Struct*

`PropertyBinaryGraphemeExtendV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryGraphemeLinkV1

*Struct*

`PropertyBinaryGraphemeLinkV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinaryHexDigitV1

*Struct*

`PropertyBinaryHexDigitV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinaryHyphenV1

*Struct*

`PropertyBinaryHyphenV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryIdCompatMathContinueV1

*Struct*

`PropertyBinaryIdCompatMathContinueV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinaryIdCompatMathStartV1

*Struct*

`PropertyBinaryIdCompatMathStartV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryIdContinueV1

*Struct*

`PropertyBinaryIdContinueV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinaryIdStartV1

*Struct*

`PropertyBinaryIdStartV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryIdeographicV1

*Struct*

`PropertyBinaryIdeographicV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryIdsBinaryOperatorV1

*Struct*

`PropertyBinaryIdsBinaryOperatorV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryIdsTrinaryOperatorV1

*Struct*

`PropertyBinaryIdsTrinaryOperatorV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryIdsUnaryOperatorV1

*Struct*

`PropertyBinaryIdsUnaryOperatorV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryJoinControlV1

*Struct*

`PropertyBinaryJoinControlV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryLogicalOrderExceptionV1

*Struct*

`PropertyBinaryLogicalOrderExceptionV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinaryLowercaseV1

*Struct*

`PropertyBinaryLowercaseV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryMathV1

*Struct*

`PropertyBinaryMathV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinaryModifierCombiningMarkV1

*Struct*

`PropertyBinaryModifierCombiningMarkV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryNfcInertV1

*Struct*

`PropertyBinaryNfcInertV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinaryNfdInertV1

*Struct*

`PropertyBinaryNfdInertV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryNfkcInertV1

*Struct*

`PropertyBinaryNfkcInertV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinaryNfkdInertV1

*Struct*

`PropertyBinaryNfkdInertV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryNoncharacterCodePointV1

*Struct*

`PropertyBinaryNoncharacterCodePointV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryPatternSyntaxV1

*Struct*

`PropertyBinaryPatternSyntaxV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryPatternWhiteSpaceV1

*Struct*

`PropertyBinaryPatternWhiteSpaceV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryPrependedConcatenationMarkV1

*Struct*

`PropertyBinaryPrependedConcatenationMarkV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryPrintV1

*Struct*

`PropertyBinaryPrintV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryQuotationMarkV1

*Struct*

`PropertyBinaryQuotationMarkV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinaryRadicalV1

*Struct*

`PropertyBinaryRadicalV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryRegionalIndicatorV1

*Struct*

`PropertyBinaryRegionalIndicatorV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinarySegmentStarterV1

*Struct*

`PropertyBinarySegmentStarterV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinarySentenceTerminalV1

*Struct*

`PropertyBinarySentenceTerminalV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinarySoftDottedV1

*Struct*

`PropertyBinarySoftDottedV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryTerminalPunctuationV1

*Struct*

`PropertyBinaryTerminalPunctuationV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinaryUnifiedIdeographV1

*Struct*

`PropertyBinaryUnifiedIdeographV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryUppercaseV1

*Struct*

`PropertyBinaryUppercaseV1`

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyBinaryVariationSelectorV1

*Struct*

`PropertyBinaryVariationSelectorV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryWhiteSpaceV1

*Struct*

`PropertyBinaryWhiteSpaceV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryXdigitV1

*Struct*

`PropertyBinaryXdigitV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryXidContinueV1

*Struct*

`PropertyBinaryXidContinueV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyBinaryXidStartV1

*Struct*

`PropertyBinaryXidStartV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyCodePointMap

*Enum*

A map efficiently storing data about individual characters.

This data enum is extensible, more backends may be added in the future.
Old data can be used with newer code but not vice versa.

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

**Generic Parameters:**
- 'data
- T

**Variants:**
- `CodePointTrie(icu_collections::codepointtrie::CodePointTrie<'data, T>)` - A codepoint trie storing the data

**Traits:** MaybeAsVarULE, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **ZeroFrom**
  - `fn zero_from(this: &'zf PropertyCodePointMap<'zf_inner, T>) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`



## icu_properties::provider::PropertyCodePointSet

*Enum*

A set of characters which share a particular property value.

This data enum is extensible, more backends may be added in the future.
Old data can be used with newer code but not vice versa.

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

**Generic Parameters:**
- 'data

**Variants:**
- `InversionList(icu_collections::codepointinvlist::CodePointInversionList<'data>)` - The set of characters, represented as an inversion list

**Traits:** Eq, MaybeAsVarULE

**Trait Implementations:**

- **ZeroFrom**
  - `fn zero_from(this: &'zf PropertyCodePointSet<'zf_inner>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## icu_properties::provider::PropertyEnumBidiClassV1

*Struct*

Data marker for the 'BidiClass' Unicode property

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyEnumBidiMirroringGlyphV1

*Struct*

Data marker for the 'BidiMirroringGlyph' Unicode property

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyEnumBlockV1

*Struct*

Data marker for the 'Block' Unicode property

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyEnumCanonicalCombiningClassV1

*Struct*

Data marker for the 'CanonicalCombiningClass' Unicode property

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyEnumEastAsianWidthV1

*Struct*

Data marker for the 'EastAsianWidth' Unicode property

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyEnumGeneralCategoryV1

*Struct*

Data marker for the 'GeneralCategory' Unicode property

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyEnumGraphemeClusterBreakV1

*Struct*

Data marker for the 'GraphemeClusterBreak' Unicode property

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyEnumHangulSyllableTypeV1

*Struct*

Data marker for the 'HangulSyllableType' Unicode property

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyEnumIndicConjunctBreakV1

*Struct*

Data marker for the 'IndicConjunctBreak' Unicode property

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyEnumIndicSyllabicCategoryV1

*Struct*

Data marker for the 'IndicSyllabicCategory' Unicode property

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyEnumJoiningGroupV1

*Struct*

Data marker for the 'JoiningGroup' Unicode property

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyEnumJoiningTypeV1

*Struct*

Data marker for the 'JoiningType' Unicode property

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyEnumLineBreakV1

*Struct*

Data marker for the 'LineBreak' Unicode property

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyEnumNumericTypeV1

*Struct*

Data marker for the 'NumericValue' Unicode property

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyEnumScriptV1

*Struct*

Data marker for the 'Script' Unicode property

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyEnumSentenceBreakV1

*Struct*

Data marker for the 'SentenceBreak' Unicode property

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyEnumVerticalOrientationV1

*Struct*

Data marker for the 'Vertical_Orientation' Unicode property

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyEnumWordBreakV1

*Struct*

Data marker for the 'WordBreak' Unicode property

**Unit Struct**

**Traits:** DynamicDataMarker, DataMarker



## icu_properties::provider::PropertyScriptWithExtensionsV1

*Struct*

`PropertyScriptWithExtensionsV1`

**Unit Struct**

**Traits:** DataMarker, DynamicDataMarker



## icu_properties::provider::PropertyUnicodeSet

*Enum*

A set of characters and strings which share a particular property value.

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

**Generic Parameters:**
- 'data

**Variants:**
- `CPInversionListStrList(icu_collections::codepointinvliststringlist::CodePointInversionListAndStringList<'data>)` - A set representing characters in an inversion list, and the strings in a list.

**Traits:** Eq, MaybeAsVarULE

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **ZeroFrom**
  - `fn zero_from(this: &'zf PropertyUnicodeSet<'zf_inner>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_properties::provider::ScriptWithExtensionsProperty

*Struct*

A struct that efficiently stores `Script` and `Script_Extensions` property data.

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

**Generic Parameters:**
- 'data

**Fields:**
- `trie: icu_collections::codepointtrie::CodePointTrie<'data, crate::script::ScriptWithExt>` - Note: The `ScriptWithExt` values in this array will assume a 12-bit layout. The 2
- `extensions: zerovec::VarZeroVec<'data, zerovec::ZeroSlice<Script>>` - This companion structure stores `Script_Extensions` values, which are

**Traits:** Eq, MaybeAsVarULE

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Yokeable**
  - `fn transform(self: &'yoke Self) -> &'yoke <Self as >::Output`
  - `fn transform_owned(self: Self) -> <Self as >::Output`
  - `fn make(from: <Self as >::Output) -> Self`
  - `fn transform_mut<F>(self: &'yoke  mut Self, f: F)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **ZeroFrom**
  - `fn zero_from(this: &'zf ScriptWithExtensionsProperty<'zf_inner>) -> Self`



## Module: names

🚧 \[Unstable\] Property names-related data for this component

<div class="stab unstable">
🚧 This code is considered unstable; it may change at any time, in breaking or non-breaking ways,
including in SemVer minor releases. While the serde representation of data structs is guaranteed
to be stable, their Rust representation might not be. Use with caution.
</div>

Read more about data providers: [`icu_provider`]



