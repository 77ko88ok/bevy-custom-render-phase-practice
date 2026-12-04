**bevy_ecs > bundle > info**

# Module: bundle::info

## Contents

**Structs**

- [`BundleId`](#bundleid) - For a specific [`World`], this stores a unique value identifying a type of a registered [`Bundle`].
- [`BundleInfo`](#bundleinfo) - Stores metadata associated with a specific type of [`Bundle`] for a given [`World`].
- [`Bundles`](#bundles) - Metadata for bundles. Stores a [`BundleInfo`] for each type of [`Bundle`] in a given world.

**Enums**

- [`InsertMode`](#insertmode) - What to do on insertion if a component already exists.

---

## bevy_ecs::bundle::info::BundleId

*Struct*

For a specific [`World`], this stores a unique value identifying a type of a registered [`Bundle`].

[`World`]: crate::world::World

**Tuple Struct**: `()`

**Methods:**

- `fn index(self: Self) -> usize` - Returns the index of the associated [`Bundle`] type.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **SparseSetIndex**
  - `fn sparse_set_index(self: &Self) -> usize`
  - `fn get_sparse_set_index(value: usize) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_ecs::bundle::info::BundleInfo

*Struct*

Stores metadata associated with a specific type of [`Bundle`] for a given [`World`].

[`World`]: crate::world::World

**Methods:**

- `fn id(self: &Self) -> BundleId` - Returns a value identifying the associated [`Bundle`] type.
- `fn explicit_components(self: &Self) -> &[ComponentId]` - Returns the [ID](ComponentId) of each component explicitly defined in this bundle (ex: Required Components are excluded).
- `fn required_components(self: &Self) -> &[ComponentId]` - Returns the [ID](ComponentId) of each Required Component needed by this bundle. This _does not include_ Required Components that are
- `fn contributed_components(self: &Self) -> &[ComponentId]` - Returns the [ID](ComponentId) of each component contributed by this bundle. This includes Required Components.
- `fn iter_explicit_components(self: &Self) -> impl Trait` - Returns an iterator over the [ID](ComponentId) of each component explicitly defined in this bundle (ex: this excludes Required Components).
- `fn iter_contributed_components(self: &Self) -> impl Trait` - Returns an iterator over the [ID](ComponentId) of each component contributed by this bundle. This includes Required Components.
- `fn iter_required_components(self: &Self) -> impl Trait` - Returns an iterator over the [ID](ComponentId) of each Required Component needed by this bundle. This _does not include_ Required Components that are



## bevy_ecs::bundle::info::Bundles

*Struct*

Metadata for bundles. Stores a [`BundleInfo`] for each type of [`Bundle`] in a given world.

**Methods:**

- `fn len(self: &Self) -> usize` - The total number of [`Bundle`] registered in [`Storages`].
- `fn is_empty(self: &Self) -> bool` - Returns true if no [`Bundle`] registered in [`Storages`].
- `fn iter(self: &Self) -> impl Trait` - Iterate over [`BundleInfo`].
- `fn get(self: &Self, bundle_id: BundleId) -> Option<&BundleInfo>` - Gets the metadata associated with a specific type of bundle.
- `fn get_id(self: &Self, type_id: TypeId) -> Option<BundleId>` - Gets the value identifying a specific type of bundle.
- `fn get_contributed_bundle_id(self: &Self, type_id: TypeId) -> Option<BundleId>` - Gets the value identifying a specific type of bundle

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_ecs::bundle::info::InsertMode

*Enum*

What to do on insertion if a component already exists.

**Variants:**
- `Replace` - Any existing components of a matching type will be overwritten.
- `Keep` - Any existing components of a matching type will be left unchanged.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



