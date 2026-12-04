**parking_lot > raw_mutex**

# Module: raw_mutex

## Contents

**Structs**

- [`RawMutex`](#rawmutex) - Raw mutex type backed by the parking lot.

---

## parking_lot::raw_mutex::RawMutex

*Struct*

Raw mutex type backed by the parking lot.

**Trait Implementations:**

- **RawMutex**
  - `fn lock(self: &Self)`
  - `fn try_lock(self: &Self) -> bool`
  - `fn unlock(self: &Self)`
  - `fn is_locked(self: &Self) -> bool`
- **RawMutexTimed**
  - `fn try_lock_until(self: &Self, timeout: Instant) -> bool`
  - `fn try_lock_for(self: &Self, timeout: Duration) -> bool`
- **RawMutexFair**
  - `fn unlock_fair(self: &Self)`
  - `fn bump(self: &Self)`



