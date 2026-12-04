**bevy_ecs > label**

# Module: label

## Contents

**Traits**

- [`DynEq`](#dyneq) - An object safe version of [`Eq`]. This trait is automatically implemented
- [`DynHash`](#dynhash) - An object safe version of [`Hash`]. This trait is automatically implemented

---

## bevy_ecs::label::DynEq

*Trait*

An object safe version of [`Eq`]. This trait is automatically implemented
for any `'static` type that implements `Eq`.

**Methods:**

- `dyn_eq`: This method tests for `self` and `other` values to be equal.



## bevy_ecs::label::DynHash

*Trait*

An object safe version of [`Hash`]. This trait is automatically implemented
for any `'static` type that implements `Hash`.

**Methods:**

- `dyn_hash`: Feeds this value into the given [`Hasher`].



