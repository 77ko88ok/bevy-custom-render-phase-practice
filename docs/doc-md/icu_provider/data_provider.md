**icu_provider > data_provider**

# Module: data_provider

## Contents

**Structs**

- [`DataProviderWithMarker`](#dataproviderwithmarker) - A [`DataProvider`] associated with a specific marker.

**Traits**

- [`BoundDataProvider`](#bounddataprovider) - A data provider that loads data for a specific data type.
- [`DataProvider`](#dataprovider) - A data provider that loads data for a specific [`DataMarkerInfo`].
- [`DryDataProvider`](#drydataprovider) - A data provider that can determine whether it can load a particular data identifier,
- [`DynamicDataProvider`](#dynamicdataprovider) - A data provider that loads data for a specific data type.
- [`DynamicDryDataProvider`](#dynamicdrydataprovider) - A dynanmic data provider that can determine whether it can load a particular data identifier,
- [`IterableDataProvider`](#iterabledataprovider) - A [`DataProvider`] that can iterate over all supported [`DataIdentifierCow`]s.
- [`IterableDynamicDataProvider`](#iterabledynamicdataprovider) - A [`DynamicDataProvider`] that can iterate over all supported [`DataIdentifierCow`]s for a certain marker.

---

## icu_provider::data_provider::BoundDataProvider

*Trait*

A data provider that loads data for a specific data type.

Unlike [`DataProvider`], the provider is bound to a specific marker ahead of time.

This crate provides [`DataProviderWithMarker`] which implements this trait on a single provider
with a single marker. However, this trait can also be implemented on providers that fork between
multiple markers that all return the same data type. For example, it can abstract over many
calendar systems in the datetime formatter.

**Methods:**

- `load_bound`: Query the provider for data, returning the result.
- `bound_marker`: Returns the [`DataMarkerInfo`] that this provider uses for loading data.



## icu_provider::data_provider::DataProvider

*Trait*

A data provider that loads data for a specific [`DataMarkerInfo`].

**Methods:**

- `load`: Query the provider for data, returning the result.



## icu_provider::data_provider::DataProviderWithMarker

*Struct*

A [`DataProvider`] associated with a specific marker.

Implements [`BoundDataProvider`].

**Generic Parameters:**
- M
- P

**Methods:**

- `fn new(inner: P) -> Self` - Creates a [`DataProviderWithMarker`] from a [`DataProvider`] with a [`DataMarker`].

**Trait Implementations:**

- **BoundDataProvider**
  - `fn load_bound(self: &Self, req: DataRequest) -> Result<DataResponse<M0>, DataError>`
  - `fn bound_marker(self: &Self) -> DataMarkerInfo`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_provider::data_provider::DryDataProvider

*Trait*

A data provider that can determine whether it can load a particular data identifier,
potentially cheaper than actually performing the load.

**Methods:**

- `dry_load`: This method goes through the motions of [`load`], but only returns the metadata.



## icu_provider::data_provider::DynamicDataProvider

*Trait*

A data provider that loads data for a specific data type.

Unlike [`DataProvider`], there may be multiple markers corresponding to the same data type.

**Methods:**

- `load_data`: Query the provider for data, returning the result.



## icu_provider::data_provider::DynamicDryDataProvider

*Trait*

A dynanmic data provider that can determine whether it can load a particular data identifier,
potentially cheaper than actually performing the load.

**Methods:**

- `dry_load_data`: This method goes through the motions of [`load_data`], but only returns the metadata.



## icu_provider::data_provider::IterableDataProvider

*Trait*

A [`DataProvider`] that can iterate over all supported [`DataIdentifierCow`]s.

The provider is not allowed to return `Ok` for requests that were not returned by `iter_ids`,
and must not fail with a [`DataErrorKind::IdentifierNotFound`] for requests that were returned.

✨ *Enabled with the `alloc` Cargo feature.*

**Methods:**

- `iter_ids`: Returns a set of [`DataIdentifierCow`].



## icu_provider::data_provider::IterableDynamicDataProvider

*Trait*

A [`DynamicDataProvider`] that can iterate over all supported [`DataIdentifierCow`]s for a certain marker.

The provider is not allowed to return `Ok` for requests that were not returned by `iter_ids`,
and must not fail with a [`DataErrorKind::IdentifierNotFound`] for requests that were returned.

✨ *Enabled with the `alloc` Cargo feature.*

**Methods:**

- `iter_ids_for_marker`: Given a [`DataMarkerInfo`], returns a set of [`DataIdentifierCow`].



