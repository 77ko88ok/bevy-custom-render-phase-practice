**parking_lot > raw_fair_mutex**

# Module: raw_fair_mutex

## Contents

**Structs**

- [`RawFairMutex`](#rawfairmutex) - Raw fair mutex type backed by the parking lot.

---

## parking_lot::raw_fair_mutex::RawFairMutex

*Struct*

Raw fair mutex type backed by the parking lot.

**Tuple Struct**: `()`

**Trait Implementations:**

- **RawMutexTimed**
  - `fn try_lock_until(self: &Self, timeout: <Self as >::Instant) -> bool`
  - `fn try_lock_for(self: &Self, timeout: <Self as >::Duration) -> bool`
- **RawMutexFair**
  - `fn unlock_fair(self: &Self)`
  - `fn bump(self: &Self)`
- **RawMutex**
  - `fn lock(self: &Self)`
  - `fn try_lock(self: &Self) -> bool`
  - `fn unlock(self: &Self)`
  - `fn is_locked(self: &Self) -> bool`



