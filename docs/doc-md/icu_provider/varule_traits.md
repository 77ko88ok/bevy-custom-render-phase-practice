**icu_provider > varule_traits**

# Module: varule_traits

## Contents

**Traits**

- [`MaybeAsVarULE`](#maybeasvarule) - A trait that associates a [`VarULE`] type with a data struct.

---

## icu_provider::varule_traits::MaybeAsVarULE

*Trait*

A trait that associates a [`VarULE`] type with a data struct.

Some data structs can be represented compactly as a single [`VarULE`],
such as `str` or a packed pattern. This trait allows for data providers
to use optimizations for such types.

❗ Not all data structs benefit from this optimization. It works best when the
data struct is multiplied across a large number of data marker attributes.

Both [`MaybeAsVarULE`] and [`MaybeEncodeAsVarULE`] should be implemented
on all data structs. The [`data_struct!`](crate::data_struct) macro provides an impl.

**Methods:**

- `EncodedStruct`: The [`VarULE`] type for this data struct, or `[()]`



