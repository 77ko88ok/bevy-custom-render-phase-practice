**yoke > erased**

# Module: erased

## Contents

**Traits**

- [`ErasedDestructor`](#eraseddestructor) - Dummy trait that lets us `dyn Drop`

**Type Aliases**

- [`ErasedArcCart`](#erasedarccart) - A type-erased Cart that has `Arc` semantics
- [`ErasedBoxCart`](#erasedboxcart) - A type-erased Cart that has `Box` semantics
- [`ErasedRcCart`](#erasedrccart) - A type-erased Cart that has `Rc` semantics

---

## yoke::erased::ErasedArcCart

*Type Alias*: `alloc::sync::Arc<dyn ErasedDestructor>`

A type-erased Cart that has `Arc` semantics

See the docs of [`Yoke::erase_arc_cart()`](crate::Yoke::erase_rc_cart) for more info.

✨ *Enabled with the `alloc` Cargo feature.*



## yoke::erased::ErasedBoxCart

*Type Alias*: `alloc::boxed::Box<dyn ErasedDestructor>`

A type-erased Cart that has `Box` semantics

See the docs of [`Yoke::erase_box_cart()`](crate::Yoke::erase_box_cart) for more info.

✨ *Enabled with the `alloc` Cargo feature.*



## yoke::erased::ErasedDestructor

*Trait*

Dummy trait that lets us `dyn Drop`

`dyn Drop` isn't legal (and doesn't make sense since `Drop` is not
implement on all destructible types). However, all trait objects come with
a destructor, so we can just use an empty trait to get a destructor object.



## yoke::erased::ErasedRcCart

*Type Alias*: `alloc::rc::Rc<dyn ErasedDestructor>`

A type-erased Cart that has `Rc` semantics

See the docs of [`Yoke::erase_rc_cart()`](crate::Yoke::erase_rc_cart) for more info.

✨ *Enabled with the `alloc` Cargo feature.*



