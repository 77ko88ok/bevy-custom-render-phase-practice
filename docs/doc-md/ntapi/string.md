**ntapi > string**

# Module: string

## Contents

**Structs**

- [`UTF16Const`](#utf16const) - A wrapper over UTF16 string constants.
- [`UTF8Const`](#utf8const) - A wrapper over UTF8 string constants.

---

## ntapi::string::UTF16Const

*Struct*

A wrapper over UTF16 string constants.

**Tuple Struct**: `(&'static [u16])`

**Methods:**

- `fn as_ptr(self: &Self) -> *const u16`
- `fn as_mut_ptr(self: &Self) -> *mut u16`
- `fn len(self: &Self) -> usize`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> UTF16Const`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[u16]`



## ntapi::string::UTF8Const

*Struct*

A wrapper over UTF8 string constants.

**Tuple Struct**: `(&'static str)`

**Methods:**

- `fn as_ptr(self: &Self) -> *const i8`
- `fn as_mut_ptr(self: &Self) -> *mut i8`
- `fn len(self: &Self) -> usize`
- `fn as_str(self: &Self) -> &str`

**Traits:** Copy

**Trait Implementations:**

- **AsRef**
  - `fn as_ref(self: &Self) -> &str`
- **Clone**
  - `fn clone(self: &Self) -> UTF8Const`



