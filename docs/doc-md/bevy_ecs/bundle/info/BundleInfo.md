**bevy_ecs > bundle > info > BundleInfo**

# Module: bundle::info::BundleInfo

## Contents

**Functions**

- [`contributed_components`](#contributed_components) - Returns the [ID](ComponentId) of each component contributed by this bundle. This includes Required Components.
- [`explicit_components`](#explicit_components) - Returns the [ID](ComponentId) of each component explicitly defined in this bundle (ex: Required Components are excluded).
- [`iter_contributed_components`](#iter_contributed_components) - Returns an iterator over the [ID](ComponentId) of each component contributed by this bundle. This includes Required Components.
- [`iter_explicit_components`](#iter_explicit_components) - Returns an iterator over the [ID](ComponentId) of each component explicitly defined in this bundle (ex: this excludes Required Components).

---

## bevy_ecs::bundle::info::BundleInfo::contributed_components

*Function*

Returns the [ID](ComponentId) of each component contributed by this bundle. This includes Required Components.

For only components explicitly defined in this bundle, see [`BundleInfo::explicit_components`]

```rust
fn contributed_components(self: &Self) -> &[ComponentId]
```



## bevy_ecs::bundle::info::BundleInfo::explicit_components

*Function*

Returns the [ID](ComponentId) of each component explicitly defined in this bundle (ex: Required Components are excluded).

For all components contributed by this bundle (including Required Components), see [`BundleInfo::contributed_components`]

```rust
fn explicit_components(self: &Self) -> &[ComponentId]
```



## bevy_ecs::bundle::info::BundleInfo::iter_contributed_components

*Function*

Returns an iterator over the [ID](ComponentId) of each component contributed by this bundle. This includes Required Components.

To iterate only components explicitly defined in this bundle, see [`BundleInfo::iter_explicit_components`]

```rust
fn iter_contributed_components(self: &Self) -> impl Trait
```



## bevy_ecs::bundle::info::BundleInfo::iter_explicit_components

*Function*

Returns an iterator over the [ID](ComponentId) of each component explicitly defined in this bundle (ex: this excludes Required Components).
To iterate all components contributed by this bundle (including Required Components), see [`BundleInfo::iter_contributed_components`]

```rust
fn iter_explicit_components(self: &Self) -> impl Trait
```



