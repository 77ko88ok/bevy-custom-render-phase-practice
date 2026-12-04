**zerovec > map > kv**

# Module: map::kv

## Contents

**Traits**

- [`ZeroMapKV`](#zeromapkv) - Trait marking types which are allowed to be keys or values in [`ZeroMap`](super::ZeroMap).

---

## zerovec::map::kv::ZeroMapKV

*Trait*

Trait marking types which are allowed to be keys or values in [`ZeroMap`](super::ZeroMap).

Users should not be calling methods of this trait directly, however if you are
implementing your own [`AsULE`] or [`VarULE`] type you may wish to implement
this trait.

**Methods:**

- `Container`: The container that can be used with this type: [`ZeroVec`] or [`VarZeroVec`].
- `Slice`
- `GetType`: The type produced by `Container::get()`
- `OwnedType`: The type produced by `Container::replace()` and `Container::remove()`,



