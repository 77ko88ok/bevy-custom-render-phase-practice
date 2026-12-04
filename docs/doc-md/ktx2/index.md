# ktx2

Parser for the [ktx2](https://github.khronos.org/KTX-Specification/ktxspec.v2.html) texture container format.

## Features
- [x] Async reading
- [x] Parsing
- [x] Validating
- [x] [Data format description](https://github.khronos.org/KTX-Specification/ktxspec.v2.html#_data_format_descriptor)
- [x] [Key/value data](https://github.khronos.org/KTX-Specification/ktxspec.v2.html#_keyvalue_data)

## Example
```rust
// Crate instance of reader. This validates the header
# let file = include_bytes!("../data/test_tex.ktx2");
let mut reader = ktx2::Reader::new(file).expect("Can't create reader"); // Crate instance of reader.

// Get general texture information.
let header = reader.header();

// Read iterator over slices of each mipmap level.
let levels = reader.levels().collect::<Vec<_>>();
# let _ = (header, levels);
```

## MSRV

The minimum supported Rust version is 1.56. MSRV bumps are treated as breaking changes.

## Modules

### [`ktx2`](ktx2.md)

*1 constant, 1 module, 6 structs*

### [`Reader`](Reader.md)

*5 functions*

### [`dfd`](dfd.md)

*1 enum, 5 structs*

### [`dfd::Basic`](dfd/Basic.md)

*2 functions*

### [`dfd::Block`](dfd/Block.md)

*1 function*

### [`dfd::generate`](dfd/generate.md)

*1 enum*

### [`enums`](enums.md)

*5 structs*

### [`enums::Format`](enums/Format.md)

*1 function*

### [`error`](error.md)

*1 enum*

