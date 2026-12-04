**zerovec > ule > encode**

# Module: ule::encode

## Contents

**Functions**

- [`encode_varule_to_box`](#encode_varule_to_box) - Given an [`EncodeAsVarULE`] type `S`, encode it into a `Box<T>`

**Traits**

- [`EncodeAsVarULE`](#encodeasvarule) - Allows types to be encoded as [`VarULE`]s. This is highly useful for implementing [`VarULE`] on

---

## zerovec::ule::encode::EncodeAsVarULE

*Trait*

Allows types to be encoded as [`VarULE`]s. This is highly useful for implementing [`VarULE`] on
custom DSTs where the type cannot be obtained as a reference to some other type.

[`Self::encode_var_ule_as_slices()`] should be implemented by providing an encoded slice for each field
of the [`VarULE`] type to the callback, in order. For an implementation to be safe, the slices
to the callback must, when concatenated, be a valid instance of the [`VarULE`] type.

See the [custom `VarULEdocumentation`](crate::ule::custom) for examples.

[`Self::encode_var_ule_as_slices()`] is only used to provide default implementations for [`Self::encode_var_ule_write()`]
and [`Self::encode_var_ule_len()`]. If you override the default implementations it is totally valid to
replace [`Self::encode_var_ule_as_slices()`]'s body with `unreachable!()`. This can be done for cases where
it is not possible to implement [`Self::encode_var_ule_as_slices()`] but the other methods still work.

A typical implementation will take each field in the order found in the [`VarULE`] type,
convert it to ULE, call [`ULE::slice_as_bytes()`] on them, and pass the slices to `cb` in order.
A trailing [`ZeroVec`](crate::ZeroVec) or [`VarZeroVec`](crate::VarZeroVec) can have their underlying
byte representation passed through.

In case the compiler is not optimizing [`Self::encode_var_ule_len()`], it can be overridden. A typical
implementation will add up the sizes of each field on the [`VarULE`] type and then add in the byte length of the
dynamically-sized part.

# Reverse-encoding [`VarULE`]

This trait maps a struct to its bytes representation ("serialization"), and
[`ZeroFrom`](zerofrom::ZeroFrom) performs the opposite operation, taking those bytes and
creating a struct from them ("deserialization").

# Safety

The safety invariants of [`Self::encode_var_ule_as_slices()`] are:
- It must call `cb` (only once)
- The slices passed to `cb`, if concatenated, should be a valid instance of the `T` [`VarULE`] type
  (i.e. if fed to [`VarULE::validate_bytes()`] they must produce a successful result)
- It must return the return value of `cb` to the caller

One or more of [`Self::encode_var_ule_len()`] and [`Self::encode_var_ule_write()`] may be provided.
If both are, then `zerovec` code is guaranteed to not call [`Self::encode_var_ule_as_slices()`], and it may be replaced
with `unreachable!()`.

The safety invariants of [`Self::encode_var_ule_len()`] are:
- It must return the length of the corresponding [`VarULE`] type

The safety invariants of [`Self::encode_var_ule_write()`] are:
- The slice written to `dst` must be a valid instance of the `T` [`VarULE`] type

**Methods:**

- `encode_var_ule_as_slices`: Calls `cb` with a piecewise list of byte slices that when concatenated
- `encode_var_ule_len`: Return the length, in bytes, of the corresponding [`VarULE`] type
- `encode_var_ule_write`: Write the corresponding [`VarULE`] type to the `dst` buffer. `dst` should



## zerovec::ule::encode::encode_varule_to_box

*Function*

Given an [`EncodeAsVarULE`] type `S`, encode it into a `Box<T>`

This is primarily useful for generating `Deserialize` impls for [`VarULE`] types

```rust
fn encode_varule_to_box<S, T>(x: &S) -> alloc::boxed::Box<T>
```



