**erased_serde > ser > erase**

# Module: ser::erase

## Contents

**Enums**

- [`Serializer`](#serializer)

---

## erased_serde::ser::erase::Serializer

*Enum*

**Generic Parameters:**
- S

**Variants:**
- `Ready(S)`
- `Seq(<S as >::SerializeSeq)`
- `Tuple(<S as >::SerializeTuple)`
- `TupleStruct(<S as >::SerializeTupleStruct)`
- `TupleVariant(<S as >::SerializeTupleVariant)`
- `Map(<S as >::SerializeMap)`
- `Struct(<S as >::SerializeStruct)`
- `StructVariant(<S as >::SerializeStructVariant)`
- `Error(<S as >::Error)`
- `Complete(<S as >::Ok)`
- `Unusable`



