# indexmap

[`IndexMap`] is a hash table where the iteration order of the key-value
pairs is independent of the hash values of the keys.

[`IndexSet`] is a corresponding hash set using the same implementation and
with similar properties.

### Highlights

[`IndexMap`] and [`IndexSet`] are drop-in compatible with the std `HashMap`
and `HashSet`, but they also have some features of note:

- The ordering semantics (see their documentation for details)
- Sorting methods and the [`.pop()`][IndexMap::pop] methods.
- The [`Equivalent`] trait, which offers more flexible equality definitions
  between borrowed and owned versions of keys.
- The [`MutableKeys`][map::MutableKeys] trait, which gives opt-in mutable
  access to map keys, and [`MutableValues`][set::MutableValues] for sets.

### Feature Flags

To reduce the amount of compiled code in the crate by default, certain
features are gated behind [feature flags]. These allow you to opt in to (or
out of) functionality. Below is a list of the features available in this
crate.

* `std`: Enables features which require the Rust standard library. For more
  information see the section on [`no_std`].
* `rayon`: Enables parallel iteration and other parallel methods.
* `serde`: Adds implementations for [`Serialize`] and [`Deserialize`]
  to [`IndexMap`] and [`IndexSet`]. Alternative implementations for
  (de)serializing [`IndexMap`] as an ordered sequence are available in the
  [`map::serde_seq`] module.
* `arbitrary`: Adds implementations for the [`arbitrary::Arbitrary`] trait
  to [`IndexMap`] and [`IndexSet`].
* `quickcheck`: Adds implementations for the [`quickcheck::Arbitrary`] trait
  to [`IndexMap`] and [`IndexSet`].
* `borsh` (**deprecated**): Adds implementations for [`BorshSerialize`] and
  [`BorshDeserialize`] to [`IndexMap`] and [`IndexSet`]. Due to a cyclic
  dependency that arose between [`borsh`] and `indexmap`, `borsh v1.5.6`
  added an `indexmap` feature that should be used instead of enabling the
  feature here.

_Note: only the `std` feature is enabled by default._

[feature flags]: https://doc.rust-lang.org/cargo/reference/manifest.html#the-features-section
[`no_std`]: #no-standard-library-targets
[`Serialize`]: `::serde_core::Serialize`
[`Deserialize`]: `::serde_core::Deserialize`
[`BorshSerialize`]: `::borsh::BorshSerialize`
[`BorshDeserialize`]: `::borsh::BorshDeserialize`
[`borsh`]: `::borsh`
[`arbitrary::Arbitrary`]: `::arbitrary::Arbitrary`
[`quickcheck::Arbitrary`]: `::quickcheck::Arbitrary`

### Alternate Hashers

[`IndexMap`] and [`IndexSet`] have a default hasher type
[`S = RandomState`][std::hash::RandomState],
just like the standard `HashMap` and `HashSet`, which is resistant to
HashDoS attacks but not the most performant. Type aliases can make it easier
to use alternate hashers:

```
use fnv::FnvBuildHasher;
use indexmap::{IndexMap, IndexSet};

type FnvIndexMap<K, V> = IndexMap<K, V, FnvBuildHasher>;
type FnvIndexSet<T> = IndexSet<T, FnvBuildHasher>;

let std: IndexSet<i32> = (0..100).collect();
let fnv: FnvIndexSet<i32> = (0..100).collect();
assert_eq!(std, fnv);
```

### Rust Version

This version of indexmap requires Rust 1.85 or later.

The indexmap 2.x release series will use a carefully considered version
upgrade policy, where in a later 2.x version, we will raise the minimum
required Rust version.

## No Standard Library Targets

This crate supports being built without `std`, requiring `alloc` instead.
This is chosen by disabling the default "std" cargo feature, by adding
`default-features = false` to your dependency specification.

- Creating maps and sets using [`new`][IndexMap::new] and
  [`with_capacity`][IndexMap::with_capacity] is unavailable without `std`.
  Use methods [`IndexMap::default`], [`with_hasher`][IndexMap::with_hasher],
  [`with_capacity_and_hasher`][IndexMap::with_capacity_and_hasher] instead.
  A no-std compatible hasher will be needed as well, for example
  from the crate `twox-hash`.
- Macros [`indexmap!`] and [`indexset!`] are unavailable without `std`. Use
  the macros [`indexmap_with_default!`] and [`indexset_with_default!`] instead.

## Modules

### [`indexmap`](indexmap.md)

*1 enum, 1 struct, 2 modules, 4 macros*

### [`inner::entry`](inner/entry.md)

*2 structs*

### [`inner::entry::OccupiedEntry`](inner/entry/OccupiedEntry.md)

*6 functions*

### [`inner::entry::VacantEntry`](inner/entry/VacantEntry.md)

*1 function*

### [`map`](map.md)

*1 struct, 2 modules*

### [`map::IndexMap`](map/IndexMap.md)

*40 functions*

### [`map::entry`](map/entry.md)

*1 enum, 1 struct*

### [`map::entry::IndexedEntry`](map/entry/IndexedEntry.md)

*2 functions*

### [`map::iter`](map/iter.md)

*12 structs*

### [`map::mutable`](map/mutable.md)

*2 traits*

### [`map::raw_entry_v1`](map/raw_entry_v1.md)

*1 enum, 1 trait, 4 structs*

### [`map::raw_entry_v1::RawOccupiedEntryMut`](map/raw_entry_v1/RawOccupiedEntryMut.md)

*6 functions*

### [`map::serde_seq`](map/serde_seq.md)

*2 functions*

### [`map::slice`](map/slice.md)

*1 struct*

### [`map::slice::Slice`](map/slice/Slice.md)

*3 functions*

### [`set`](set.md)

*1 struct*

### [`set::IndexSet`](set/IndexSet.md)

*25 functions*

### [`set::iter`](set/iter.md)

*9 structs*

### [`set::mutable`](set/mutable.md)

*1 trait*

### [`set::slice`](set/slice.md)

*1 struct*

### [`set::slice::Slice`](set/slice/Slice.md)

*1 function*

