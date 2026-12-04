**wesl > resolver > Router**

# Module: resolver::Router

## Contents

**Functions**

- [`mount_resolver`](#mount_resolver) - Mount a resolver at a given path prefix.

---

## wesl::resolver::Router::mount_resolver

*Function*

Mount a resolver at a given path prefix.

All import paths starting with `prefix` will be dispatched to the resolver with
the suffix of the path. The prefix path must have an `Absolute` or `Package`
origin and the suffix path will be given an `Absolute` origin.

If none of the `prefix`es match, the fallback resolver will be used.

```rust
fn mount_resolver<impl Resolver + 'static>(self: & mut Self, prefix: ModulePath, resolver: impl Trait)
```



