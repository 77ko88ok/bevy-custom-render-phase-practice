**ron > ser**

# Module: ser

## Contents

**Modules**

- [`path_meta`](#path_meta) - Path-based metadata to serialize with a value.

**Structs**

- [`PrettyConfig`](#prettyconfig) - Pretty serializer configuration.
- [`Serializer`](#serializer) - The RON serializer.

**Functions**

- [`to_string`](#to_string) - Serializes `value` and returns it as string.
- [`to_string_pretty`](#to_string_pretty) - Serializes `value` in the recommended RON layout in a pretty way.
- [`to_writer`](#to_writer) - Serializes `value` into `writer`.
- [`to_writer_pretty`](#to_writer_pretty) - Serializes `value` into `writer` in a pretty way.

---

## ron::ser::PrettyConfig

*Struct*

Pretty serializer configuration.

# Examples

```
use ron::ser::PrettyConfig;

let my_config = PrettyConfig::new()
    .depth_limit(4)
    // definitely superior (okay, just joking)
    .indentor("\t");
```

**Fields:**
- `depth_limit: usize` - Limit the pretty-ness up to the given depth.
- `new_line: alloc::borrow::Cow<'static, str>` - New line string
- `indentor: alloc::borrow::Cow<'static, str>` - Indentation string
- `separator: alloc::borrow::Cow<'static, str>` - Separator string
- `struct_names: bool`
- `separate_tuple_members: bool` - Separate tuple members with indentation
- `enumerate_arrays: bool` - Enumerate array items in comments
- `extensions: crate::extensions::Extensions` - Enable extensions. Only configures `implicit_some`,
- `compact_arrays: bool` - Enable compact arrays, which do not insert new lines and indentation
- `escape_strings: bool` - Whether to serialize strings as escaped strings,
- `compact_structs: bool` - Enable compact structs, which do not insert new lines and indentation
- `compact_maps: bool` - Enable compact maps, which do not insert new lines and indentation
- `number_suffixes: bool` - Enable explicit number type suffixes like `1u16`
- `path_meta: Option<path_meta::Field>` - Additional path-based field metadata to serialize
- `compact_ranges: bool` - Enable compact range syntax, e.g. `0..5` instead of `(start: 0, end: 5)`.

**Methods:**

- `fn new() -> Self` - Creates a default [`PrettyConfig`].
- `fn depth_limit(self: Self, depth_limit: usize) -> Self` - Limits the pretty-formatting based on the number of indentations.
- `fn new_line<impl Into<Cow<'static, str>>>(self: Self, new_line: impl Trait) -> Self` - Configures the newlines used for serialization.
- `fn indentor<impl Into<Cow<'static, str>>>(self: Self, indentor: impl Trait) -> Self` - Configures the string sequence used for indentation.
- `fn separator<impl Into<Cow<'static, str>>>(self: Self, separator: impl Trait) -> Self` - Configures the string sequence used to separate items inline.
- `fn struct_names(self: Self, struct_names: bool) -> Self` - Configures whether to emit struct names.
- `fn separate_tuple_members(self: Self, separate_tuple_members: bool) -> Self` - Configures whether tuples are single- or multi-line.
- `fn enumerate_arrays(self: Self, enumerate_arrays: bool) -> Self` - Configures whether a comment shall be added to every array element,
- `fn compact_arrays(self: Self, compact_arrays: bool) -> Self` - Configures whether every array should be a single line (`true`)
- `fn extensions(self: Self, extensions: Extensions) -> Self` - Configures extensions
- `fn escape_strings(self: Self, escape_strings: bool) -> Self` - Configures whether strings should be serialized using escapes (true)
- `fn compact_structs(self: Self, compact_structs: bool) -> Self` - Configures whether every struct should be a single line (`true`)
- `fn compact_maps(self: Self, compact_maps: bool) -> Self` - Configures whether every map should be a single line (`true`)
- `fn number_suffixes(self: Self, number_suffixes: bool) -> Self` - Configures whether numbers should be printed without (`false`) or
- `fn compact_ranges(self: Self, compact_ranges: bool) -> Self` - Configures whether ranges should be serialized using compact syntax (`true`)

**Traits:** Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## ron::ser::Serializer

*Struct*

The RON serializer.

You can just use [`to_string`] for serializing a value.
If you want it pretty-printed, take a look at [`to_string_pretty`].

**Generic Parameters:**
- W

**Methods:**

- `fn new(writer: W, config: Option<PrettyConfig>) -> Result<Self>` - Creates a new [`Serializer`].
- `fn with_options(writer: W, config: Option<PrettyConfig>, options: &Options) -> Result<Self>` - Creates a new [`Serializer`].
- `fn into_inner(self: Self) -> W` - Unwrap the `Writer` from the `Serializer`.



## Module: path_meta

Path-based metadata to serialize with a value.

Path-based in this context means that the metadata is linked
to the data in a relative and hierarchical fashion by tracking
the current absolute path of the field being serialized.

# Example

```
# use ron::ser::{PrettyConfig, path_meta::Field};

#[derive(serde::Serialize)]
struct Creature {
    seconds_since_existing: usize,
    linked: Option<Box<Self>>,
}

let mut config = PrettyConfig::default();

config
    .path_meta
    // The path meta defaults to no root structure,
    // so we either provide a prebuilt one or initialize
    // an empty one to build.
    .get_or_insert_with(Field::empty)
    .build_fields(|fields| {
        fields
            // Get or insert the named field
            .field("seconds_since_existing")
            .with_doc("Outer seconds_since_existing");
        fields
            .field("linked")
            // Doc metadata is serialized preceded by three forward slashes and a space for each line
            .with_doc("Optional.\nProvide another creature to be wrapped.")
            // Even though it's another Creature, the fields have different paths, so they are addressed separately.
            .build_fields(|fields| {
                fields
                    .field("seconds_since_existing")
                    .with_doc("Inner seconds_since_existing");
            });
    });

let value = Creature {
    seconds_since_existing: 0,
    linked: Some(Box::new(Creature {
        seconds_since_existing: 0,
        linked: None,
    })),
};

let s = ron::ser::to_string_pretty(&value, config).unwrap();

assert_eq!(s, r#"(
    /// Outer seconds_since_existing
    seconds_since_existing: 0,
    /// Optional.
    /// Provide another creature to be wrapped.
    linked: Some((
        /// Inner seconds_since_existing
        seconds_since_existing: 0,
        linked: None,
    )),
)"#);
```

# Identical paths

Especially in enums and tuples it's possible for fields
to share a path, thus being unable to be addressed separately.

```no_run
enum Kind {
    A {
        field: (),
    },  // ^
        // cannot be addressed separately because they have the same path
    B { // v
        field: (),
    },
}
```

```no_run
struct A {
    field: (),
}

struct B {
    field: (),
}

type Value = (
    A,
 // ^
 // These are different types, but they share the path `field`
 // v
    B,
);
```



## ron::ser::to_string

*Function*

Serializes `value` and returns it as string.

This function does not generate any newlines or nice formatting;
if you want that, you can use [`to_string_pretty`] instead.

```rust
fn to_string<T>(value: &T) -> crate::Result<alloc::string::String>
```



## ron::ser::to_string_pretty

*Function*

Serializes `value` in the recommended RON layout in a pretty way.

```rust
fn to_string_pretty<T>(value: &T, config: PrettyConfig) -> crate::Result<alloc::string::String>
```



## ron::ser::to_writer

*Function*

Serializes `value` into `writer`.

This function does not generate any newlines or nice formatting;
if you want that, you can use [`to_writer_pretty`] instead.

`writer` is required to implement [`core::fmt::Write`]. To use [`std::io::Write`] instead,
see [`Options::to_io_writer`](crate::options::Options::to_io_writer).

```rust
fn to_writer<W, T>(writer: W, value: &T) -> crate::Result<()>
```



## ron::ser::to_writer_pretty

*Function*

Serializes `value` into `writer` in a pretty way.

`writer` is required to implement [`core::fmt::Write`]. To use [`std::io::Write`] instead,
see [`Options::to_io_writer_pretty`](crate::options::Options::to_io_writer_pretty).

```rust
fn to_writer_pretty<W, T>(writer: W, value: &T, config: PrettyConfig) -> crate::Result<()>
```



