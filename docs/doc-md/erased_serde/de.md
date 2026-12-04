**erased_serde > de**

# Module: de

## Contents

**Structs**

- [`Out`](#out)
- [`Variant`](#variant)

**Functions**

- [`deserialize`](#deserialize) - Deserialize a value of type `T` from the given trait object.

**Traits**

- [`DeserializeSeed`](#deserializeseed)
- [`Deserializer`](#deserializer) - An object-safe equivalent of Serde's `Deserializer` trait.
- [`EnumAccess`](#enumaccess)
- [`MapAccess`](#mapaccess)
- [`SeqAccess`](#seqaccess)
- [`Visitor`](#visitor)

---

## erased_serde::de::DeserializeSeed

*Trait*

**Methods:**

- `erased_deserialize_seed`



## erased_serde::de::Deserializer

*Trait*

An object-safe equivalent of Serde's `Deserializer` trait.

Any implementation of Serde's `Deserializer` can be converted to a
`&dyn erased_serde::Deserializer` or `Box<dyn erased_serde::Deserializer>`
trait object using `erased_serde::Deserializer::erase`.

```rust
use erased_serde::Deserializer;
use std::collections::BTreeMap as Map;

fn main() {
    static JSON: &'static [u8] = br#"{"A": 65, "B": 66}"#;
    static CBOR: &'static [u8] = &[162, 97, 65, 24, 65, 97, 66, 24, 66];

    // Construct some deserializers.
    let json = &mut serde_json::Deserializer::from_slice(JSON);
    let cbor = &mut serde_cbor::Deserializer::from_slice(CBOR);

    // The values in this map are boxed trait objects, which is not possible
    // with the normal serde::Deserializer because of object safety.
    let mut formats: Map<&str, Box<dyn Deserializer>> = Map::new();
    formats.insert("json", Box::new(<dyn Deserializer>::erase(json)));
    formats.insert("cbor", Box::new(<dyn Deserializer>::erase(cbor)));

    // Pick a Deserializer out of the formats map.
    let format = formats.get_mut("json").unwrap();

    let data: Map<String, usize> = erased_serde::deserialize(format).unwrap();

    println!("{}", data["A"] + data["B"]);
}
```

This trait is sealed and can only be implemented via a
`serde::Deserializer<'de>` impl.

**Methods:**

- `erased_deserialize_any`
- `erased_deserialize_bool`
- `erased_deserialize_i8`
- `erased_deserialize_i16`
- `erased_deserialize_i32`
- `erased_deserialize_i64`
- `erased_deserialize_i128`
- `erased_deserialize_u8`
- `erased_deserialize_u16`
- `erased_deserialize_u32`
- `erased_deserialize_u64`
- `erased_deserialize_u128`
- `erased_deserialize_f32`
- `erased_deserialize_f64`
- `erased_deserialize_char`
- `erased_deserialize_str`
- `erased_deserialize_string`
- `erased_deserialize_bytes`
- `erased_deserialize_byte_buf`
- `erased_deserialize_option`
- `erased_deserialize_unit`
- `erased_deserialize_unit_struct`
- `erased_deserialize_newtype_struct`
- `erased_deserialize_seq`
- `erased_deserialize_tuple`
- `erased_deserialize_tuple_struct`
- `erased_deserialize_map`
- `erased_deserialize_struct`
- `erased_deserialize_identifier`
- `erased_deserialize_enum`
- `erased_deserialize_ignored_any`
- `erased_is_human_readable`



## erased_serde::de::EnumAccess

*Trait*

**Methods:**

- `erased_variant_seed`



## erased_serde::de::MapAccess

*Trait*

**Methods:**

- `erased_next_key`
- `erased_next_value`
- `erased_next_entry`
- `erased_size_hint`



## erased_serde::de::Out

*Struct*

**Tuple Struct**: `()`



## erased_serde::de::SeqAccess

*Trait*

**Methods:**

- `erased_next_element`
- `erased_size_hint`



## erased_serde::de::Variant

*Struct*

**Generic Parameters:**
- 'de



## erased_serde::de::Visitor

*Trait*

**Methods:**

- `erased_expecting`
- `erased_visit_bool`
- `erased_visit_i8`
- `erased_visit_i16`
- `erased_visit_i32`
- `erased_visit_i64`
- `erased_visit_i128`
- `erased_visit_u8`
- `erased_visit_u16`
- `erased_visit_u32`
- `erased_visit_u64`
- `erased_visit_u128`
- `erased_visit_f32`
- `erased_visit_f64`
- `erased_visit_char`
- `erased_visit_str`
- `erased_visit_borrowed_str`
- `erased_visit_string`
- `erased_visit_bytes`
- `erased_visit_borrowed_bytes`
- `erased_visit_byte_buf`
- `erased_visit_none`
- `erased_visit_some`
- `erased_visit_unit`
- `erased_visit_newtype_struct`
- `erased_visit_seq`
- `erased_visit_map`
- `erased_visit_enum`



## erased_serde::de::deserialize

*Function*

Deserialize a value of type `T` from the given trait object.

```rust
use erased_serde::Deserializer;
use std::collections::BTreeMap as Map;

fn main() {
    static JSON: &'static [u8] = br#"{"A": 65, "B": 66}"#;
    static CBOR: &'static [u8] = &[162, 97, 65, 24, 65, 97, 66, 24, 66];

    // Construct some deserializers.
    let json = &mut serde_json::Deserializer::from_slice(JSON);
    let cbor = &mut serde_cbor::Deserializer::from_slice(CBOR);

    // The values in this map are boxed trait objects, which is not possible
    // with the normal serde::Deserializer because of object safety.
    let mut formats: Map<&str, Box<dyn Deserializer>> = Map::new();
    formats.insert("json", Box::new(<dyn Deserializer>::erase(json)));
    formats.insert("cbor", Box::new(<dyn Deserializer>::erase(cbor)));

    // Pick a Deserializer out of the formats map.
    let format = formats.get_mut("json").unwrap();

    let data: Map<String, usize> = erased_serde::deserialize(format).unwrap();

    println!("{}", data["A"] + data["B"]);
}
```

```rust
fn deserialize<'de, T>(deserializer: & mut dyn Deserializer) -> Result<T, crate::error::Error>
```



