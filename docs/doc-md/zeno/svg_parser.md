**zeno > svg_parser**

# Module: svg_parser

## Contents

**Structs**

- [`SvgCommands`](#svgcommands)

**Functions**

- [`validate_svg`](#validate_svg) - Returns an error indicating the first position of invalid SVG path data.

---

## zeno::svg_parser::SvgCommands

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `pos: usize`
- `error: bool`
- `done: bool`



## zeno::svg_parser::validate_svg

*Function*

Returns an error indicating the first position of invalid SVG path data.

```rust
fn validate_svg(svg: &str) -> Result<(), usize>
```



