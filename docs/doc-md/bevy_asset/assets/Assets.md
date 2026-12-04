**bevy_asset > assets > Assets**

# Module: assets::Assets

## Contents

**Functions**

- [`add`](#add) - Adds the given `asset` and allocates a new strong [`Handle`] for it.
- [`get`](#get) - Retrieves a reference to the [`Asset`] with the given `id`, if it exists.
- [`get_mut`](#get_mut) - Retrieves a mutable reference to the [`Asset`] with the given `id`, if it exists.
- [`get_strong_handle`](#get_strong_handle) - Upgrade an `AssetId` into a strong `Handle` that will prevent asset drop.
- [`ids`](#ids) - Returns an iterator over the [`AssetId`] of every [`Asset`] stored in this collection.
- [`insert`](#insert) - Inserts the given `asset`, identified by the given `id`. If an asset already exists for
- [`is_empty`](#is_empty) - Returns `true` if there are no assets in this collection.
- [`len`](#len) - Returns the number of assets currently stored in the collection.
- [`remove`](#remove) - Removes (and returns) the [`Asset`] with the given `id`, if it exists.

---

## bevy_asset::assets::Assets::add

*Function*

Adds the given `asset` and allocates a new strong [`Handle`] for it.

```rust
fn add<impl Into<A>>(self: & mut Self, asset: impl Trait) -> Handle<A>
```



## bevy_asset::assets::Assets::get

*Function*

Retrieves a reference to the [`Asset`] with the given `id`, if it exists.
Note that this supports anything that implements `Into<AssetId<A>>`, which includes [`Handle`] and [`AssetId`].

```rust
fn get<impl Into<AssetId<A>>>(self: &Self, id: impl Trait) -> Option<&A>
```



## bevy_asset::assets::Assets::get_mut

*Function*

Retrieves a mutable reference to the [`Asset`] with the given `id`, if it exists.
Note that this supports anything that implements `Into<AssetId<A>>`, which includes [`Handle`] and [`AssetId`].

```rust
fn get_mut<impl Into<AssetId<A>>>(self: & mut Self, id: impl Trait) -> Option<AssetMut<A>>
```



## bevy_asset::assets::Assets::get_strong_handle

*Function*

Upgrade an `AssetId` into a strong `Handle` that will prevent asset drop.

Returns `None` if the provided `id` is not part of this `Assets` collection.
For example, it may have been dropped earlier.

```rust
fn get_strong_handle(self: & mut Self, id: AssetId<A>) -> Option<Handle<A>>
```



## bevy_asset::assets::Assets::ids

*Function*

Returns an iterator over the [`AssetId`] of every [`Asset`] stored in this collection.

```rust
fn ids(self: &Self) -> impl Trait
```



## bevy_asset::assets::Assets::insert

*Function*

Inserts the given `asset`, identified by the given `id`. If an asset already exists for
`id`, it will be replaced.

Note: This will never return an error for UUID asset IDs.

```rust
fn insert<impl Into<AssetId<A>>>(self: & mut Self, id: impl Trait, asset: A) -> Result<(), InvalidGenerationError>
```



## bevy_asset::assets::Assets::is_empty

*Function*

Returns `true` if there are no assets in this collection.

```rust
fn is_empty(self: &Self) -> bool
```



## bevy_asset::assets::Assets::len

*Function*

Returns the number of assets currently stored in the collection.

```rust
fn len(self: &Self) -> usize
```



## bevy_asset::assets::Assets::remove

*Function*

Removes (and returns) the [`Asset`] with the given `id`, if it exists.
Note that this supports anything that implements `Into<AssetId<A>>`, which includes [`Handle`] and [`AssetId`].

```rust
fn remove<impl Into<AssetId<A>>>(self: & mut Self, id: impl Trait) -> Option<A>
```



