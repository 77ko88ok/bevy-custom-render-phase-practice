**regex_syntax > hir > translate > TranslatorBuilder**

# Module: hir::translate::TranslatorBuilder

## Contents

**Functions**

- [`utf8`](#utf8) - When disabled, translation will permit the construction of a regular

---

## regex_syntax::hir::translate::TranslatorBuilder::utf8

*Function*

When disabled, translation will permit the construction of a regular
expression that may match invalid UTF-8.

When enabled (the default), the translator is guaranteed to produce an
expression that, for non-empty matches, will only ever produce spans
that are entirely valid UTF-8 (otherwise, the translator will return an
error).

Perhaps surprisingly, when UTF-8 is enabled, an empty regex or even
a negated ASCII word boundary (uttered as `(?-u:\B)` in the concrete
syntax) will be allowed even though they can produce matches that split
a UTF-8 encoded codepoint. This only applies to zero-width or "empty"
matches, and it is expected that the regex engine itself must handle
these cases if necessary (perhaps by suppressing any zero-width matches
that split a codepoint).

```rust
fn utf8(self: & mut Self, yes: bool) -> & mut TranslatorBuilder
```



