**ron > value > raw**

# Module: value::raw

## Contents

**Structs**

- [`RawValue`](#rawvalue)

---

## ron::value::raw::RawValue

*Struct*

**Methods:**

- `fn get_ron(self: &Self) -> &str` - Get the inner raw RON string, which is guaranteed to contain valid RON.
- `fn from_ron(ron: &str) -> SpannedResult<&Self>` - Helper function to validate a RON string and turn it into a
- `fn from_boxed_ron(ron: Box<str>) -> SpannedResult<Box<Self>>` - Helper function to validate a RON string and turn it into a
- `fn into_rust<'de, T>(self: &'de Self) -> SpannedResult<T>` - Helper function to deserialize the inner RON string into `T`.
- `fn from_rust<T>(value: &T) -> Result<Box<Self>, Error>` - Helper function to serialize `value` into a RON string.
- `fn trim(self: &Self) -> &Self` - Trims any leadning and trailing whitespace off the raw RON string,
- `fn trim_boxed(self: Box<Self>) -> Box<Self>` - Trims any leadning and trailing whitespace off the boxed raw RON string,

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **ToOwned**
  - `fn to_owned(self: &Self) -> <Self as >::Owned`



