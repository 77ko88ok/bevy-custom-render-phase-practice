**windows_collections > bindings**

# Module: bindings

## Contents

**Structs**

- [`IIterable`](#iiterable)
- [`IIterator`](#iiterator)
- [`IKeyValuePair`](#ikeyvaluepair)
- [`IMap`](#imap)
- [`IMapView`](#imapview)
- [`IVector`](#ivector)
- [`IVectorView`](#ivectorview)

**Traits**

- [`IIterable_Impl`](#iiterable_impl)
- [`IIterator_Impl`](#iiterator_impl)
- [`IKeyValuePair_Impl`](#ikeyvaluepair_impl)
- [`IMapView_Impl`](#imapview_impl)
- [`IMap_Impl`](#imap_impl)
- [`IVectorView_Impl`](#ivectorview_impl)
- [`IVector_Impl`](#ivector_impl)

---

## windows_collections::bindings::IIterable

*Struct*

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn First(self: &Self) -> windows_core::Result<IIterator<T>>`

**Traits:** Eq, Interface, CanInto, CanInto

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(values: Vec<<T as >::Default>) -> Self`



## windows_collections::bindings::IIterable_Impl

*Trait*

**Methods:**

- `First`



## windows_collections::bindings::IIterator

*Struct*

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn Current(self: &Self) -> windows_core::Result<T>`
- `fn HasCurrent(self: &Self) -> windows_core::Result<bool>`
- `fn MoveNext(self: &Self) -> windows_core::Result<bool>`
- `fn GetMany(self: &Self, items: & mut [<T as windows_core::Type>::Default]) -> windows_core::Result<u32>`

**Traits:** Eq, Interface, CanInto, CanInto

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`



## windows_collections::bindings::IIterator_Impl

*Trait*

**Methods:**

- `Current`
- `HasCurrent`
- `MoveNext`
- `GetMany`



## windows_collections::bindings::IKeyValuePair

*Struct*

**Generic Parameters:**
- K
- V

**Tuple Struct**: `()`

**Methods:**

- `fn Key(self: &Self) -> windows_core::Result<K>`
- `fn Value(self: &Self) -> windows_core::Result<V>`

**Traits:** Interface, CanInto, CanInto, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## windows_collections::bindings::IKeyValuePair_Impl

*Trait*

**Methods:**

- `Key`
- `Value`



## windows_collections::bindings::IMap

*Struct*

**Generic Parameters:**
- K
- V

**Tuple Struct**: `()`

**Methods:**

- `fn Lookup<P0>(self: &Self, key: P0) -> windows_core::Result<V>`
- `fn Size(self: &Self) -> windows_core::Result<u32>`
- `fn HasKey<P0>(self: &Self, key: P0) -> windows_core::Result<bool>`
- `fn GetView(self: &Self) -> windows_core::Result<IMapView<K, V>>`
- `fn Insert<P0, P1>(self: &Self, key: P0, value: P1) -> windows_core::Result<bool>`
- `fn Remove<P0>(self: &Self, key: P0) -> windows_core::Result<()>`
- `fn Clear(self: &Self) -> windows_core::Result<()>`
- `fn First(self: &Self) -> windows_core::Result<IIterator<IKeyValuePair<K, V>>>`

**Traits:** CanInto, Interface, CanInto, CanInto, Eq

**Trait Implementations:**

- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## windows_collections::bindings::IMapView

*Struct*

**Generic Parameters:**
- K
- V

**Tuple Struct**: `()`

**Methods:**

- `fn Lookup<P0>(self: &Self, key: P0) -> windows_core::Result<V>`
- `fn Size(self: &Self) -> windows_core::Result<u32>`
- `fn HasKey<P0>(self: &Self, key: P0) -> windows_core::Result<bool>`
- `fn Split(self: &Self, first: & mut Option<IMapView<K, V>>, second: & mut Option<IMapView<K, V>>) -> windows_core::Result<()>`
- `fn First(self: &Self) -> windows_core::Result<IIterator<IKeyValuePair<K, V>>>`

**Traits:** Interface, CanInto, CanInto, CanInto, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(map: std::collections::BTreeMap<<K as >::Default, <V as >::Default>) -> Self`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`



## windows_collections::bindings::IMapView_Impl

*Trait*

**Methods:**

- `Lookup`
- `Size`
- `HasKey`
- `Split`



## windows_collections::bindings::IMap_Impl

*Trait*

**Methods:**

- `Lookup`
- `Size`
- `HasKey`
- `GetView`
- `Insert`
- `Remove`
- `Clear`



## windows_collections::bindings::IVector

*Struct*

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn GetAt(self: &Self, index: u32) -> windows_core::Result<T>`
- `fn Size(self: &Self) -> windows_core::Result<u32>`
- `fn GetView(self: &Self) -> windows_core::Result<IVectorView<T>>`
- `fn IndexOf<P0>(self: &Self, value: P0, index: & mut u32) -> windows_core::Result<bool>`
- `fn SetAt<P1>(self: &Self, index: u32, value: P1) -> windows_core::Result<()>`
- `fn InsertAt<P1>(self: &Self, index: u32, value: P1) -> windows_core::Result<()>`
- `fn RemoveAt(self: &Self, index: u32) -> windows_core::Result<()>`
- `fn Append<P0>(self: &Self, value: P0) -> windows_core::Result<()>`
- `fn RemoveAtEnd(self: &Self) -> windows_core::Result<()>`
- `fn Clear(self: &Self) -> windows_core::Result<()>`
- `fn GetMany(self: &Self, startindex: u32, items: & mut [<T as windows_core::Type>::Default]) -> windows_core::Result<u32>`
- `fn ReplaceAll(self: &Self, items: &[<T as windows_core::Type>::Default]) -> windows_core::Result<()>`
- `fn First(self: &Self) -> windows_core::Result<IIterator<T>>`

**Traits:** Interface, CanInto, CanInto, Eq, CanInto

**Trait Implementations:**

- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## windows_collections::bindings::IVectorView

*Struct*

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn GetAt(self: &Self, index: u32) -> windows_core::Result<T>`
- `fn Size(self: &Self) -> windows_core::Result<u32>`
- `fn IndexOf<P0>(self: &Self, value: P0, index: & mut u32) -> windows_core::Result<bool>`
- `fn GetMany(self: &Self, startindex: u32, items: & mut [<T as windows_core::Type>::Default]) -> windows_core::Result<u32>`
- `fn First(self: &Self) -> windows_core::Result<IIterator<T>>`

**Traits:** Interface, CanInto, CanInto, Eq, CanInto

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(values: Vec<<T as >::Default>) -> Self`
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`



## windows_collections::bindings::IVectorView_Impl

*Trait*

**Methods:**

- `GetAt`
- `Size`
- `IndexOf`
- `GetMany`



## windows_collections::bindings::IVector_Impl

*Trait*

**Methods:**

- `GetAt`
- `Size`
- `GetView`
- `IndexOf`
- `SetAt`
- `InsertAt`
- `RemoveAt`
- `Append`
- `RemoveAtEnd`
- `Clear`
- `GetMany`
- `ReplaceAll`



