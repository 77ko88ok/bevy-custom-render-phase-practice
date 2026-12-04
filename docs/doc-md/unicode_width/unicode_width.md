**unicode_width**

# Module: unicode_width

## Contents

**Functions**

- [`char_iter_width`](#char_iter_width) - Like [`UnicodeWidthStr::width`] but for iterators over [`char`].
- [`char_iter_width_cjk`](#char_iter_width_cjk) - Like [`UnicodeWidthStr::width_cjk`] but for iterators over [`char`].

**Traits**

- [`UnicodeWidthChar`](#unicodewidthchar) - Methods for determining displayed width of Unicode characters.
- [`UnicodeWidthStr`](#unicodewidthstr) - Methods for determining displayed width of Unicode strings.

---

## unicode_width::UnicodeWidthChar

*Trait*

Methods for determining displayed width of Unicode characters.

**Methods:**

- `width`: Returns the character's displayed width in columns, or `None` if the
- `width_cjk`: Returns the character's displayed width in columns, or `None` if the



## unicode_width::UnicodeWidthStr

*Trait*

Methods for determining displayed width of Unicode strings.

**Methods:**

- `width`: Returns the string's displayed width in columns.
- `width_cjk`: Returns the string's displayed width in columns.



## unicode_width::char_iter_width

*Function*

Like [`UnicodeWidthStr::width`] but for iterators over [`char`].

```rust
fn char_iter_width<S>(s: S) -> usize
```



## unicode_width::char_iter_width_cjk

*Function*

Like [`UnicodeWidthStr::width_cjk`] but for iterators over [`char`].

```rust
fn char_iter_width_cjk<S>(s: S) -> usize
```



