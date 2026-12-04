# parlance

Fundamental text property types.

This crate is intended as a lightweight, `no_std`-friendly vocabulary layer that can be shared
across style systems, text layout engines, and font tooling. It focuses on small, typed
representations of common “leaf” concepts (weights, widths, OpenType tags, language tags, etc).

## Features

- `std` (enabled by default): This is currently unused and is provided for forward compatibility.
- `bytemuck`: Implement traits from `bytemuck` on [`GenericFamily`], [`BidiLevel`] and
  [`NormalizedCoord`].

## Example

```
use parlance::{Language, Tag};

let tag = Tag::parse("wght").unwrap();
assert_eq!(tag.to_bytes(), *b"wght");

let lang = Language::parse("zh-Hans-CN").unwrap();
assert_eq!(lang.as_str(), "zh-Hans-CN");
assert_eq!(lang.language(), "zh");
assert_eq!(lang.script(), Some("Hans"));
assert_eq!(lang.region(), Some("CN"));
```

## Modules

### [`bidi`](bidi.md)

*1 struct, 3 enums*

### [`font`](font.md)

*1 enum, 2 structs*

### [`font_family`](font_family.md)

*1 struct, 3 enums*

### [`generic_family`](generic_family.md)

*1 enum*

### [`language`](language.md)

*1 enum, 1 struct*

### [`normalized_coord`](normalized_coord.md)

*1 struct*

### [`script`](script.md)

*1 enum, 1 struct*

### [`script::Script`](script/Script.md)

*1 function*

### [`tag`](tag.md)

*1 enum, 4 structs*

### [`text`](text.md)

*5 enums*

