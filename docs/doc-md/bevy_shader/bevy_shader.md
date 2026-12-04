**bevy_shader**

# Module: bevy_shader

## Contents

**Modules**

- [`prelude`](#prelude) - The shader prelude.

**Macros**

- [`load_shader_library`](#load_shader_library) - Inline shader as an `embedded_asset` and load it permanently.

---

## bevy_shader::load_shader_library

*Declarative Macro*

Inline shader as an `embedded_asset` and load it permanently.

This works around a limitation of the shader loader not properly loading
dependencies of shaders.

```rust
macro_rules! load_shader_library {
    ($asset_server_provider: expr, $path: literal $(, $settings: expr)?) => { ... };
}
```



## Module: prelude

The shader prelude.

This includes the most common types in this crate, re-exported for your convenience.



