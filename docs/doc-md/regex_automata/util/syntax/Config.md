**regex_automata > util > syntax > Config**

# Module: util::syntax::Config

## Contents

**Functions**

- [`unicode`](#unicode) - Enable or disable the Unicode flag (`u`) by default.
- [`utf8`](#utf8) - When disabled, the builder will permit the construction of a regular

---

## regex_automata::util::syntax::Config::unicode

*Function*

Enable or disable the Unicode flag (`u`) by default.

By default this is **enabled**. It may alternatively be selectively
disabled in the regular expression itself via the `u` flag.

Note that unless "allow invalid UTF-8" is enabled (it's disabled by
default), a regular expression will fail to parse if Unicode mode is
disabled and a sub-expression could possibly match invalid UTF-8.

**WARNING**: Unicode mode can greatly increase the size of the compiled
DFA, which can noticeably impact both memory usage and compilation
time. This is especially noticeable if your regex contains character
classes like `\w` that are impacted by whether Unicode is enabled or
not. If Unicode is not necessary, you are encouraged to disable it.

```rust
fn unicode(self: Self, yes: bool) -> Config
```



## regex_automata::util::syntax::Config::utf8

*Function*

When disabled, the builder will permit the construction of a regular
expression that may match invalid UTF-8.

For example, when [`Config::unicode`] is disabled, then
expressions like `[^a]` may match invalid UTF-8 since they can match
any single byte that is not `a`. By default, these sub-expressions
are disallowed to avoid returning offsets that split a UTF-8
encoded codepoint. However, in cases where matching at arbitrary
locations is desired, this option can be disabled to permit all such
sub-expressions.

When enabled (the default), the builder is guaranteed to produce a
regex that will only ever match valid UTF-8 (otherwise, the builder
will return an error).

```rust
fn utf8(self: Self, yes: bool) -> Config
```



