**yoke > either**

# Module: either

## Contents

**Enums**

- [`EitherCart`](#eithercart) - A cart that can be one type or the other. Enables ergonomic polymorphic carts.

---

## yoke::either::EitherCart

*Enum*

A cart that can be one type or the other. Enables ergonomic polymorphic carts.

`EitherCart` enables yokes originating from different data sources and therefore
having different cart types to be merged into the same yoke type, but still being
able to recover the original cart type if necessary.

All relevant Cart traits are implemented for `EitherCart`, and carts can be
safely wrapped in an `EitherCart`.

Also see [`Yoke::erase_box_cart()`](crate::Yoke::erase_box_cart).

# Examples

```
use std::rc::Rc;
use yoke::either::EitherCart;
use yoke::Yoke;

let y1: Yoke<&'static str, Rc<str>> =
    Yoke::attach_to_zero_copy_cart("reference counted hello world".into());

let y2: Yoke<&'static str, &str> = Yoke::attach_to_zero_copy_cart("borrowed hello world");

type CombinedYoke<'a> = Yoke<&'static str, EitherCart<Rc<str>, &'a str>>;

// Both yokes can be combined into a single yoke type despite different carts
let y3: CombinedYoke = y1.wrap_cart_in_either_a();
let y4: CombinedYoke = y2.wrap_cart_in_either_b();

assert_eq!(*y3.get(), "reference counted hello world");
assert_eq!(*y4.get(), "borrowed hello world");

// The resulting yoke is cloneable if both cart types implement CloneableCart
let y5 = y4.clone();
assert_eq!(*y5.get(), "borrowed hello world");
```

**Generic Parameters:**
- C0
- C1

**Variants:**
- `A(C0)`
- `B(C1)`

**Traits:** CloneableCart, StableDeref, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &T`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



