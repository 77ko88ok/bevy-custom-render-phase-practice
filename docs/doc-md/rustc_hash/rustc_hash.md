**rustc_hash**

# Module: rustc_hash

## Contents

**Structs**

- [`FxHasher`](#fxhasher) - A speedy hash algorithm for use within rustc. The hashmap in liballoc

---

## rustc_hash::FxHasher

*Struct*

A speedy hash algorithm for use within rustc. The hashmap in liballoc
by default uses SipHash which isn't quite as speedy as we want. In the
compiler we're not really worried about DOS attempts, so we use a fast
non-cryptographic hash.

This is the same as the algorithm used by Firefox -- which is a homespun
one not based on any widely-known algorithm -- though modified to produce
64-bit hash values instead of 32-bit hash values. It consistently
out-performs an FNV-based hash within rustc itself -- the collision rate is
similar or slightly worse than FNV, but the speed of the hash function
itself is much higher because it works on up to 8 bytes at a time.

**Trait Implementations:**

- **Default**
  - `fn default() -> FxHasher`
- **Hasher**
  - `fn write(self: & mut Self, bytes: &[u8])`
  - `fn write_u8(self: & mut Self, i: u8)`
  - `fn write_u16(self: & mut Self, i: u16)`
  - `fn write_u32(self: & mut Self, i: u32)`
  - `fn write_u64(self: & mut Self, i: u64)`
  - `fn write_usize(self: & mut Self, i: usize)`
  - `fn finish(self: &Self) -> u64`



