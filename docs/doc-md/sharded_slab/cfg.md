**sharded_slab > cfg**

# Module: cfg

## Contents

**Structs**

- [`DefaultConfig`](#defaultconfig) - Default slab configuration values.

**Traits**

- [`Config`](#config) - Configuration parameters which can be overridden to tune the behavior of a slab.

---

## sharded_slab::cfg::Config

*Trait*

Configuration parameters which can be overridden to tune the behavior of a slab.

**Methods:**

- `MAX_THREADS`: The maximum number of threads which can access the slab.
- `MAX_PAGES`: The maximum number of pages in each shard in the slab.
- `INITIAL_PAGE_SIZE`: The size of the first page in each shard.
- `RESERVED_BITS`: Sets a number of high-order bits in each index which are reserved from



## sharded_slab::cfg::DefaultConfig

*Struct*

Default slab configuration values.

**Traits:** Copy, Config

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



