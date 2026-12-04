**read_fonts > tables > layout > ScriptList**

# Module: tables::layout::ScriptList

## Contents

**Functions**

- [`select`](#select) - Finds the first available script that matches one of the given tags.

---

## read_fonts::tables::layout::ScriptList::select

*Function*

Finds the first available script that matches one of the given tags.

When none of the requested scripts are available, then `DFLT`, `dflt`
and `latn` tags are tried in that order.

If you're starting from a Unicode script code, use the
[`ScriptTags::from_unicode`] function to generate the appropriate set
of tags to pass to this method.

See [`hb_ot_layout_table_select_script`](https://github.com/harfbuzz/harfbuzz/blob/2edc371e97d6d2c5ad0e085b26e9af0123501647/src/hb-ot-layout.cc#L547)
for the corresponding HarfBuzz function.

```rust
fn select(self: &Self, tags: &[Tag]) -> Option<SelectedScript>
```



