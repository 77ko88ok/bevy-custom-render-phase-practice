**erased_serde > ser**

# Module: ser

## Contents

**Enums**

- [`ErrorImpl`](#errorimpl)

**Functions**

- [`serialize`](#serialize) - Serialize the given type-erased serializable value.

**Traits**

- [`Serialize`](#serialize) - An object-safe equivalent of Serde's `Serialize` trait.
- [`SerializeMap`](#serializemap)
- [`SerializeSeq`](#serializeseq)
- [`SerializeStruct`](#serializestruct)
- [`SerializeStructVariant`](#serializestructvariant)
- [`SerializeTuple`](#serializetuple)
- [`SerializeTupleStruct`](#serializetuplestruct)
- [`SerializeTupleVariant`](#serializetuplevariant)
- [`Serializer`](#serializer) - An object-safe equivalent of Serde's `Serializer` trait.

---

## erased_serde::ser::ErrorImpl

*Enum*

**Variants:**
- `ShortCircuit`
- `Custom(alloc::boxed::Box<alloc::string::String>)`



## erased_serde::ser::Serialize

*Trait*

An object-safe equivalent of Serde's `Serialize` trait.

Any implementation of Serde's `Serialize` converts seamlessly to a
`&dyn erased_serde::Serialize` or `Box<dyn erased_serde::Serialize>` trait
object.

```rust
use erased_serde::{Serialize, Serializer};
use std::collections::BTreeMap as Map;
use std::io;

fn main() {
    // Construct some serializers.
    let json = &mut serde_json::Serializer::new(io::stdout());
    let cbor = &mut serde_cbor::Serializer::new(serde_cbor::ser::IoWrite::new(io::stdout()));

    // The values in this map are boxed trait objects. Ordinarily this would not
    // be possible with serde::Serializer because of object safety, but type
    // erasure makes it possible with erased_serde::Serializer.
    let mut formats: Map<&str, Box<dyn Serializer>> = Map::new();
    formats.insert("json", Box::new(<dyn Serializer>::erase(json)));
    formats.insert("cbor", Box::new(<dyn Serializer>::erase(cbor)));

    // These are boxed trait objects as well. Same thing here - type erasure
    // makes this possible.
    let mut values: Map<&str, Box<dyn Serialize>> = Map::new();
    values.insert("vec", Box::new(vec!["a", "b"]));
    values.insert("int", Box::new(65536));

    // Pick a Serializer out of the formats map.
    let format = formats.get_mut("json").unwrap();

    // Pick a Serialize out of the values map.
    let value = values.get("vec").unwrap();

    // This line prints `["a","b"]` to stdout.
    value.erased_serialize(format).unwrap();
}
```

This trait is sealed and can only be implemented via a `serde::Serialize`
impl.

**Methods:**

- `erased_serialize`



## erased_serde::ser::SerializeMap

*Trait*

**Methods:**

- `erased_serialize_key`
- `erased_serialize_value`
- `erased_serialize_entry`
- `erased_end`



## erased_serde::ser::SerializeSeq

*Trait*

**Methods:**

- `erased_serialize_element`
- `erased_end`



## erased_serde::ser::SerializeStruct

*Trait*

**Methods:**

- `erased_serialize_field`
- `erased_skip_field`
- `erased_end`



## erased_serde::ser::SerializeStructVariant

*Trait*

**Methods:**

- `erased_serialize_field`
- `erased_skip_field`
- `erased_end`



## erased_serde::ser::SerializeTuple

*Trait*

**Methods:**

- `erased_serialize_element`
- `erased_end`



## erased_serde::ser::SerializeTupleStruct

*Trait*

**Methods:**

- `erased_serialize_field`
- `erased_end`



## erased_serde::ser::SerializeTupleVariant

*Trait*

**Methods:**

- `erased_serialize_field`
- `erased_end`



## erased_serde::ser::Serializer

*Trait*

An object-safe equivalent of Serde's `Serializer` trait.

Any implementation of Serde's `Serializer` can be converted to a
`&dyn erased_serde::Serializer` or `Box<dyn erased_serde::Serializer>` trait
object using `erased_serde::Serializer::erase`.

```rust
use erased_serde::{Serialize, Serializer};
use std::collections::BTreeMap as Map;
use std::io;

fn main() {
    // Construct some serializers.
    let json = &mut serde_json::Serializer::new(io::stdout());
    let cbor = &mut serde_cbor::Serializer::new(serde_cbor::ser::IoWrite::new(io::stdout()));

    // The values in this map are boxed trait objects. Ordinarily this would not
    // be possible with serde::Serializer because of object safety, but type
    // erasure makes it possible with erased_serde::Serializer.
    let mut formats: Map<&str, Box<dyn Serializer>> = Map::new();
    formats.insert("json", Box::new(<dyn Serializer>::erase(json)));
    formats.insert("cbor", Box::new(<dyn Serializer>::erase(cbor)));

    // These are boxed trait objects as well. Same thing here - type erasure
    // makes this possible.
    let mut values: Map<&str, Box<dyn Serialize>> = Map::new();
    values.insert("vec", Box::new(vec!["a", "b"]));
    values.insert("int", Box::new(65536));

    // Pick a Serializer out of the formats map.
    let format = formats.get_mut("json").unwrap();

    // Pick a Serialize out of the values map.
    let value = values.get("vec").unwrap();

    // This line prints `["a","b"]` to stdout.
    value.erased_serialize(format).unwrap();
}
```

This trait is sealed and can only be implemented via a `serde::Serializer`
impl.

**Methods:**

- `erased_serialize_bool`
- `erased_serialize_i8`
- `erased_serialize_i16`
- `erased_serialize_i32`
- `erased_serialize_i64`
- `erased_serialize_i128`
- `erased_serialize_u8`
- `erased_serialize_u16`
- `erased_serialize_u32`
- `erased_serialize_u64`
- `erased_serialize_u128`
- `erased_serialize_f32`
- `erased_serialize_f64`
- `erased_serialize_char`
- `erased_serialize_str`
- `erased_serialize_bytes`
- `erased_serialize_none`
- `erased_serialize_some`
- `erased_serialize_unit`
- `erased_serialize_unit_struct`
- `erased_serialize_unit_variant`
- `erased_serialize_newtype_struct`
- `erased_serialize_newtype_variant`
- `erased_serialize_seq`
- `erased_serialize_tuple`
- `erased_serialize_tuple_struct`
- `erased_serialize_tuple_variant`
- `erased_serialize_map`
- `erased_serialize_struct`
- `erased_serialize_struct_variant`
- `erased_collect_str`
- `erased_is_human_readable`



## erased_serde::ser::serialize

*Function*

Serialize the given type-erased serializable value.

This can be used to implement `serde::Serialize` for trait objects that have
`erased_serde::Serialize` as a supertrait.

```
trait Event: erased_serde::Serialize {
    /* ... */
}

impl<'a> serde::Serialize for dyn Event + 'a {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        erased_serde::serialize(self, serializer)
    }
}
```

Since this is reasonably common, the `serialize_trait_object!` macro
generates such a Serialize impl.

```
use erased_serde::serialize_trait_object;
#
# trait Event: erased_serde::Serialize {}

serialize_trait_object!(Event);
```

```rust
fn serialize<T, S>(value: &T, serializer: S) -> Result<<S as >::Ok, <S as >::Error>
```



