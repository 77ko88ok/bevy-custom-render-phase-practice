**async_lock > rwlock > futures**

# Module: rwlock::futures

## Contents

**Structs**

- [`Read`](#read) - The future returned by [`RwLock::read`].
- [`ReadArc`](#readarc) - The future returned by [`RwLock::read_arc`].
- [`UpgradableRead`](#upgradableread) - The future returned by [`RwLock::upgradable_read`].
- [`UpgradableReadArc`](#upgradablereadarc) - The future returned by [`RwLock::upgradable_read_arc`].
- [`Upgrade`](#upgrade) - The future returned by [`RwLockUpgradableReadGuard::upgrade`].
- [`UpgradeArc`](#upgradearc) - The future returned by [`RwLockUpgradableReadGuardArc::upgrade`].
- [`Write`](#write) - The future returned by [`RwLock::write`].
- [`WriteArc`](#writearc) - The future returned by [`RwLock::write_arc`].

---

## async_lock::rwlock::futures::Read

*Struct*

The future returned by [`RwLock::read`].

**Generic Parameters:**
- 'a
- T

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Future**
  - `fn poll(self: ::core::pin::Pin<& mut Self>, context: & mut ::core::task::Context) -> ::core::task::Poll<<Self as >::Output>`



## async_lock::rwlock::futures::ReadArc

*Struct*

The future returned by [`RwLock::read_arc`].

**Generic Parameters:**
- 'a
- T

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Future**
  - `fn poll(self: ::core::pin::Pin<& mut Self>, context: & mut ::core::task::Context) -> ::core::task::Poll<<Self as >::Output>`



## async_lock::rwlock::futures::UpgradableRead

*Struct*

The future returned by [`RwLock::upgradable_read`].

**Generic Parameters:**
- 'a
- T

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Future**
  - `fn poll(self: ::core::pin::Pin<& mut Self>, context: & mut ::core::task::Context) -> ::core::task::Poll<<Self as >::Output>`



## async_lock::rwlock::futures::UpgradableReadArc

*Struct*

The future returned by [`RwLock::upgradable_read_arc`].

**Generic Parameters:**
- 'a
- T

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Future**
  - `fn poll(self: ::core::pin::Pin<& mut Self>, context: & mut ::core::task::Context) -> ::core::task::Poll<<Self as >::Output>`



## async_lock::rwlock::futures::Upgrade

*Struct*

The future returned by [`RwLockUpgradableReadGuard::upgrade`].

**Generic Parameters:**
- 'a
- T

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Future**
  - `fn poll(self: ::core::pin::Pin<& mut Self>, context: & mut ::core::task::Context) -> ::core::task::Poll<<Self as >::Output>`



## async_lock::rwlock::futures::UpgradeArc

*Struct*

The future returned by [`RwLockUpgradableReadGuardArc::upgrade`].

**Generic Parameters:**
- T

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Future**
  - `fn poll(self: ::core::pin::Pin<& mut Self>, context: & mut ::core::task::Context) -> ::core::task::Poll<<Self as >::Output>`



## async_lock::rwlock::futures::Write

*Struct*

The future returned by [`RwLock::write`].

**Generic Parameters:**
- 'a
- T

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Future**
  - `fn poll(self: ::core::pin::Pin<& mut Self>, context: & mut ::core::task::Context) -> ::core::task::Poll<<Self as >::Output>`



## async_lock::rwlock::futures::WriteArc

*Struct*

The future returned by [`RwLock::write_arc`].

**Generic Parameters:**
- 'a
- T

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Future**
  - `fn poll(self: ::core::pin::Pin<& mut Self>, context: & mut ::core::task::Context) -> ::core::task::Poll<<Self as >::Output>`



