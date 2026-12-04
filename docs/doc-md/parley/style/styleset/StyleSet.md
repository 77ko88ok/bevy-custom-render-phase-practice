**parley > style > styleset > StyleSet**

# Module: style::styleset::StyleSet

## Contents

**Functions**

- [`insert`](#insert) - Add `style` to this collection, returning any overwritten value.

---

## parley::style::styleset::StyleSet::insert

*Function*

Add `style` to this collection, returning any overwritten value.

Note: Adding a [`font-family`](crate::StyleProperty::FontFamily) to this collection is not
additive, and instead overwrites any previously added font stack.

```rust
fn insert(self: & mut Self, style: crate::StyleProperty<'static, Brush>) -> Option<crate::StyleProperty<'static, Brush>>
```



