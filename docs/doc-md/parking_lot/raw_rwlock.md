**parking_lot > raw_rwlock**

# Module: raw_rwlock

## Contents

**Structs**

- [`RawRwLock`](#rawrwlock) - Raw reader-writer lock type backed by the parking lot.

---

## parking_lot::raw_rwlock::RawRwLock

*Struct*

Raw reader-writer lock type backed by the parking lot.

**Trait Implementations:**

- **RawRwLockUpgradeFair**
  - `fn unlock_upgradable_fair(self: &Self)`
  - `fn bump_upgradable(self: &Self)`
- **RawRwLockDowngrade**
  - `fn downgrade(self: &Self)`
- **RawRwLockUpgrade**
  - `fn lock_upgradable(self: &Self)`
  - `fn try_lock_upgradable(self: &Self) -> bool`
  - `fn unlock_upgradable(self: &Self)`
  - `fn upgrade(self: &Self)`
  - `fn try_upgrade(self: &Self) -> bool`
- **RawRwLockFair**
  - `fn unlock_shared_fair(self: &Self)`
  - `fn unlock_exclusive_fair(self: &Self)`
  - `fn bump_shared(self: &Self)`
  - `fn bump_exclusive(self: &Self)`
- **RawRwLock**
  - `fn lock_exclusive(self: &Self)`
  - `fn try_lock_exclusive(self: &Self) -> bool`
  - `fn unlock_exclusive(self: &Self)`
  - `fn lock_shared(self: &Self)`
  - `fn try_lock_shared(self: &Self) -> bool`
  - `fn unlock_shared(self: &Self)`
  - `fn is_locked(self: &Self) -> bool`
  - `fn is_locked_exclusive(self: &Self) -> bool`
- **RawRwLockRecursiveTimed**
  - `fn try_lock_shared_recursive_for(self: &Self, timeout: <Self as >::Duration) -> bool`
  - `fn try_lock_shared_recursive_until(self: &Self, timeout: <Self as >::Instant) -> bool`
- **RawRwLockRecursive**
  - `fn lock_shared_recursive(self: &Self)`
  - `fn try_lock_shared_recursive(self: &Self) -> bool`
- **RawRwLockUpgradeTimed**
  - `fn try_lock_upgradable_until(self: &Self, timeout: Instant) -> bool`
  - `fn try_lock_upgradable_for(self: &Self, timeout: Duration) -> bool`
  - `fn try_upgrade_until(self: &Self, timeout: Instant) -> bool`
  - `fn try_upgrade_for(self: &Self, timeout: Duration) -> bool`
- **RawRwLockTimed**
  - `fn try_lock_shared_for(self: &Self, timeout: <Self as >::Duration) -> bool`
  - `fn try_lock_shared_until(self: &Self, timeout: <Self as >::Instant) -> bool`
  - `fn try_lock_exclusive_for(self: &Self, timeout: Duration) -> bool`
  - `fn try_lock_exclusive_until(self: &Self, timeout: Instant) -> bool`
- **RawRwLockUpgradeDowngrade**
  - `fn downgrade_upgradable(self: &Self)`
  - `fn downgrade_to_upgradable(self: &Self)`



