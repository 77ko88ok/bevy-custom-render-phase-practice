**radsort > unopt**

# Module: unopt

## Contents

**Functions**

- [`sort`](#sort) - Version of [`sort`](../fn.sort.html) which does not skip digits (bytes).
- [`sort_by_cached_key`](#sort_by_cached_key) - Version of [`sort_by_cached_key`](../fn.sort_by_cached_key.html) which does not skip digits (bytes).
- [`sort_by_key`](#sort_by_key) - Version of [`sort_by_key`](../fn.sort_by_key.html) which does not skip digits (bytes).

---

## radsort::unopt::sort

*Function*

Version of [`sort`](../fn.sort.html) which does not skip digits (bytes).

See the [module documentation](./index.html) for more details.

```rust
fn sort<T>(slice: & mut [T])
```



## radsort::unopt::sort_by_cached_key

*Function*

Version of [`sort_by_cached_key`](../fn.sort_by_cached_key.html) which does not skip digits (bytes).

See the [module documentation](./index.html) for more details.

```rust
fn sort_by_cached_key<T, F, K>(slice: & mut [T], key_fn: F)
```



## radsort::unopt::sort_by_key

*Function*

Version of [`sort_by_key`](../fn.sort_by_key.html) which does not skip digits (bytes).

See the [module documentation](./index.html) for more details.

```rust
fn sort_by_key<T, F, K>(slice: & mut [T], key_fn: F)
```



