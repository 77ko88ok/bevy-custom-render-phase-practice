**icu_properties > emoji > EmojiSetData**

# Module: emoji::EmojiSetData

## Contents

**Functions**

- [`as_borrowed`](#as_borrowed) - Construct a borrowed version of this type that can be queried.

---

## icu_properties::emoji::EmojiSetData::as_borrowed

*Function*

Construct a borrowed version of this type that can be queried.

This avoids a potential small underlying cost per API call (ex: `contains()`) by consolidating it
up front.

```rust
fn as_borrowed(self: &Self) -> EmojiSetDataBorrowed
```



