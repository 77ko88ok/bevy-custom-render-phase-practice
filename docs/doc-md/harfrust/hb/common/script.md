**harfrust > hb > common > script**

# Module: hb::common::script

## Contents

**Constants**

- [`ADLAM`](#adlam)
- [`AHOM`](#ahom)
- [`ANATOLIAN_HIEROGLYPHS`](#anatolian_hieroglyphs)
- [`ARABIC`](#arabic)
- [`ARMENIAN`](#armenian)
- [`AVESTAN`](#avestan)
- [`BALINESE`](#balinese)
- [`BAMUM`](#bamum)
- [`BASSA_VAH`](#bassa_vah)
- [`BATAK`](#batak)
- [`BENGALI`](#bengali)
- [`BERIA_ERFE`](#beria_erfe)
- [`BHAIKSUKI`](#bhaiksuki)
- [`BOPOMOFO`](#bopomofo)
- [`BRAHMI`](#brahmi)
- [`BRAILLE`](#braille)
- [`BUGINESE`](#buginese)
- [`BUHID`](#buhid)
- [`CANADIAN_SYLLABICS`](#canadian_syllabics)
- [`CARIAN`](#carian)
- [`CAUCASIAN_ALBANIAN`](#caucasian_albanian)
- [`CHAKMA`](#chakma)
- [`CHAM`](#cham)
- [`CHEROKEE`](#cherokee)
- [`CHORASMIAN`](#chorasmian)
- [`COMMON`](#common)
- [`COPTIC`](#coptic)
- [`CUNEIFORM`](#cuneiform)
- [`CYPRIOT`](#cypriot)
- [`CYPRO_MINOAN`](#cypro_minoan)
- [`CYRILLIC`](#cyrillic)
- [`DESERET`](#deseret)
- [`DEVANAGARI`](#devanagari)
- [`DIVES_AKURU`](#dives_akuru)
- [`DOGRA`](#dogra)
- [`DUPLOYAN`](#duployan)
- [`EGYPTIAN_HIEROGLYPHS`](#egyptian_hieroglyphs)
- [`ELBASAN`](#elbasan)
- [`ELYMAIC`](#elymaic)
- [`ETHIOPIC`](#ethiopic)
- [`GARAY`](#garay)
- [`GEORGIAN`](#georgian)
- [`GLAGOLITIC`](#glagolitic)
- [`GOTHIC`](#gothic)
- [`GRANTHA`](#grantha)
- [`GREEK`](#greek)
- [`GUJARATI`](#gujarati)
- [`GUNJALA_GONDI`](#gunjala_gondi)
- [`GURMUKHI`](#gurmukhi)
- [`GURUNG_KHEMA`](#gurung_khema)
- [`HAN`](#han)
- [`HANGUL`](#hangul)
- [`HANIFI_ROHINGYA`](#hanifi_rohingya)
- [`HANUNOO`](#hanunoo)
- [`HATRAN`](#hatran)
- [`HEBREW`](#hebrew)
- [`HIRAGANA`](#hiragana)
- [`IMPERIAL_ARAMAIC`](#imperial_aramaic)
- [`INHERITED`](#inherited)
- [`INSCRIPTIONAL_PAHLAVI`](#inscriptional_pahlavi)
- [`INSCRIPTIONAL_PARTHIAN`](#inscriptional_parthian)
- [`JAVANESE`](#javanese)
- [`KAITHI`](#kaithi)
- [`KANNADA`](#kannada)
- [`KATAKANA`](#katakana)
- [`KAWI`](#kawi)
- [`KAYAH_LI`](#kayah_li)
- [`KHAROSHTHI`](#kharoshthi)
- [`KHITAN_SMALL_SCRIPT`](#khitan_small_script)
- [`KHMER`](#khmer)
- [`KHOJKI`](#khojki)
- [`KHUDAWADI`](#khudawadi)
- [`KIRAT_RAI`](#kirat_rai)
- [`LAO`](#lao)
- [`LATIN`](#latin)
- [`LEPCHA`](#lepcha)
- [`LIMBU`](#limbu)
- [`LINEAR_A`](#linear_a)
- [`LINEAR_B`](#linear_b)
- [`LISU`](#lisu)
- [`LYCIAN`](#lycian)
- [`LYDIAN`](#lydian)
- [`MAHAJANI`](#mahajani)
- [`MAKASAR`](#makasar)
- [`MALAYALAM`](#malayalam)
- [`MANDAIC`](#mandaic)
- [`MANICHAEAN`](#manichaean)
- [`MARCHEN`](#marchen)
- [`MASARAM_GONDI`](#masaram_gondi)
- [`MATH`](#math)
- [`MEDEFAIDRIN`](#medefaidrin)
- [`MEETEI_MAYEK`](#meetei_mayek)
- [`MENDE_KIKAKUI`](#mende_kikakui)
- [`MEROITIC_CURSIVE`](#meroitic_cursive)
- [`MEROITIC_HIEROGLYPHS`](#meroitic_hieroglyphs)
- [`MIAO`](#miao)
- [`MODI`](#modi)
- [`MONGOLIAN`](#mongolian)
- [`MRO`](#mro)
- [`MULTANI`](#multani)
- [`MYANMAR`](#myanmar)
- [`MYANMAR_ZAWGYI`](#myanmar_zawgyi)
- [`NABATAEAN`](#nabataean)
- [`NAG_MUNDARI`](#nag_mundari)
- [`NANDINAGARI`](#nandinagari)
- [`NEWA`](#newa)
- [`NEW_TAI_LUE`](#new_tai_lue)
- [`NKO`](#nko)
- [`NUSHU`](#nushu)
- [`NYIAKENG_PUACHUE_HMONG`](#nyiakeng_puachue_hmong)
- [`OGHAM`](#ogham)
- [`OLD_HUNGARIAN`](#old_hungarian)
- [`OLD_ITALIC`](#old_italic)
- [`OLD_NORTH_ARABIAN`](#old_north_arabian)
- [`OLD_PERMIC`](#old_permic)
- [`OLD_PERSIAN`](#old_persian)
- [`OLD_SOGDIAN`](#old_sogdian)
- [`OLD_SOUTH_ARABIAN`](#old_south_arabian)
- [`OLD_TURKIC`](#old_turkic)
- [`OLD_UYGHUR`](#old_uyghur)
- [`OL_CHIKI`](#ol_chiki)
- [`OL_ONAL`](#ol_onal)
- [`ORIYA`](#oriya)
- [`OSAGE`](#osage)
- [`OSMANYA`](#osmanya)
- [`PAHAWH_HMONG`](#pahawh_hmong)
- [`PALMYRENE`](#palmyrene)
- [`PAU_CIN_HAU`](#pau_cin_hau)
- [`PHAGS_PA`](#phags_pa)
- [`PHOENICIAN`](#phoenician)
- [`PSALTER_PAHLAVI`](#psalter_pahlavi)
- [`REJANG`](#rejang)
- [`RUNIC`](#runic)
- [`SAMARITAN`](#samaritan)
- [`SAURASHTRA`](#saurashtra)
- [`SHARADA`](#sharada)
- [`SHAVIAN`](#shavian)
- [`SIDDHAM`](#siddham)
- [`SIDETIC`](#sidetic)
- [`SIGNWRITING`](#signwriting)
- [`SINHALA`](#sinhala)
- [`SOGDIAN`](#sogdian)
- [`SORA_SOMPENG`](#sora_sompeng)
- [`SOYOMBO`](#soyombo)
- [`SUNDANESE`](#sundanese)
- [`SUNUWAR`](#sunuwar)
- [`SYLOTI_NAGRI`](#syloti_nagri)
- [`SYRIAC`](#syriac)
- [`TAGALOG`](#tagalog)
- [`TAGBANWA`](#tagbanwa)
- [`TAI_LE`](#tai_le)
- [`TAI_THAM`](#tai_tham)
- [`TAI_VIET`](#tai_viet)
- [`TAI_YO`](#tai_yo)
- [`TAKRI`](#takri)
- [`TAMIL`](#tamil)
- [`TANGSA`](#tangsa)
- [`TANGUT`](#tangut)
- [`TELUGU`](#telugu)
- [`THAANA`](#thaana)
- [`THAI`](#thai)
- [`TIBETAN`](#tibetan)
- [`TIFINAGH`](#tifinagh)
- [`TIRHUTA`](#tirhuta)
- [`TODHRI`](#todhri)
- [`TOLONG_SIKI`](#tolong_siki)
- [`TOTO`](#toto)
- [`TULU_TIGALARI`](#tulu_tigalari)
- [`UGARITIC`](#ugaritic)
- [`UNKNOWN`](#unknown)
- [`VAI`](#vai)
- [`VITHKUQI`](#vithkuqi)
- [`WANCHO`](#wancho)
- [`WARANG_CITI`](#warang_citi)
- [`YEZIDI`](#yezidi)
- [`YI`](#yi)
- [`ZANABAZAR_SQUARE`](#zanabazar_square)

---

## harfrust::hb::common::script::ADLAM

*Constant*: `crate::Script`



## harfrust::hb::common::script::AHOM

*Constant*: `crate::Script`



## harfrust::hb::common::script::ANATOLIAN_HIEROGLYPHS

*Constant*: `crate::Script`



## harfrust::hb::common::script::ARABIC

*Constant*: `crate::Script`



## harfrust::hb::common::script::ARMENIAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::AVESTAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::BALINESE

*Constant*: `crate::Script`



## harfrust::hb::common::script::BAMUM

*Constant*: `crate::Script`



## harfrust::hb::common::script::BASSA_VAH

*Constant*: `crate::Script`



## harfrust::hb::common::script::BATAK

*Constant*: `crate::Script`



## harfrust::hb::common::script::BENGALI

*Constant*: `crate::Script`



## harfrust::hb::common::script::BERIA_ERFE

*Constant*: `crate::Script`



## harfrust::hb::common::script::BHAIKSUKI

*Constant*: `crate::Script`



## harfrust::hb::common::script::BOPOMOFO

*Constant*: `crate::Script`



## harfrust::hb::common::script::BRAHMI

*Constant*: `crate::Script`



## harfrust::hb::common::script::BRAILLE

*Constant*: `crate::Script`



## harfrust::hb::common::script::BUGINESE

*Constant*: `crate::Script`



## harfrust::hb::common::script::BUHID

*Constant*: `crate::Script`



## harfrust::hb::common::script::CANADIAN_SYLLABICS

*Constant*: `crate::Script`



## harfrust::hb::common::script::CARIAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::CAUCASIAN_ALBANIAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::CHAKMA

*Constant*: `crate::Script`



## harfrust::hb::common::script::CHAM

*Constant*: `crate::Script`



## harfrust::hb::common::script::CHEROKEE

*Constant*: `crate::Script`



## harfrust::hb::common::script::CHORASMIAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::COMMON

*Constant*: `crate::Script`



## harfrust::hb::common::script::COPTIC

*Constant*: `crate::Script`



## harfrust::hb::common::script::CUNEIFORM

*Constant*: `crate::Script`



## harfrust::hb::common::script::CYPRIOT

*Constant*: `crate::Script`



## harfrust::hb::common::script::CYPRO_MINOAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::CYRILLIC

*Constant*: `crate::Script`



## harfrust::hb::common::script::DESERET

*Constant*: `crate::Script`



## harfrust::hb::common::script::DEVANAGARI

*Constant*: `crate::Script`



## harfrust::hb::common::script::DIVES_AKURU

*Constant*: `crate::Script`



## harfrust::hb::common::script::DOGRA

*Constant*: `crate::Script`



## harfrust::hb::common::script::DUPLOYAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::EGYPTIAN_HIEROGLYPHS

*Constant*: `crate::Script`



## harfrust::hb::common::script::ELBASAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::ELYMAIC

*Constant*: `crate::Script`



## harfrust::hb::common::script::ETHIOPIC

*Constant*: `crate::Script`



## harfrust::hb::common::script::GARAY

*Constant*: `crate::Script`



## harfrust::hb::common::script::GEORGIAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::GLAGOLITIC

*Constant*: `crate::Script`



## harfrust::hb::common::script::GOTHIC

*Constant*: `crate::Script`



## harfrust::hb::common::script::GRANTHA

*Constant*: `crate::Script`



## harfrust::hb::common::script::GREEK

*Constant*: `crate::Script`



## harfrust::hb::common::script::GUJARATI

*Constant*: `crate::Script`



## harfrust::hb::common::script::GUNJALA_GONDI

*Constant*: `crate::Script`



## harfrust::hb::common::script::GURMUKHI

*Constant*: `crate::Script`



## harfrust::hb::common::script::GURUNG_KHEMA

*Constant*: `crate::Script`



## harfrust::hb::common::script::HAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::HANGUL

*Constant*: `crate::Script`



## harfrust::hb::common::script::HANIFI_ROHINGYA

*Constant*: `crate::Script`



## harfrust::hb::common::script::HANUNOO

*Constant*: `crate::Script`



## harfrust::hb::common::script::HATRAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::HEBREW

*Constant*: `crate::Script`



## harfrust::hb::common::script::HIRAGANA

*Constant*: `crate::Script`



## harfrust::hb::common::script::IMPERIAL_ARAMAIC

*Constant*: `crate::Script`



## harfrust::hb::common::script::INHERITED

*Constant*: `crate::Script`



## harfrust::hb::common::script::INSCRIPTIONAL_PAHLAVI

*Constant*: `crate::Script`



## harfrust::hb::common::script::INSCRIPTIONAL_PARTHIAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::JAVANESE

*Constant*: `crate::Script`



## harfrust::hb::common::script::KAITHI

*Constant*: `crate::Script`



## harfrust::hb::common::script::KANNADA

*Constant*: `crate::Script`



## harfrust::hb::common::script::KATAKANA

*Constant*: `crate::Script`



## harfrust::hb::common::script::KAWI

*Constant*: `crate::Script`



## harfrust::hb::common::script::KAYAH_LI

*Constant*: `crate::Script`



## harfrust::hb::common::script::KHAROSHTHI

*Constant*: `crate::Script`



## harfrust::hb::common::script::KHITAN_SMALL_SCRIPT

*Constant*: `crate::Script`



## harfrust::hb::common::script::KHMER

*Constant*: `crate::Script`



## harfrust::hb::common::script::KHOJKI

*Constant*: `crate::Script`



## harfrust::hb::common::script::KHUDAWADI

*Constant*: `crate::Script`



## harfrust::hb::common::script::KIRAT_RAI

*Constant*: `crate::Script`



## harfrust::hb::common::script::LAO

*Constant*: `crate::Script`



## harfrust::hb::common::script::LATIN

*Constant*: `crate::Script`



## harfrust::hb::common::script::LEPCHA

*Constant*: `crate::Script`



## harfrust::hb::common::script::LIMBU

*Constant*: `crate::Script`



## harfrust::hb::common::script::LINEAR_A

*Constant*: `crate::Script`



## harfrust::hb::common::script::LINEAR_B

*Constant*: `crate::Script`



## harfrust::hb::common::script::LISU

*Constant*: `crate::Script`



## harfrust::hb::common::script::LYCIAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::LYDIAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::MAHAJANI

*Constant*: `crate::Script`



## harfrust::hb::common::script::MAKASAR

*Constant*: `crate::Script`



## harfrust::hb::common::script::MALAYALAM

*Constant*: `crate::Script`



## harfrust::hb::common::script::MANDAIC

*Constant*: `crate::Script`



## harfrust::hb::common::script::MANICHAEAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::MARCHEN

*Constant*: `crate::Script`



## harfrust::hb::common::script::MASARAM_GONDI

*Constant*: `crate::Script`



## harfrust::hb::common::script::MATH

*Constant*: `crate::Script`



## harfrust::hb::common::script::MEDEFAIDRIN

*Constant*: `crate::Script`



## harfrust::hb::common::script::MEETEI_MAYEK

*Constant*: `crate::Script`



## harfrust::hb::common::script::MENDE_KIKAKUI

*Constant*: `crate::Script`



## harfrust::hb::common::script::MEROITIC_CURSIVE

*Constant*: `crate::Script`



## harfrust::hb::common::script::MEROITIC_HIEROGLYPHS

*Constant*: `crate::Script`



## harfrust::hb::common::script::MIAO

*Constant*: `crate::Script`



## harfrust::hb::common::script::MODI

*Constant*: `crate::Script`



## harfrust::hb::common::script::MONGOLIAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::MRO

*Constant*: `crate::Script`



## harfrust::hb::common::script::MULTANI

*Constant*: `crate::Script`



## harfrust::hb::common::script::MYANMAR

*Constant*: `crate::Script`



## harfrust::hb::common::script::MYANMAR_ZAWGYI

*Constant*: `crate::Script`



## harfrust::hb::common::script::NABATAEAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::NAG_MUNDARI

*Constant*: `crate::Script`



## harfrust::hb::common::script::NANDINAGARI

*Constant*: `crate::Script`



## harfrust::hb::common::script::NEWA

*Constant*: `crate::Script`



## harfrust::hb::common::script::NEW_TAI_LUE

*Constant*: `crate::Script`



## harfrust::hb::common::script::NKO

*Constant*: `crate::Script`



## harfrust::hb::common::script::NUSHU

*Constant*: `crate::Script`



## harfrust::hb::common::script::NYIAKENG_PUACHUE_HMONG

*Constant*: `crate::Script`



## harfrust::hb::common::script::OGHAM

*Constant*: `crate::Script`



## harfrust::hb::common::script::OLD_HUNGARIAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::OLD_ITALIC

*Constant*: `crate::Script`



## harfrust::hb::common::script::OLD_NORTH_ARABIAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::OLD_PERMIC

*Constant*: `crate::Script`



## harfrust::hb::common::script::OLD_PERSIAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::OLD_SOGDIAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::OLD_SOUTH_ARABIAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::OLD_TURKIC

*Constant*: `crate::Script`



## harfrust::hb::common::script::OLD_UYGHUR

*Constant*: `crate::Script`



## harfrust::hb::common::script::OL_CHIKI

*Constant*: `crate::Script`



## harfrust::hb::common::script::OL_ONAL

*Constant*: `crate::Script`



## harfrust::hb::common::script::ORIYA

*Constant*: `crate::Script`



## harfrust::hb::common::script::OSAGE

*Constant*: `crate::Script`



## harfrust::hb::common::script::OSMANYA

*Constant*: `crate::Script`



## harfrust::hb::common::script::PAHAWH_HMONG

*Constant*: `crate::Script`



## harfrust::hb::common::script::PALMYRENE

*Constant*: `crate::Script`



## harfrust::hb::common::script::PAU_CIN_HAU

*Constant*: `crate::Script`



## harfrust::hb::common::script::PHAGS_PA

*Constant*: `crate::Script`



## harfrust::hb::common::script::PHOENICIAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::PSALTER_PAHLAVI

*Constant*: `crate::Script`



## harfrust::hb::common::script::REJANG

*Constant*: `crate::Script`



## harfrust::hb::common::script::RUNIC

*Constant*: `crate::Script`



## harfrust::hb::common::script::SAMARITAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::SAURASHTRA

*Constant*: `crate::Script`



## harfrust::hb::common::script::SHARADA

*Constant*: `crate::Script`



## harfrust::hb::common::script::SHAVIAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::SIDDHAM

*Constant*: `crate::Script`



## harfrust::hb::common::script::SIDETIC

*Constant*: `crate::Script`



## harfrust::hb::common::script::SIGNWRITING

*Constant*: `crate::Script`



## harfrust::hb::common::script::SINHALA

*Constant*: `crate::Script`



## harfrust::hb::common::script::SOGDIAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::SORA_SOMPENG

*Constant*: `crate::Script`



## harfrust::hb::common::script::SOYOMBO

*Constant*: `crate::Script`



## harfrust::hb::common::script::SUNDANESE

*Constant*: `crate::Script`



## harfrust::hb::common::script::SUNUWAR

*Constant*: `crate::Script`



## harfrust::hb::common::script::SYLOTI_NAGRI

*Constant*: `crate::Script`



## harfrust::hb::common::script::SYRIAC

*Constant*: `crate::Script`



## harfrust::hb::common::script::TAGALOG

*Constant*: `crate::Script`



## harfrust::hb::common::script::TAGBANWA

*Constant*: `crate::Script`



## harfrust::hb::common::script::TAI_LE

*Constant*: `crate::Script`



## harfrust::hb::common::script::TAI_THAM

*Constant*: `crate::Script`



## harfrust::hb::common::script::TAI_VIET

*Constant*: `crate::Script`



## harfrust::hb::common::script::TAI_YO

*Constant*: `crate::Script`



## harfrust::hb::common::script::TAKRI

*Constant*: `crate::Script`



## harfrust::hb::common::script::TAMIL

*Constant*: `crate::Script`



## harfrust::hb::common::script::TANGSA

*Constant*: `crate::Script`



## harfrust::hb::common::script::TANGUT

*Constant*: `crate::Script`



## harfrust::hb::common::script::TELUGU

*Constant*: `crate::Script`



## harfrust::hb::common::script::THAANA

*Constant*: `crate::Script`



## harfrust::hb::common::script::THAI

*Constant*: `crate::Script`



## harfrust::hb::common::script::TIBETAN

*Constant*: `crate::Script`



## harfrust::hb::common::script::TIFINAGH

*Constant*: `crate::Script`



## harfrust::hb::common::script::TIRHUTA

*Constant*: `crate::Script`



## harfrust::hb::common::script::TODHRI

*Constant*: `crate::Script`



## harfrust::hb::common::script::TOLONG_SIKI

*Constant*: `crate::Script`



## harfrust::hb::common::script::TOTO

*Constant*: `crate::Script`



## harfrust::hb::common::script::TULU_TIGALARI

*Constant*: `crate::Script`



## harfrust::hb::common::script::UGARITIC

*Constant*: `crate::Script`



## harfrust::hb::common::script::UNKNOWN

*Constant*: `crate::Script`



## harfrust::hb::common::script::VAI

*Constant*: `crate::Script`



## harfrust::hb::common::script::VITHKUQI

*Constant*: `crate::Script`



## harfrust::hb::common::script::WANCHO

*Constant*: `crate::Script`



## harfrust::hb::common::script::WARANG_CITI

*Constant*: `crate::Script`



## harfrust::hb::common::script::YEZIDI

*Constant*: `crate::Script`



## harfrust::hb::common::script::YI

*Constant*: `crate::Script`



## harfrust::hb::common::script::ZANABAZAR_SQUARE

*Constant*: `crate::Script`



