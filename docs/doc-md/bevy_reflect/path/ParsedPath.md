**bevy_reflect > path > ParsedPath**

# Module: path::ParsedPath

## Contents

**Functions**

- [`parse`](#parse) - Parses a [`ParsedPath`] from a string.
- [`push_field`](#push_field) - Append a field access to the end of the path.

---

## bevy_reflect::path::ParsedPath::parse

*Function*

Parses a [`ParsedPath`] from a string.

Returns an error if the string does not represent a valid path to an element.

The exact format for path strings can be found in the documentation for [`GetPath`].
In short, though, a path consists of one or more chained accessor strings.
These are:
- Named field access (`.field`)
- Unnamed field access (`.1`)
- Field index access (`#0`)
- Sequence access (`[2]`)

[`OffsetAccess::offset`] will be `Some` for paths parsed by this method.

# Example
```
# use bevy_reflect::{ParsedPath, Reflect, ReflectPath};
#[derive(Reflect)]
struct Player {
  inventory: Inventory,
}

#[derive(Reflect)]
struct Inventory {
  item: Item,
}

#[derive(Reflect)]
struct Item(f32, Vec<Option<u32>>);

let player = Player {
  inventory: Inventory {
    item: Item(3.14, vec![None, None, Some(123)])
  },
};

let parsed_path = ParsedPath::parse("inventory#0.1[2].0").unwrap();
// Breakdown:
//   "inventory" - Access struct field named "inventory"
//   "#0" - Access struct field at index 0
//   ".1" - Access tuple struct field at index 1
//   "[2]" - Access list element at index 2
//   ".0" - Access tuple variant field at index 0

assert_eq!(parsed_path.element::<u32>(&player).unwrap(), &123);
```

```rust
fn parse(string: &str) -> Result<Self, ReflectPathError>
```



## bevy_reflect::path::ParsedPath::push_field

*Function*

Append a field access to the end of the path.

[`OffsetAccess::offset`] will be `None` for the added access.

```rust
fn push_field<impl Into<Cow<'static, str>>>(self: & mut Self, field: impl Trait) -> & mut Self
```



