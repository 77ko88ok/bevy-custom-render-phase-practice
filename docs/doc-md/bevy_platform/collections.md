**bevy_platform > collections**

# Module: collections

## Contents

**Modules**

- [`aligned_vec`](#aligned_vec) - Provides [`AlignedVec`] based on [rkyv::util::AlignedVec](https://github.com/rkyv/rkyv/blob/main/rkyv/src/util/alloc/aligned_vec.rs)'s implementation but the alignment can be set at runtime.
- [`hash_map`](#hash_map) - Provides [`HashMap`] based on [hashbrown]'s implementation.
- [`hash_set`](#hash_set) - Provides [`HashSet`] based on [hashbrown]'s implementation.
- [`hash_table`](#hash_table) - Provides [`HashTable`]

---

## Module: aligned_vec

Provides [`AlignedVec`] based on [rkyv::util::AlignedVec](https://github.com/rkyv/rkyv/blob/main/rkyv/src/util/alloc/aligned_vec.rs)'s implementation but the alignment can be set at runtime.

The original source code, adapted here, is copyright 2021 David Koloski, used here under the MIT License.



## Module: hash_map

Provides [`HashMap`] based on [hashbrown]'s implementation.
Unlike [`hashbrown::HashMap`], [`HashMap`] defaults to [`FixedHasher`]
instead of [`RandomState`].
This provides determinism by default with an acceptable compromise to denial
of service resistance in the context of a game engine.



## Module: hash_set

Provides [`HashSet`] based on [hashbrown]'s implementation.
Unlike [`hashbrown::HashSet`], [`HashSet`] defaults to [`FixedHasher`]
instead of [`RandomState`](crate::hash::RandomState).
This provides determinism by default with an acceptable compromise to denial
of service resistance in the context of a game engine.



## Module: hash_table

Provides [`HashTable`]



