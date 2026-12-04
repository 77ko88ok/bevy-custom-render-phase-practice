**wyz > comu > Address**

# Module: comu::Address

## Contents

**Functions**

- [`freeze`](#freeze) - Freezes the `Address` so that it is read-only.
- [`immut`](#immut) - Permanently converts an `Address<_>` into an `Address<Const>`.

---

## wyz::comu::Address::freeze

*Function*

Freezes the `Address` so that it is read-only.

```rust
fn freeze(self: Self) -> Address<Frozen<M>, T>
```



## wyz::comu::Address::immut

*Function*

Permanently converts an `Address<_>` into an `Address<Const>`.

You should generally prefer [`Address::freeze`].

```rust
fn immut(self: Self) -> Address<Const, T>
```



