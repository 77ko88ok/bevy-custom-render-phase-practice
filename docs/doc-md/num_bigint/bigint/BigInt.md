**num_bigint > bigint > BigInt**

# Module: bigint::BigInt

## Contents

**Functions**

- [`from_biguint`](#from_biguint) - Creates and initializes a [`BigInt`].

---

## num_bigint::bigint::BigInt::from_biguint

*Function*

Creates and initializes a [`BigInt`].

The base 2<sup>32</sup> digits are ordered least significant digit first.

```rust
fn from_biguint(sign: Sign, data: BigUint) -> BigInt
```



