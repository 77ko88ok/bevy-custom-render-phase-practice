**winapi > shared > inaddr**

# Module: shared::inaddr

## Contents

**Structs**

- [`in_addr`](#in_addr)
- [`in_addr_S_un`](#in_addr_s_un)
- [`in_addr_S_un_b`](#in_addr_s_un_b)
- [`in_addr_S_un_w`](#in_addr_s_un_w)

**Type Aliases**

- [`IN_ADDR`](#in_addr)
- [`LPIN_ADDR`](#lpin_addr)
- [`PIN_ADDR`](#pin_addr)

---

## winapi::shared::inaddr::IN_ADDR

*Type Alias*: `in_addr`



## winapi::shared::inaddr::LPIN_ADDR

*Type Alias*: `*mut in_addr`



## winapi::shared::inaddr::PIN_ADDR

*Type Alias*: `*mut in_addr`



## winapi::shared::inaddr::in_addr

*Struct*

**Fields:**
- `S_un: in_addr_S_un`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> in_addr`



## winapi::shared::inaddr::in_addr_S_un

*Struct*

**Tuple Struct**: `()`

**Methods:**

- `fn S_un_b(self: &Self) -> &in_addr_S_un_b`
- `fn S_un_b_mut(self: & mut Self) -> & mut in_addr_S_un_b`
- `fn S_un_w(self: &Self) -> &in_addr_S_un_w`
- `fn S_un_w_mut(self: & mut Self) -> & mut in_addr_S_un_w`
- `fn S_addr(self: &Self) -> &ULONG`
- `fn S_addr_mut(self: & mut Self) -> & mut ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> in_addr_S_un`



## winapi::shared::inaddr::in_addr_S_un_b

*Struct*

**Fields:**
- `s_b1: shared::minwindef::UCHAR`
- `s_b2: shared::minwindef::UCHAR`
- `s_b3: shared::minwindef::UCHAR`
- `s_b4: shared::minwindef::UCHAR`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> in_addr_S_un_b`



## winapi::shared::inaddr::in_addr_S_un_w

*Struct*

**Fields:**
- `s_w1: shared::minwindef::USHORT`
- `s_w2: shared::minwindef::USHORT`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> in_addr_S_un_w`



