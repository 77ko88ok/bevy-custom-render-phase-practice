**downcast_rs**

# Module: downcast_rs

## Contents

**Macros**

- [`impl_downcast`](#impl_downcast) - Adds downcasting support to traits that extend `Downcast` by defining forwarding

**Traits**

- [`Downcast`](#downcast) - Supports conversion to `Any`. Traits to be extended by `impl_downcast!` must extend `Downcast`.
- [`DowncastSend`](#downcastsend) - Extends `Downcast` for `Send` traits to support upcasting to `Box<dyn Any + Send>` as well.

---

## downcast_rs::Downcast

*Trait*

Supports conversion to `Any`. Traits to be extended by `impl_downcast!` must extend `Downcast`.

**Methods:**

- `into_any`: Converts `Box<dyn Trait>` (where `Trait: Downcast`) to `Box<dyn Any>`, which can then be
- `into_any_rc`: Converts `Rc<Trait>` (where `Trait: Downcast`) to `Rc<Any>`, which can then be further
- `as_any`: Converts `&Trait` (where `Trait: Downcast`) to `&Any`. This is needed since Rust cannot
- `as_any_mut`: Converts `&mut Trait` (where `Trait: Downcast`) to `&Any`. This is needed since Rust cannot



## downcast_rs::DowncastSend

*Trait*

Extends `Downcast` for `Send` traits to support upcasting to `Box<dyn Any + Send>` as well.

**Methods:**

- `into_any_send`: Converts `Box<Trait>` (where `Trait: DowncastSend`) to `Box<dyn Any + Send>`, which



## downcast_rs::impl_downcast

*Declarative Macro*

Adds downcasting support to traits that extend `Downcast` by defining forwarding
methods to the corresponding implementations on `std::any::Any` in the standard library.

See <https://users.rust-lang.org/t/how-to-create-a-macro-to-impl-a-provided-type-parametrized-trait/5289>
for why this is implemented this way to support templatized traits.

```rust
macro_rules! impl_downcast {
    (@impl_full
        $trait_:ident [$($param_types:tt)*]
        for [$($forall_types:ident),*]
        where [$($preds:tt)*]
    ) => { ... };
    (@impl_full_sync
        $trait_:ident [$($param_types:tt)*]
        for [$($forall_types:ident),*]
        where [$($preds:tt)*]
    ) => { ... };
    (@impl_body $trait_:ident [$($types:tt)*]) => { ... };
    (@impl_body_sync $trait_:ident [$($types:tt)*]) => { ... };
    (@inject_where [$($before:tt)*] types [] where [] [$($after:tt)*]) => { ... };
    (@inject_where [$($before:tt)*] types [$($types:ident),*] where [] [$($after:tt)*]) => { ... };
    (@inject_where [$($before:tt)*] types [$($types:ident),*] where [$($preds:tt)+] [$($after:tt)*]) => { ... };
    (@as_item $i:item) => { ... };
    ($trait_:ident   ) => { ... };
    ($trait_:ident <>) => { ... };
    (sync $trait_:ident   ) => { ... };
    (sync $trait_:ident <>) => { ... };
    ($trait_:ident < $($types:ident),* >) => { ... };
    (sync $trait_:ident < $($types:ident),* >) => { ... };
    ($trait_:ident < $($types:ident),* > where $($preds:tt)+) => { ... };
    (sync $trait_:ident < $($types:ident),* > where $($preds:tt)+) => { ... };
    ($trait_:ident assoc $($atypes:ident),*) => { ... };
    (sync $trait_:ident assoc $($atypes:ident),*) => { ... };
    ($trait_:ident assoc $($atypes:ident),* where $($preds:tt)+) => { ... };
    (sync $trait_:ident assoc $($atypes:ident),* where $($preds:tt)+) => { ... };
    ($trait_:ident < $($types:ident),* > assoc $($atypes:ident),*) => { ... };
    (sync $trait_:ident < $($types:ident),* > assoc $($atypes:ident),*) => { ... };
    ($trait_:ident < $($types:ident),* > assoc $($atypes:ident),* where $($preds:tt)+) => { ... };
    (sync $trait_:ident < $($types:ident),* > assoc $($atypes:ident),* where $($preds:tt)+) => { ... };
    (concrete $trait_:ident < $($types:ident),* >) => { ... };
    (sync concrete $trait_:ident < $($types:ident),* >) => { ... };
    (concrete $trait_:ident assoc $($atypes:ident = $aty:ty),*) => { ... };
    (sync concrete $trait_:ident assoc $($atypes:ident = $aty:ty),*) => { ... };
    (concrete $trait_:ident < $($types:ident),* > assoc $($atypes:ident = $aty:ty),*) => { ... };
    (sync concrete $trait_:ident < $($types:ident),* > assoc $($atypes:ident = $aty:ty),*) => { ... };
}
```



