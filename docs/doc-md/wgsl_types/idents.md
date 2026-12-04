**wgsl_types > idents**

# Module: idents

## Contents

**Functions**

- [`iter_builtin_idents`](#iter_builtin_idents) - All built-in identifiers.

**Constants**

- [`BUILTIN_ALIAS_NAMES`](#builtin_alias_names) - Predeclared type aliases names.
- [`BUILTIN_CONSTRUCTOR_NAMES`](#builtin_constructor_names) - Built-in constructor identifiers (zero-value and value-constructors).
- [`BUILTIN_DECLARATION_NAMES`](#builtin_declaration_names) - Built-in variable and value declarations identifiers.
- [`BUILTIN_ENUMERANT_NAMES`](#builtin_enumerant_names) - Built-in enumerants identifiers.
- [`BUILTIN_FUNCTION_NAMES`](#builtin_function_names) - Built-in functions identifiers, excluding built-in constructors.
- [`BUILTIN_STRUCT_NAMES`](#builtin_struct_names) - Built-in `struct` identifiers.
- [`BUILTIN_TYPE_GENERATOR_NAMES`](#builtin_type_generator_names) - Built-in type-generators identifiers.
- [`BUILTIN_TYPE_NAMES`](#builtin_type_names) - Built-in types identifiers.
- [`RESERVED_WORDS`](#reserved_words) - Reserved WGSL identifiers.

---

## wgsl_types::idents::BUILTIN_ALIAS_NAMES

*Constant*: `&[&str]`

Predeclared type aliases names.



## wgsl_types::idents::BUILTIN_CONSTRUCTOR_NAMES

*Constant*: `&[&str]`

Built-in constructor identifiers (zero-value and value-constructors).

Reference: <https://www.w3.org/TR/WGSL/#constructor-builtin-function>



## wgsl_types::idents::BUILTIN_DECLARATION_NAMES

*Constant*: `&[&str]`

Built-in variable and value declarations identifiers.

There are none currently in WGSL.



## wgsl_types::idents::BUILTIN_ENUMERANT_NAMES

*Constant*: `&[&str]`

Built-in enumerants identifiers.

These enumerants are not context-dependent names, and can therefore be shadowed.

Reference: <https://www.w3.org/TR/WGSL/#predeclared-enumerants>



## wgsl_types::idents::BUILTIN_FUNCTION_NAMES

*Constant*: `&[&str]`

Built-in functions identifiers, excluding built-in constructors.

Reference: <https://www.w3.org/TR/WGSL/#builtin-functions>



## wgsl_types::idents::BUILTIN_STRUCT_NAMES

*Constant*: `&[&str]`

Built-in `struct` identifiers.



## wgsl_types::idents::BUILTIN_TYPE_GENERATOR_NAMES

*Constant*: `&[&str]`

Built-in type-generators identifiers.

Reference: <https://www.w3.org/TR/WGSL/#predeclared-types>



## wgsl_types::idents::BUILTIN_TYPE_NAMES

*Constant*: `&[&str]`

Built-in types identifiers.
Does not contain type-generators, see [`BUILTIN_TYPE_GENERATOR_NAMES`].

Reference: <https://www.w3.org/TR/WGSL/#predeclared-types>



## wgsl_types::idents::RESERVED_WORDS

*Constant*: `&[&str]`

Reserved WGSL identifiers.

* WESL keywords (`as`, `import`, `super`, `self`) are included.
* `binding_array` is not included if feature `naga-ext` is set.

Reference: <https://www.w3.org/TR/WGSL/#reserved-words>



## wgsl_types::idents::iter_builtin_idents

*Function*

All built-in identifiers.

```rust
fn iter_builtin_idents() -> impl Trait
```



