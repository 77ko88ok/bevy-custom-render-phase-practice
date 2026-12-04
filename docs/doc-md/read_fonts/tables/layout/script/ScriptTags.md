**read_fonts > tables > layout > script > ScriptTags**

# Module: tables::layout::script::ScriptTags

## Contents

**Functions**

- [`from_unicode`](#from_unicode) - Given a [Unicode script code](https://unicode.org/iso15924/iso15924-codes.html),

---

## read_fonts::tables::layout::script::ScriptTags::from_unicode

*Function*

Given a [Unicode script code](https://unicode.org/iso15924/iso15924-codes.html),
returns a prioritized list of matching
[OpenType script tags](https://learn.microsoft.com/en-us/typography/opentype/spec/scripttags).

See [hb_ot_all_tags_from_script](https://github.com/harfbuzz/harfbuzz/blob/63d09dbefcf7ad9f794ca96445d37b6d8c3c9124/src/hb-ot-tag.cc#L155C1-L155C27)
for the equivalent HarfBuzz function.    

```rust
fn from_unicode(unicode_script: Tag) -> Self
```



