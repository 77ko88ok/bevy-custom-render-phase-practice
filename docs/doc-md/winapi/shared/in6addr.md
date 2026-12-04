**winapi > shared > in6addr**

# Module: shared::in6addr

## Contents

**Structs**

- [`in6_addr`](#in6_addr)
- [`in6_addr_u`](#in6_addr_u)

**Type Aliases**

- [`IN6_ADDR`](#in6_addr)
- [`LPIN6_ADDR`](#lpin6_addr)
- [`PIN6_ADDR`](#pin6_addr)

---

## winapi::shared::in6addr::IN6_ADDR

*Type Alias*: `in6_addr`



## winapi::shared::in6addr::LPIN6_ADDR

*Type Alias*: `*mut IN6_ADDR`



## winapi::shared::in6addr::PIN6_ADDR

*Type Alias*: `*mut IN6_ADDR`



## winapi::shared::in6addr::in6_addr

*Struct*

**Fields:**
- `u: in6_addr_u`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> in6_addr`



## winapi::shared::in6addr::in6_addr_u

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn Byte(self: &Self) -> &[UCHAR; 16]`
- `fn Byte_mut(self: & mut Self) -> & mut [UCHAR; 16]`
- `fn Word(self: &Self) -> &[USHORT; 8]`
- `fn Word_mut(self: & mut Self) -> & mut [USHORT; 8]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> in6_addr_u`



