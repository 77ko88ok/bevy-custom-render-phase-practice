**icu_provider > response > Cart**

# Module: response::Cart

## Contents

**Functions**

- [`try_make_yoke`](#try_make_yoke) - Creates a `Yoke<Y, Option<Cart>>` from owned bytes by applying `f`.

---

## icu_provider::response::Cart::try_make_yoke

*Function*

Creates a `Yoke<Y, Option<Cart>>` from owned bytes by applying `f`.

✨ *Enabled with the `alloc` Cargo feature.*

```rust
fn try_make_yoke<Y, F, E>(cart: Box<[u8]>, f: F) -> Result<Yoke<Y, Option<Self>>, E>
```



