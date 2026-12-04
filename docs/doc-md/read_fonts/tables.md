**read_fonts > tables**

# Module: tables

## Contents

**Modules**

- [`aat`](#aat) - Apple Advanced Typography common tables.
- [`ankr`](#ankr) - The [anchor point](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6ankr.html) table.
- [`avar`](#avar) - The [Axis Variations](https://docs.microsoft.com/en-us/typography/opentype/spec/avar) table
- [`base`](#base) - The [BASE](https://learn.microsoft.com/en-us/typography/opentype/spec/base) table
- [`bitmap`](#bitmap) - Common bitmap (EBLC/EBDT/CBLC/CBDT) types.
- [`cbdt`](#cbdt) - The [CBDT (Color Bitmap Data)](https://docs.microsoft.com/en-us/typography/opentype/spec/cbdt) table
- [`cblc`](#cblc) - The [CBLC (Color Bitmap Location)](https://docs.microsoft.com/en-us/typography/opentype/spec/cblc) table
- [`cff`](#cff) - The [CFF](https://learn.microsoft.com/en-us/typography/opentype/spec/cff) table
- [`cff2`](#cff2) - The [CFF2](https://learn.microsoft.com/en-us/typography/opentype/spec/cff2) table
- [`cmap`](#cmap) - The [cmap](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap) table
- [`colr`](#colr) - The [COLR](https://docs.microsoft.com/en-us/typography/opentype/spec/colr) table
- [`cpal`](#cpal) - The [CPAL](https://docs.microsoft.com/en-us/typography/opentype/spec/cpal) table
- [`cvar`](#cvar) - The [cvar (CVT Variations)](https://learn.microsoft.com/en-us/typography/opentype/spec/cvar)
- [`dsig`](#dsig) - The [DSIG](https://learn.microsoft.com/en-us/typography/opentype/spec/dsig) table
- [`ebdt`](#ebdt) - The [EBDT (Embedded Bitmap Data)](https://docs.microsoft.com/en-us/typography/opentype/spec/ebdt) table
- [`eblc`](#eblc) - The [EBLC (Embedded Bitmap Location)](https://docs.microsoft.com/en-us/typography/opentype/spec/eblc) table
- [`feat`](#feat) - The [feature name](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6feat.html) table.
- [`fvar`](#fvar) - The [Font Variations](https://docs.microsoft.com/en-us/typography/opentype/spec/fvar) table
- [`gasp`](#gasp) - The [gasp](https://learn.microsoft.com/en-us/typography/opentype/spec/gasp) table
- [`gdef`](#gdef) - the [GDEF] table
- [`glyf`](#glyf) - The [glyf (Glyph Data)](https://docs.microsoft.com/en-us/typography/opentype/spec/glyf) table
- [`gpos`](#gpos) - the [GPOS] table
- [`gsub`](#gsub) - the [GSUB] table
- [`gvar`](#gvar) - The [gvar (Glyph Variations)](https://learn.microsoft.com/en-us/typography/opentype/spec/gvar)
- [`hdmx`](#hdmx) - The [Horizontal Device Metrics](https://learn.microsoft.com/en-us/typography/opentype/spec/hdmx) table.
- [`head`](#head) - The [head](https://docs.microsoft.com/en-us/typography/opentype/spec/head) table
- [`hhea`](#hhea) - the [hhea (Horizontal Header)](https://docs.microsoft.com/en-us/typography/opentype/spec/hhea) table
- [`hmtx`](#hmtx) - The [hmtx (Horizontal Metrics)](https://docs.microsoft.com/en-us/typography/opentype/spec/hmtx) table
- [`hvar`](#hvar) - The [HVAR (Horizontal Metrics Variation)](https://docs.microsoft.com/en-us/typography/opentype/spec/hvar) table
- [`kern`](#kern) - The kerning table.
- [`kerx`](#kerx) - The [Extended Kerning (kerx)](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6kerx.html) table.
- [`layout`](#layout) - OpenType Layout common table formats
- [`loca`](#loca) - The [loca (Index to Location)][loca] table
- [`ltag`](#ltag) - The [language tag](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6ltag.html) table.
- [`maxp`](#maxp) - The [maxp](https://docs.microsoft.com/en-us/typography/opentype/spec/maxp) table
- [`meta`](#meta) - The [meta (Metadata)](https://docs.microsoft.com/en-us/typography/opentype/spec/meta) table
- [`morx`](#morx) - The [morx (Extended Glyph Metamorphosis)](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6morx.html) table.
- [`mvar`](#mvar) - The [MVAR (Metrics Variation)](https://docs.microsoft.com/en-us/typography/opentype/spec/mvar) table
- [`name`](#name) - The [name (Naming)](https://docs.microsoft.com/en-us/typography/opentype/spec/name) table
- [`os2`](#os2) - The [os2](https://docs.microsoft.com/en-us/typography/opentype/spec/os2) table
- [`post`](#post) - the [post (PostScript)](https://docs.microsoft.com/en-us/typography/opentype/spec/post#header) table
- [`sbix`](#sbix) - The [sbix (Standard Bitmap Graphics)](https://docs.microsoft.com/en-us/typography/opentype/spec/sbix) table
- [`stat`](#stat) - The [STAT](https://learn.microsoft.com/en-us/typography/opentype/spec/stat) table
- [`svg`](#svg) - The [SVG](https://learn.microsoft.com/en-us/typography/opentype/spec/svg) table
- [`trak`](#trak) - The [tracking (trak)](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6trak.html) table.
- [`varc`](#varc) - the [VARC (Variable Composite/Component)](https://github.com/harfbuzz/boring-expansion-spec/blob/main/VARC.md) table
- [`variations`](#variations) - OpenType font variations common tables.
- [`vhea`](#vhea) - the [vhea (Horizontal Header)](https://docs.microsoft.com/en-us/typography/opentype/spec/hhea) table
- [`vmtx`](#vmtx) - The [vmtx (Vertical Metrics)](https://docs.microsoft.com/en-us/typography/opentype/spec/vmtx) table
- [`vorg`](#vorg) - The [VORG (Vertical Origin)](https://docs.microsoft.com/en-us/typography/opentype/spec/vorg) table.
- [`vvar`](#vvar) - The [VVAR (Vertical Metrics Variation)](https://docs.microsoft.com/en-us/typography/opentype/spec/vvar) table

**Functions**

- [`compute_checksum`](#compute_checksum) - Computes the table checksum for the given data.

---

## Module: aat

Apple Advanced Typography common tables.

See <https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6Tables.html>



## Module: ankr

The [anchor point](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6ankr.html) table.



## Module: avar

The [Axis Variations](https://docs.microsoft.com/en-us/typography/opentype/spec/avar) table



## Module: base

The [BASE](https://learn.microsoft.com/en-us/typography/opentype/spec/base) table



## Module: bitmap

Common bitmap (EBLC/EBDT/CBLC/CBDT) types.



## Module: cbdt

The [CBDT (Color Bitmap Data)](https://docs.microsoft.com/en-us/typography/opentype/spec/cbdt) table



## Module: cblc

The [CBLC (Color Bitmap Location)](https://docs.microsoft.com/en-us/typography/opentype/spec/cblc) table



## Module: cff

The [CFF](https://learn.microsoft.com/en-us/typography/opentype/spec/cff) table



## Module: cff2

The [CFF2](https://learn.microsoft.com/en-us/typography/opentype/spec/cff2) table



## Module: cmap

The [cmap](https://docs.microsoft.com/en-us/typography/opentype/spec/cmap) table



## Module: colr

The [COLR](https://docs.microsoft.com/en-us/typography/opentype/spec/colr) table



## read_fonts::tables::compute_checksum

*Function*

Computes the table checksum for the given data.

See the OpenType [specification](https://learn.microsoft.com/en-us/typography/opentype/spec/otff#calculating-checksums)
for details.

```rust
fn compute_checksum(table: &[u8]) -> u32
```



## Module: cpal

The [CPAL](https://docs.microsoft.com/en-us/typography/opentype/spec/cpal) table



## Module: cvar

The [cvar (CVT Variations)](https://learn.microsoft.com/en-us/typography/opentype/spec/cvar)
table.



## Module: dsig

The [DSIG](https://learn.microsoft.com/en-us/typography/opentype/spec/dsig) table



## Module: ebdt

The [EBDT (Embedded Bitmap Data)](https://docs.microsoft.com/en-us/typography/opentype/spec/ebdt) table



## Module: eblc

The [EBLC (Embedded Bitmap Location)](https://docs.microsoft.com/en-us/typography/opentype/spec/eblc) table



## Module: feat

The [feature name](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6feat.html) table.



## Module: fvar

The [Font Variations](https://docs.microsoft.com/en-us/typography/opentype/spec/fvar) table



## Module: gasp

The [gasp](https://learn.microsoft.com/en-us/typography/opentype/spec/gasp) table



## Module: gdef

the [GDEF] table

[GDEF]: https://docs.microsoft.com/en-us/typography/opentype/spec/gdef



## Module: glyf

The [glyf (Glyph Data)](https://docs.microsoft.com/en-us/typography/opentype/spec/glyf) table



## Module: gpos

the [GPOS] table

[GPOS]: https://docs.microsoft.com/en-us/typography/opentype/spec/gpos



## Module: gsub

the [GSUB] table

[GSUB]: https://docs.microsoft.com/en-us/typography/opentype/spec/gsub



## Module: gvar

The [gvar (Glyph Variations)](https://learn.microsoft.com/en-us/typography/opentype/spec/gvar)
table



## Module: hdmx

The [Horizontal Device Metrics](https://learn.microsoft.com/en-us/typography/opentype/spec/hdmx) table.



## Module: head

The [head](https://docs.microsoft.com/en-us/typography/opentype/spec/head) table



## Module: hhea

the [hhea (Horizontal Header)](https://docs.microsoft.com/en-us/typography/opentype/spec/hhea) table



## Module: hmtx

The [hmtx (Horizontal Metrics)](https://docs.microsoft.com/en-us/typography/opentype/spec/hmtx) table



## Module: hvar

The [HVAR (Horizontal Metrics Variation)](https://docs.microsoft.com/en-us/typography/opentype/spec/hvar) table



## Module: kern

The kerning table.



## Module: kerx

The [Extended Kerning (kerx)](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6kerx.html) table.



## Module: layout

OpenType Layout common table formats



## Module: loca

The [loca (Index to Location)][loca] table

[loca]: https://docs.microsoft.com/en-us/typography/opentype/spec/loca



## Module: ltag

The [language tag](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6ltag.html) table.



## Module: maxp

The [maxp](https://docs.microsoft.com/en-us/typography/opentype/spec/maxp) table



## Module: meta

The [meta (Metadata)](https://docs.microsoft.com/en-us/typography/opentype/spec/meta) table



## Module: morx

The [morx (Extended Glyph Metamorphosis)](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6morx.html) table.



## Module: mvar

The [MVAR (Metrics Variation)](https://docs.microsoft.com/en-us/typography/opentype/spec/mvar) table



## Module: name

The [name (Naming)](https://docs.microsoft.com/en-us/typography/opentype/spec/name) table



## Module: os2

The [os2](https://docs.microsoft.com/en-us/typography/opentype/spec/os2) table



## Module: post

the [post (PostScript)](https://docs.microsoft.com/en-us/typography/opentype/spec/post#header) table



## Module: sbix

The [sbix (Standard Bitmap Graphics)](https://docs.microsoft.com/en-us/typography/opentype/spec/sbix) table



## Module: stat

The [STAT](https://learn.microsoft.com/en-us/typography/opentype/spec/stat) table



## Module: svg

The [SVG](https://learn.microsoft.com/en-us/typography/opentype/spec/svg) table



## Module: trak

The [tracking (trak)](https://developer.apple.com/fonts/TrueType-Reference-Manual/RM06/Chap6trak.html) table.



## Module: varc

the [VARC (Variable Composite/Component)](https://github.com/harfbuzz/boring-expansion-spec/blob/main/VARC.md) table



## Module: variations

OpenType font variations common tables.



## Module: vhea

the [vhea (Horizontal Header)](https://docs.microsoft.com/en-us/typography/opentype/spec/hhea) table



## Module: vmtx

The [vmtx (Vertical Metrics)](https://docs.microsoft.com/en-us/typography/opentype/spec/vmtx) table



## Module: vorg

The [VORG (Vertical Origin)](https://docs.microsoft.com/en-us/typography/opentype/spec/vorg) table.



## Module: vvar

The [VVAR (Vertical Metrics Variation)](https://docs.microsoft.com/en-us/typography/opentype/spec/vvar) table



