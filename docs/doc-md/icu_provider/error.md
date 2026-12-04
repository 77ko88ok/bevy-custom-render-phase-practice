**icu_provider > error**

# Module: error

## Contents

**Structs**

- [`DataError`](#dataerror) - The error type for ICU4X data provider operations.

**Enums**

- [`DataErrorKind`](#dataerrorkind) - A list specifying general categories of data provider error.

**Traits**

- [`ResultDataError`](#resultdataerror) - Extension trait for `Result<T, DataError>`.

---

## icu_provider::error::DataError

*Struct*

The error type for ICU4X data provider operations.

To create one of these, either start with a [`DataErrorKind`] or use [`DataError::custom()`].

# Example

Create a [`DataErrorKind::IdentifierNotFound`] error and attach a data request for context:

```no_run
# use icu_provider::prelude::*;
let marker: DataMarkerInfo = unimplemented!();
let req: DataRequest = unimplemented!();
DataErrorKind::IdentifierNotFound.with_req(marker, req);
```

Create a named custom error:

```
# use icu_provider::prelude::*;
DataError::custom("This is an example error");
```

**Fields:**
- `kind: DataErrorKind` - Broad category of the error.
- `marker: Option<crate::marker::DataMarkerId>` - The data marker of the request, if available.
- `str_context: Option<&'static str>` - Additional context, if available.
- `silent: bool` - Whether this error was created in silent mode to not log.

**Methods:**

- `fn custom(str_context: &'static str) -> Self` - Returns a new, empty [`DataError`] with kind Custom and a string error message.
- `fn with_marker(self: Self, marker: DataMarkerInfo) -> Self` - Sets the data marker of a [`DataError`], returning a modified error.
- `fn with_str_context(self: Self, context: &'static str) -> Self` - Sets the string context of a [`DataError`], returning a modified error.
- `fn with_type_context<T>(self: Self) -> Self` - Sets the string context of a [`DataError`] to the given type name, returning a modified error.
- `fn with_req(self: Self, marker: DataMarkerInfo, req: DataRequest) -> Self` - Logs the data error with the given request, returning an error containing the data marker.
- `fn with_display_context<D>(self: Self, context: &D) -> Self` - Logs the data error with the given context, then return self.
- `fn with_debug_context<D>(self: Self, context: &D) -> Self` - Logs the data error with the given context, then return self.

**Traits:** Eq, Copy, Error

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## icu_provider::error::DataErrorKind

*Enum*

A list specifying general categories of data provider error.

Errors may be caused either by a malformed request or by the data provider
not being able to fulfill a well-formed request.

**Variants:**
- `MarkerNotFound` - No data for the requested data marker. This is only returned by [`DynamicDataProvider`].
- `IdentifierNotFound` - There is data for the data marker, but not for this particular data identifier.
- `InvalidRequest` - The request is invalid, such as a request for a singleton marker containing a data identifier.
- `InconsistentData(DataMarkerInfo)` - The data for two [`DataMarker`]s is not consistent.
- `Downcast(&'static str)` - An error occured during [`Any`](core::any::Any) downcasting.
- `Deserialize` - An error occured during [`serde`] deserialization.
- `Custom` - An unspecified error occurred.

**Methods:**

- `fn into_error(self: Self) -> DataError` - Converts this [`DataErrorKind`] into a [`DataError`].
- `fn with_marker(self: Self, marker: DataMarkerInfo) -> DataError` - Creates a [`DataError`] with a data marker context.
- `fn with_str_context(self: Self, context: &'static str) -> DataError` - Creates a [`DataError`] with a string context.
- `fn with_type_context<T>(self: Self) -> DataError` - Creates a [`DataError`] with a type name context.
- `fn with_req(self: Self, marker: DataMarkerInfo, req: DataRequest) -> DataError` - Creates a [`DataError`] with a request context.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## icu_provider::error::ResultDataError

*Trait*

Extension trait for `Result<T, DataError>`.

**Methods:**

- `allow_identifier_not_found`: Propagates all errors other than [`DataErrorKind::IdentifierNotFound`], and returns `None` in that case.



