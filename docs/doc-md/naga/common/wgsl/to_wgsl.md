**naga > common > wgsl > to_wgsl**

# Module: common::wgsl::to_wgsl

## Contents

**Functions**

- [`address_space_str`](#address_space_str) - Return the WGSL address space and access mode strings for `space`.

**Traits**

- [`ToWgsl`](#towgsl) - Types that can return the WGSL source representation of their
- [`TryToWgsl`](#trytowgsl) - Types that may be able to return the WGSL source representation

---

## naga::common::wgsl::to_wgsl::ToWgsl

*Trait*

Types that can return the WGSL source representation of their
values as a `'static` string.

This trait is specifically for types whose WGSL forms are simple
enough that they can always be returned as a static string.

- If only some values have a WGSL representation, consider
  implementing [`TryToWgsl`] instead.

- If a type's WGSL form requires dynamic formatting, so that
  returning a `&'static str` isn't feasible, consider implementing
  [`core::fmt::Display`] on some wrapper type instead.

**Methods:**

- `to_wgsl`: Return WGSL source code representation of `self`.



## naga::common::wgsl::to_wgsl::TryToWgsl

*Trait*

Types that may be able to return the WGSL source representation
for their values as a `'static` string.

This trait is specifically for types whose values are either
simple enough that their WGSL form can be represented a static
string, or aren't representable in WGSL at all.

- If all values in the type have `&'static str` representations in
  WGSL, consider implementing [`ToWgsl`] instead.

- If a type's WGSL form requires dynamic formatting, so that
  returning a `&'static str` isn't feasible, consider implementing
  [`core::fmt::Display`] on some wrapper type instead.

**Methods:**

- `try_to_wgsl`: Return the WGSL form of `self` as a `'static` string.
- `DESCRIPTION`: What kind of WGSL thing `Self` represents.
- `to_wgsl_for_diagnostics`: Return the WGSL form of `self` as appropriate for diagnostics.



## naga::common::wgsl::to_wgsl::address_space_str

*Function*

Return the WGSL address space and access mode strings for `space`.

Why don't we implement [`ToWgsl`] for [`AddressSpace`]?

In WGSL, the full form of a pointer type is `ptr<AS, T, AM>`, where:
- `AS` is the address space,
- `T` is the store type, and
- `AM` is the access mode.

Since the type `T` intervenes between the address space and the
access mode, there isn't really any individual WGSL grammar
production that corresponds to an [`AddressSpace`], so [`ToWgsl`]
is too simple-minded for this case.

Furthermore, we want to write `var<AS[, AM]>` for most address
spaces, but we want to just write `var foo: T` for handle types.

[`AddressSpace`]: crate::AddressSpace

```rust
fn address_space_str(space: crate::AddressSpace) -> (Option<&'static str>, Option<&'static str>)
```



