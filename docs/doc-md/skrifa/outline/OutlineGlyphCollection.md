**skrifa > outline > OutlineGlyphCollection**

# Module: outline::OutlineGlyphCollection

## Contents

**Functions**

- [`prefer_interpreter`](#prefer_interpreter) - Returns true if the interpreter engine should be used for hinting this
- [`with_format`](#with_format) - Creates a new outline collection for the given font and outline

---

## skrifa::outline::OutlineGlyphCollection::prefer_interpreter

*Function*

Returns true if the interpreter engine should be used for hinting this
set of outlines.

When this returns false, you likely want to use the automatic hinter
instead.

This matches the logic used in FreeType when neither of the
`FT_LOAD_FORCE_AUTOHINT` or `FT_LOAD_NO_AUTOHINT` load flags are
specified.

When setting [`HintingOptions::engine`] to [`Engine::AutoFallback`],
this is used to determine whether to use the interpreter or automatic
hinter.

```rust
fn prefer_interpreter(self: &Self) -> bool
```



## skrifa::outline::OutlineGlyphCollection::with_format

*Function*

Creates a new outline collection for the given font and outline
format.

Returns `None` if the font does not contain outlines in the requested
format.

```rust
fn with_format(font: &FontRef<'a>, format: OutlineGlyphFormat) -> Option<Self>
```



