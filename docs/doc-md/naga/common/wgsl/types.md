**naga > common > wgsl > types**

# Module: common::wgsl::types

## Contents

**Traits**

- [`TypeContext`](#typecontext) - A context for printing Naga IR types as WGSL.

---

## naga::common::wgsl::types::TypeContext

*Trait*

A context for printing Naga IR types as WGSL.

This trait's default methods [`write_type`] and
[`write_type_inner`] do the work of formatting types as WGSL.
Implementors must provide the remaining methods, to customize
behavior for the context at hand.

For example, the WGSL backend would provide an implementation of
[`type_name`] that handles hygienic renaming, whereas the WGSL
front end would simply show the name that was given in the source.

[`write_type`]: TypeContext::write_type
[`write_type_inner`]: TypeContext::write_type_inner
[`type_name`]: TypeContext::type_name

**Methods:**

- `lookup_type`: Return the [`Type`] referred to by `handle`.
- `type_name`: Return the name to be used for the type referred to by
- `write_override`: Write the WGSL form of `override` to `out`.
- `write_unnamed_struct`: Write a [`TypeInner::Struct`] for which we are unable to find a name.
- `write_non_wgsl_inner`: Write a [`TypeInner`] that has no representation as WGSL source,
- `write_non_wgsl_scalar`: Write a [`Scalar`] that has no representation as WGSL source,
- `write_type`: Write the type `ty` as it would appear in a value's declaration.
- `write_type_inner`: Write the [`TypeInner`] `inner` as it would appear in a value's declaration.
- `write_scalar`: Write the [`Scalar`] `scalar` as a WGSL type.
- `write_type_resolution`: Write the [`TypeResolution`] `resolution` as a WGSL type.
- `write_type_conclusion`
- `write_type_rule`
- `type_to_string`
- `type_resolution_to_string`
- `type_rule_to_string`



