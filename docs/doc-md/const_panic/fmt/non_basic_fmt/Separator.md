**const_panic > fmt > non_basic_fmt > Separator**

# Module: fmt::non_basic_fmt::Separator

## Contents

**Functions**

- [`to_panicval`](#to_panicval) - Converts this `Separator` into a `PanicVal`.

---

## const_panic::fmt::non_basic_fmt::Separator::to_panicval

*Function*

Converts this `Separator` into a `PanicVal`.

When the [alternate flag] is enabled, this and the `to_panicvals` method output:
- the separator
- a newline
- [fmtarg.indentation](crate::FmtArg#structfield.indentation) amount of spaces
  if constructed with [`IsLast::No`]

When the [alternate flag] is disabled,
these methods output the separator and a single space
if constructed with [`IsLast::No`],
otherwise output nothing.

[alternate flag]: crate::FmtArg#structfield.is_alternate

```rust
fn to_panicval(self: Self, f: FmtArg) -> PanicVal<'static>
```



