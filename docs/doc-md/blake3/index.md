# blake3

The official Rust implementation of the [BLAKE3] cryptographic hash
function.

# Examples

```
# fn main() -> Result<(), Box<dyn std::error::Error>> {
// Hash an input all at once.
let hash1 = blake3::hash(b"foobarbaz");

// Hash an input incrementally.
let mut hasher = blake3::Hasher::new();
hasher.update(b"foo");
hasher.update(b"bar");
hasher.update(b"baz");
let hash2 = hasher.finalize();
assert_eq!(hash1, hash2);

// Extended output. OutputReader also implements Read and Seek.
# #[cfg(feature = "std")] {
let mut output = [0; 1000];
let mut output_reader = hasher.finalize_xof();
output_reader.fill(&mut output);
assert_eq!(hash1, output[..32]);
# }

// Print a hash as hex.
println!("{}", hash1);
# Ok(())
# }
```

# Cargo Features

The `std` feature (the only feature enabled by default) enables the
[`Write`] implementation and the [`update_reader`](Hasher::update_reader)
method for [`Hasher`], and also the [`Read`] and [`Seek`] implementations
for [`OutputReader`].

The `rayon` feature (disabled by default, but enabled for [docs.rs]) adds
the [`update_rayon`](Hasher::update_rayon) and (in combination with `mmap`
below) [`update_mmap_rayon`](Hasher::update_mmap_rayon) methods for
multithreaded hashing. However, even if this feature is enabled, all other
APIs remain single-threaded.

The `mmap` feature (disabled by default, but enabled for [docs.rs]) adds the
[`update_mmap`](Hasher::update_mmap) and (in combination with `rayon` above)
[`update_mmap_rayon`](Hasher::update_mmap_rayon) helper methods for
memory-mapped IO.

The `zeroize` feature (disabled by default, but enabled for [docs.rs])
implements
[`Zeroize`](https://docs.rs/zeroize/latest/zeroize/trait.Zeroize.html) for
this crate's types.

The `serde` feature (disabled by default, but enabled for [docs.rs]) implements
[`serde::Serialize`](https://docs.rs/serde/latest/serde/trait.Serialize.html) and
[`serde::Deserialize`](https://docs.rs/serde/latest/serde/trait.Deserialize.html)
for [`Hash`](struct@Hash).

The NEON implementation is enabled by default for AArch64 but requires the
`neon` feature for other ARM targets. Not all ARMv7 CPUs support NEON, and
enabling this feature will produce a binary that's not portable to CPUs
without NEON support.

The `wasm32_simd` feature enables the WASM SIMD implementation for all `wasm32-`
targets. Similar to the `neon` feature, if `wasm32_simd` is enabled, WASM SIMD
support is assumed. This may become the default in the future.

The `traits-preview` feature enables implementations of traits from the
RustCrypto [`digest`] crate, and re-exports that crate as `traits::digest`.
However, the traits aren't stable, and they're expected to change in
incompatible ways before that crate reaches 1.0. For that reason, this crate
makes no SemVer guarantees for this feature, and callers who use it should
expect breaking changes between patch versions. (The "-preview" feature name
follows the conventions of the RustCrypto [`signature`] crate.)

[`Hasher::update_rayon`]: struct.Hasher.html#method.update_rayon
[BLAKE3]: https://blake3.io
[Rayon]: https://github.com/rayon-rs/rayon
[docs.rs]: https://docs.rs/
[`Read`]: https://doc.rust-lang.org/std/io/trait.Read.html
[`Write`]: https://doc.rust-lang.org/std/io/trait.Write.html
[`Seek`]: https://doc.rust-lang.org/std/io/trait.Seek.html
[`digest`]: https://crates.io/crates/digest
[`signature`]: https://crates.io/crates/signature

## Modules

### [`blake3`](blake3.md)

*1 module, 3 functions, 4 constants, 4 structs*

### [`Hash`](Hash.md)

*1 function*

### [`Hasher`](Hasher.md)

*7 functions*

### [`OutputReader`](OutputReader.md)

*1 function*

### [`hazmat`](hazmat.md)

*1 enum, 1 trait, 2 type aliases, 6 functions*

