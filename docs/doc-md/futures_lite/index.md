# futures_lite

Futures, streams, and async I/O combinators.

This crate is a subset of [futures] that compiles an order of magnitude faster, fixes minor
warts in its API, fills in some obvious gaps, and removes almost all unsafe code from it.

In short, this crate aims to be more enjoyable than [futures] but still fully compatible with
it.

The API for this crate is intentionally constrained. Please consult the [features list] for
APIs that are occluded from this crate.

[futures]: https://docs.rs/futures
[features list]: https://github.com/smol-rs/futures-lite/blob/master/FEATURES.md

# Examples

```no_run
use futures_lite::future;

fn main() {
    future::block_on(async {
        println!("Hello world!");
    })
}
```

## Modules

### [`futures_lite`](futures_lite.md)

*2 macros, 4 modules*

### [`future`](future.md)

*1 trait, 10 functions, 2 type aliases, 9 structs*

### [`io`](io.md)

*2 type aliases, 30 structs, 4 traits, 5 functions*

### [`io::BufReader`](io/BufReader.md)

*1 function*

### [`io::Cursor`](io/Cursor.md)

*1 function*

### [`stream`](stream.md)

*1 trait, 15 functions, 2 type aliases, 54 structs*

