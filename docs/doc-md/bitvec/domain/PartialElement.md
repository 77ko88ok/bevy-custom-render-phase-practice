**bitvec > domain > PartialElement**

# Module: domain::PartialElement

## Contents

**Functions**

- [`load_value`](#load_value) - Fetches the value stored through `self` and masks away extra bits.
- [`mask`](#mask) - Gets the bit-mask over all accessible bits.

---

## bitvec::domain::PartialElement::load_value

*Function*

Fetches the value stored through `self` and masks away extra bits.

## Returns

A bit-map containing any bits set to `1` in the governed bits. All other
bits are cleared to `0`.

```rust
fn load_value(self: &Self) -> <T as >::Mem
```



## bitvec::domain::PartialElement::mask

*Function*

Gets the bit-mask over all accessible bits.

```rust
fn mask(self: &Self) -> BitMask<<T as >::Mem>
```



