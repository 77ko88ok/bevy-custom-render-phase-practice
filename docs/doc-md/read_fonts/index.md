# read_fonts

Reading OpenType tables

This crate provides memory safe zero-allocation parsing of font files.
It is unopinionated, and attempts to provide raw access to the underlying
font data as it is described in the [OpenType specification][spec].

This crate is intended for use by other parts of a font stack, such as a
shaping engine or a glyph rasterizer.

In addition to raw data access, this crate may also provide reference
implementations of algorithms for interpreting that data, where such an
implementation is required for the data to be useful. For instance, we
provide functions for [mapping codepoints to glyph identifiers][cmap-impl]
using the `cmap` table, or for [decoding entries in the `name` table][NameString].

For higher level/more ergonomic access to font data, you may want to look
into using [`skrifa`] instead.

## Structure & codegen

The root [`tables`] module contains a submodule for each supported
[table][table-directory], and that submodule contains items for each table,
record, flagset or enum described in the relevant portion of the spec.

The majority of the code in the tables module is auto-generated. For more
information on our use of codegen, see the [codegen tour].

# Related projects

- [`write-fonts`] is a companion crate for creating/modifying font files
- [`skrifa`] provides access to glyph outlines and metadata (in the same vein
  as [freetype])

# Example

```no_run
# let path_to_my_font_file = std::path::Path::new("");
use read_fonts::{FontRef, TableProvider};
let font_bytes = std::fs::read(path_to_my_font_file).unwrap();
// Single fonts only. for font collections (.ttc) use FontRef::from_index
let font = FontRef::new(&font_bytes).expect("failed to read font data");
let head = font.head().expect("missing 'head' table");
let maxp = font.maxp().expect("missing 'maxp' table");

println!("font version {} containing {} glyphs", head.font_revision(), maxp.num_glyphs());
```


[spec]: https://learn.microsoft.com/en-us/typography/opentype/spec/
[codegen-tour]: https://github.com/googlefonts/fontations/blob/main/docs/codegen-tour.md
[cmap-impl]: tables::cmap::Cmap::map_codepoint
[`write-fonts`]: https://docs.rs/write-fonts/
[`skrifa`]: https://docs.rs/skrifa/
[freetype]: http://freetype.org
[codegen tour]: https://github.com/googlefonts/fontations/blob/main/docs/codegen-tour.md
[NameString]: tables::name::NameString
[table-directory]: https://learn.microsoft.com/en-us/typography/opentype/spec/otff#table-directory

## Modules

### [`read_fonts`](read_fonts.md)

*1 enum, 1 macro, 5 modules, 5 structs*

### [`FontRef`](FontRef.md)

*1 function*

### [`array`](array.md)

*2 structs*

### [`collections`](collections.md)

*1 module*

### [`collections::int_set`](collections/int_set.md)

*1 module, 1 trait, 2 structs*

### [`collections::int_set::IntSet`](collections/int_set/IntSet.md)

*2 functions*

### [`collections::int_set::bitset`](collections/int_set/bitset.md)

*1 struct*

### [`collections::int_set::sparse_bit_set`](collections/int_set/sparse_bit_set.md)

*1 function, 1 struct*

### [`collections::range_set`](collections/range_set.md)

*1 struct, 1 trait*

### [`font_data`](font_data.md)

*1 struct*

### [`model`](model.md)

*1 module*

### [`model::font`](model/font.md)

*1 enum, 1 struct*

### [`model::font::blob`](model/font/blob.md)

*1 enum*

### [`model::font::format`](model/font/format.md)

*1 enum*

### [`model::font::instance`](model/font/instance.md)

*1 type alias, 4 structs*

### [`model::font::source`](model/font/source.md)

*1 enum*

### [`model::font::tables`](model/font/tables.md)

*2 structs*

### [`model::pen`](model/pen.md)

*1 enum, 1 trait, 3 structs*

### [`offset`](offset.md)

*3 traits*

### [`offset_array`](offset_array.md)

*2 structs*

### [`ps`](ps.md)

*9 modules*

### [`ps::cff`](ps/cff.md)

*9 modules*

### [`ps::cff::blend`](ps/cff/blend.md)

*1 struct*

### [`ps::cff::charset`](ps/cff/charset.md)

*1 enum, 2 structs*

### [`ps::cff::dict`](ps/cff/dict.md)

*2 functions, 3 enums*

### [`ps::cff::encoding`](ps/cff/encoding.md)

*2 enums*

### [`ps::cff::font`](ps/cff/font.md)

*4 structs*

### [`ps::cff::font::CffFontRef`](ps/cff/font/CffFontRef.md)

*3 functions*

### [`ps::cff::index`](ps/cff/index.md)

*1 enum*

### [`ps::cff::stack`](ps/cff/stack.md)

*1 enum, 1 struct*

### [`ps::cff::v1`](ps/cff/v1.md)

*15 structs, 2 enums*

### [`ps::cff::v2`](ps/cff/v2.md)

*3 structs*

### [`ps::charmap`](ps/charmap.md)

*2 structs*

### [`ps::cs`](ps/cs.md)

*1 constant, 1 enum, 1 function, 2 structs, 2 traits*

### [`ps::encoding`](ps/encoding.md)

*1 enum*

### [`ps::error`](ps/error.md)

*1 enum*

### [`ps::hinting`](ps/hinting.md)

*2 constants, 3 structs*

### [`ps::num`](ps/num.md)

*1 struct*

### [`ps::string`](ps/string.md)

*1 constant, 1 struct*

### [`ps::transform`](ps/transform.md)

*1 function, 1 type alias, 2 structs*

### [`ps::type1`](ps/type1.md)

*2 structs*

### [`read`](read.md)

*1 enum, 5 traits*

### [`table_provider`](table_provider.md)

*2 traits*

### [`table_ref`](table_ref.md)

*1 trait*

### [`tables`](tables.md)

*1 function, 51 modules*

### [`tables::aat`](tables/aat.md)

*1 enum, 1 module, 1 trait, 19 structs, 3 type aliases*

### [`tables::aat::StateHeader`](tables/aat/StateHeader.md)

*3 functions*

### [`tables::aat::StxHeader`](tables/aat/StxHeader.md)

*3 functions*

### [`tables::aat::class`](tables/aat/class.md)

*3 constants*

### [`tables::ankr`](tables/ankr.md)

*3 structs*

### [`tables::ankr::Ankr`](tables/ankr/Ankr.md)

*1 function*

### [`tables::avar`](tables/avar.md)

*3 structs*

### [`tables::avar::Avar`](tables/avar/Avar.md)

*2 functions*

### [`tables::base`](tables/base.md)

*1 enum, 13 structs*

### [`tables::base::Axis`](tables/base/Axis.md)

*2 functions*

### [`tables::base::Base`](tables/base/Base.md)

*3 functions*

### [`tables::base::BaseCoordFormat3`](tables/base/BaseCoordFormat3.md)

*1 function*

### [`tables::base::BaseScript`](tables/base/BaseScript.md)

*2 functions*

### [`tables::base::BaseValues`](tables/base/BaseValues.md)

*1 function*

### [`tables::base::MinMax`](tables/base/MinMax.md)

*2 functions*

### [`tables::bitmap`](tables/bitmap.md)

*16 structs, 4 enums*

### [`tables::cbdt`](tables/cbdt.md)

*1 struct*

### [`tables::cblc`](tables/cblc.md)

*1 struct*

### [`tables::cmap`](tables/cmap.md)

*26 structs, 4 enums*

### [`tables::cmap::Cmap`](tables/cmap/Cmap.md)

*1 function*

### [`tables::cmap::Cmap12`](tables/cmap/Cmap12.md)

*1 function*

### [`tables::cmap::Cmap13`](tables/cmap/Cmap13.md)

*1 function*

### [`tables::cmap::CmapSubtable`](tables/cmap/CmapSubtable.md)

*1 function*

### [`tables::colr`](tables/colr.md)

*1 type alias, 4 enums, 50 structs*

### [`tables::colr::Colr`](tables/colr/Colr.md)

*8 functions*

### [`tables::colr::LayerList`](tables/colr/LayerList.md)

*1 function*

### [`tables::colr::PaintComposite`](tables/colr/PaintComposite.md)

*2 functions*

### [`tables::colr::PaintGlyph`](tables/colr/PaintGlyph.md)

*1 function*

### [`tables::colr::PaintLinearGradient`](tables/colr/PaintLinearGradient.md)

*1 function*

### [`tables::colr::PaintRadialGradient`](tables/colr/PaintRadialGradient.md)

*1 function*

### [`tables::colr::PaintRotate`](tables/colr/PaintRotate.md)

*1 function*

### [`tables::colr::PaintRotateAroundCenter`](tables/colr/PaintRotateAroundCenter.md)

*1 function*

### [`tables::colr::PaintScale`](tables/colr/PaintScale.md)

*1 function*

### [`tables::colr::PaintScaleAroundCenter`](tables/colr/PaintScaleAroundCenter.md)

*1 function*

### [`tables::colr::PaintScaleUniform`](tables/colr/PaintScaleUniform.md)

*1 function*

### [`tables::colr::PaintScaleUniformAroundCenter`](tables/colr/PaintScaleUniformAroundCenter.md)

*1 function*

### [`tables::colr::PaintSkew`](tables/colr/PaintSkew.md)

*1 function*

### [`tables::colr::PaintSkewAroundCenter`](tables/colr/PaintSkewAroundCenter.md)

*1 function*

### [`tables::colr::PaintSweepGradient`](tables/colr/PaintSweepGradient.md)

*1 function*

### [`tables::colr::PaintTransform`](tables/colr/PaintTransform.md)

*2 functions*

### [`tables::colr::PaintTranslate`](tables/colr/PaintTranslate.md)

*1 function*

### [`tables::colr::PaintVarLinearGradient`](tables/colr/PaintVarLinearGradient.md)

*1 function*

### [`tables::colr::PaintVarRadialGradient`](tables/colr/PaintVarRadialGradient.md)

*1 function*

### [`tables::colr::PaintVarRotate`](tables/colr/PaintVarRotate.md)

*1 function*

### [`tables::colr::PaintVarRotateAroundCenter`](tables/colr/PaintVarRotateAroundCenter.md)

*1 function*

### [`tables::colr::PaintVarScale`](tables/colr/PaintVarScale.md)

*1 function*

### [`tables::colr::PaintVarScaleAroundCenter`](tables/colr/PaintVarScaleAroundCenter.md)

*1 function*

### [`tables::colr::PaintVarScaleUniform`](tables/colr/PaintVarScaleUniform.md)

*1 function*

### [`tables::colr::PaintVarScaleUniformAroundCenter`](tables/colr/PaintVarScaleUniformAroundCenter.md)

*1 function*

### [`tables::colr::PaintVarSkew`](tables/colr/PaintVarSkew.md)

*1 function*

### [`tables::colr::PaintVarSkewAroundCenter`](tables/colr/PaintVarSkewAroundCenter.md)

*1 function*

### [`tables::colr::PaintVarSweepGradient`](tables/colr/PaintVarSweepGradient.md)

*1 function*

### [`tables::colr::PaintVarTransform`](tables/colr/PaintVarTransform.md)

*2 functions*

### [`tables::colr::PaintVarTranslate`](tables/colr/PaintVarTranslate.md)

*1 function*

### [`tables::cpal`](tables/cpal.md)

*3 structs*

### [`tables::cpal::Cpal`](tables/cpal/Cpal.md)

*4 functions*

### [`tables::cvar`](tables/cvar.md)

*1 type alias, 2 structs*

### [`tables::cvar::Cvar`](tables/cvar/Cvar.md)

*1 function*

### [`tables::dsig`](tables/dsig.md)

*4 structs*

### [`tables::ebdt`](tables/ebdt.md)

*1 struct*

### [`tables::eblc`](tables/eblc.md)

*1 struct*

### [`tables::feat`](tables/feat.md)

*4 structs*

### [`tables::fvar`](tables/fvar.md)

*3 structs*

### [`tables::fvar::Fvar`](tables/fvar/Fvar.md)

*1 function*

### [`tables::fvar::instance_record`](tables/fvar/instance_record.md)

*1 struct*

### [`tables::gasp`](tables/gasp.md)

*3 structs*

### [`tables::gdef`](tables/gdef.md)

*2 enums, 9 structs*

### [`tables::gdef::AttachList`](tables/gdef/AttachList.md)

*2 functions*

### [`tables::gdef::CaretValueFormat3`](tables/gdef/CaretValueFormat3.md)

*1 function*

### [`tables::gdef::Gdef`](tables/gdef/Gdef.md)

*6 functions*

### [`tables::gdef::LigCaretList`](tables/gdef/LigCaretList.md)

*2 functions*

### [`tables::gdef::LigGlyph`](tables/gdef/LigGlyph.md)

*1 function*

### [`tables::gdef::MarkGlyphSets`](tables/gdef/MarkGlyphSets.md)

*1 function*

### [`tables::glyf`](tables/glyf.md)

*1 module, 1 trait, 10 structs, 2 enums*

### [`tables::glyf::SimpleGlyph`](tables/glyf/SimpleGlyph.md)

*3 functions*

### [`tables::glyf::bytecode::decode`](tables/glyf/bytecode/decode.md)

*1 function, 2 structs*

### [`tables::glyf::bytecode::decode::Decoder`](tables/glyf/bytecode/decode/Decoder.md)

*1 function*

### [`tables::glyf::bytecode::instruction`](tables/glyf/bytecode/instruction.md)

*2 structs*

### [`tables::glyf::bytecode::opcode`](tables/glyf/bytecode/opcode.md)

*1 enum*

### [`tables::gpos`](tables/gpos.md)

*28 structs, 3 type aliases, 6 enums*

### [`tables::gpos::AnchorFormat3`](tables/gpos/AnchorFormat3.md)

*2 functions*

### [`tables::gpos::CursivePosFormat1`](tables/gpos/CursivePosFormat1.md)

*1 function*

### [`tables::gpos::ExtensionPosFormat1`](tables/gpos/ExtensionPosFormat1.md)

*1 function*

### [`tables::gpos::Gpos`](tables/gpos/Gpos.md)

*4 functions*

### [`tables::gpos::LigatureArray`](tables/gpos/LigatureArray.md)

*1 function*

### [`tables::gpos::MarkBasePosFormat1`](tables/gpos/MarkBasePosFormat1.md)

*4 functions*

### [`tables::gpos::MarkLigPosFormat1`](tables/gpos/MarkLigPosFormat1.md)

*4 functions*

### [`tables::gpos::MarkMarkPosFormat1`](tables/gpos/MarkMarkPosFormat1.md)

*4 functions*

### [`tables::gpos::PairPosFormat1`](tables/gpos/PairPosFormat1.md)

*2 functions*

### [`tables::gpos::PairPosFormat2`](tables/gpos/PairPosFormat2.md)

*5 functions*

### [`tables::gpos::SinglePosFormat1`](tables/gpos/SinglePosFormat1.md)

*1 function*

### [`tables::gpos::SinglePosFormat2`](tables/gpos/SinglePosFormat2.md)

*1 function*

### [`tables::gpos::value_record`](tables/gpos/value_record.md)

*3 structs*

### [`tables::gsub`](tables/gsub.md)

*12 structs, 3 type aliases, 4 enums*

### [`tables::gsub::AlternateSubstFormat1`](tables/gsub/AlternateSubstFormat1.md)

*2 functions*

### [`tables::gsub::ExtensionSubstFormat1`](tables/gsub/ExtensionSubstFormat1.md)

*1 function*

### [`tables::gsub::Gsub`](tables/gsub/Gsub.md)

*4 functions*

### [`tables::gsub::LigatureSet`](tables/gsub/LigatureSet.md)

*1 function*

### [`tables::gsub::LigatureSubstFormat1`](tables/gsub/LigatureSubstFormat1.md)

*2 functions*

### [`tables::gsub::MultipleSubstFormat1`](tables/gsub/MultipleSubstFormat1.md)

*2 functions*

### [`tables::gsub::ReverseChainSingleSubstFormat1`](tables/gsub/ReverseChainSingleSubstFormat1.md)

*3 functions*

### [`tables::gsub::SingleSubstFormat1`](tables/gsub/SingleSubstFormat1.md)

*1 function*

### [`tables::gsub::SingleSubstFormat2`](tables/gsub/SingleSubstFormat2.md)

*1 function*

### [`tables::gvar`](tables/gvar.md)

*1 type alias, 6 structs*

### [`tables::gvar::GlyphVariationDataHeader`](tables/gvar/GlyphVariationDataHeader.md)

*1 function*

### [`tables::gvar::Gvar`](tables/gvar/Gvar.md)

*1 function*

### [`tables::hdmx`](tables/hdmx.md)

*2 structs*

### [`tables::head`](tables/head.md)

*3 structs*

### [`tables::hhea`](tables/hhea.md)

*1 struct*

### [`tables::hmtx`](tables/hmtx.md)

*2 structs*

### [`tables::hvar`](tables/hvar.md)

*1 struct*

### [`tables::hvar::Hvar`](tables/hvar/Hvar.md)

*4 functions*

### [`tables::kern`](tables/kern.md)

*3 enums, 8 structs*

### [`tables::kerx`](tables/kerx.md)

*3 enums, 7 structs*

### [`tables::layout`](tables/layout.md)

*1 trait, 47 structs, 9 enums*

### [`tables::layout::ChainedClassSequenceRuleSet`](tables/layout/ChainedClassSequenceRuleSet.md)

*1 function*

### [`tables::layout::ChainedSequenceContextFormat1`](tables/layout/ChainedSequenceContextFormat1.md)

*2 functions*

### [`tables::layout::ChainedSequenceContextFormat2`](tables/layout/ChainedSequenceContextFormat2.md)

*5 functions*

### [`tables::layout::ChainedSequenceContextFormat3`](tables/layout/ChainedSequenceContextFormat3.md)

*3 functions*

### [`tables::layout::ChainedSequenceRuleSet`](tables/layout/ChainedSequenceRuleSet.md)

*1 function*

### [`tables::layout::ClassSequenceRuleSet`](tables/layout/ClassSequenceRuleSet.md)

*1 function*

### [`tables::layout::ConditionFormat3`](tables/layout/ConditionFormat3.md)

*1 function*

### [`tables::layout::ConditionFormat4`](tables/layout/ConditionFormat4.md)

*1 function*

### [`tables::layout::ConditionFormat5`](tables/layout/ConditionFormat5.md)

*1 function*

### [`tables::layout::ConditionSet`](tables/layout/ConditionSet.md)

*1 function*

### [`tables::layout::Feature`](tables/layout/Feature.md)

*1 function*

### [`tables::layout::Lookup`](tables/layout/Lookup.md)

*1 function*

### [`tables::layout::LookupList`](tables/layout/LookupList.md)

*1 function*

### [`tables::layout::Script`](tables/layout/Script.md)

*1 function*

### [`tables::layout::ScriptList`](tables/layout/ScriptList.md)

*1 function*

### [`tables::layout::SequenceContextFormat1`](tables/layout/SequenceContextFormat1.md)

*2 functions*

### [`tables::layout::SequenceContextFormat2`](tables/layout/SequenceContextFormat2.md)

*3 functions*

### [`tables::layout::SequenceContextFormat3`](tables/layout/SequenceContextFormat3.md)

*1 function*

### [`tables::layout::SequenceRuleSet`](tables/layout/SequenceRuleSet.md)

*1 function*

### [`tables::layout::closure`](tables/layout/closure.md)

*1 trait*

### [`tables::layout::lookup_flag`](tables/layout/lookup_flag.md)

*1 struct*

### [`tables::layout::script`](tables/layout/script.md)

*2 structs*

### [`tables::layout::script::ScriptTags`](tables/layout/script/ScriptTags.md)

*1 function*

### [`tables::loca`](tables/loca.md)

*1 enum*

### [`tables::ltag`](tables/ltag.md)

*2 structs*

### [`tables::maxp`](tables/maxp.md)

*1 struct*

### [`tables::meta`](tables/meta.md)

*1 enum, 2 constants, 3 structs*

### [`tables::morx`](tables/morx.md)

*1 enum, 9 structs*

### [`tables::mvar`](tables/mvar.md)

*1 module, 2 structs*

### [`tables::mvar::Mvar`](tables/mvar/Mvar.md)

*1 function*

### [`tables::mvar::tags`](tables/mvar/tags.md)

*38 constants*

### [`tables::name`](tables/name.md)

*1 enum, 6 structs*

### [`tables::name::Name`](tables/name/Name.md)

*1 function*

### [`tables::os2`](tables/os2.md)

*1 static, 2 structs*

### [`tables::post`](tables/post.md)

*1 static, 2 structs*

### [`tables::sbix`](tables/sbix.md)

*4 structs*

### [`tables::sbix::Sbix`](tables/sbix/Sbix.md)

*1 function*

### [`tables::stat`](tables/stat.md)

*1 enum, 9 structs*

### [`tables::stat::AxisValueArray`](tables/stat/AxisValueArray.md)

*1 function*

### [`tables::stat::Stat`](tables/stat/Stat.md)

*2 functions*

### [`tables::svg`](tables/svg.md)

*3 structs*

### [`tables::svg::Svg`](tables/svg/Svg.md)

*1 function*

### [`tables::trak`](tables/trak.md)

*3 structs*

### [`tables::trak::Trak`](tables/trak/Trak.md)

*2 functions*

### [`tables::varc`](tables/varc.md)

*11 structs*

### [`tables::varc::ConditionList`](tables/varc/ConditionList.md)

*1 function*

### [`tables::varc::MultiItemVariationData`](tables/varc/MultiItemVariationData.md)

*1 function*

### [`tables::varc::MultiItemVariationStore`](tables/varc/MultiItemVariationStore.md)

*2 functions*

### [`tables::varc::SparseVariationRegionList`](tables/varc/SparseVariationRegionList.md)

*1 function*

### [`tables::varc::Varc`](tables/varc/Varc.md)

*6 functions*

### [`tables::variations`](tables/variations.md)

*1 constant, 2 enums, 2 traits, 24 structs*

### [`tables::variations::ItemVariationStore`](tables/variations/ItemVariationStore.md)

*2 functions*

### [`tables::variations::TupleVariation`](tables/variations/TupleVariation.md)

*2 functions*

### [`tables::vhea`](tables/vhea.md)

*1 struct*

### [`tables::vmtx`](tables/vmtx.md)

*1 struct*

### [`tables::vorg`](tables/vorg.md)

*2 structs*

### [`tables::vvar`](tables/vvar.md)

*1 struct*

### [`tables::vvar::Vvar`](tables/vvar/Vvar.md)

*5 functions*

