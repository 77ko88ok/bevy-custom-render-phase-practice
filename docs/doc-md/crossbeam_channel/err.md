**crossbeam_channel > err**

# Module: err

## Contents

**Structs**

- [`ReadyTimeoutError`](#readytimeouterror) - An error returned from the [`ready_timeout`] method.
- [`RecvError`](#recverror) - An error returned from the [`recv`] method.
- [`SelectTimeoutError`](#selecttimeouterror) - An error returned from the [`select_timeout`] method.
- [`SendError`](#senderror) - An error returned from the [`send`] method.
- [`TryReadyError`](#tryreadyerror) - An error returned from the [`try_ready`] method.
- [`TrySelectError`](#tryselecterror) - An error returned from the [`try_select`] method.

**Enums**

- [`RecvTimeoutError`](#recvtimeouterror) - An error returned from the [`recv_timeout`] method.
- [`SendTimeoutError`](#sendtimeouterror) - An error returned from the [`send_timeout`] method.
- [`TryRecvError`](#tryrecverror) - An error returned from the [`try_recv`] method.
- [`TrySendError`](#trysenderror) - An error returned from the [`try_send`] method.

---

## crossbeam_channel::err::ReadyTimeoutError

*Struct*

An error returned from the [`ready_timeout`] method.

Failed because none of the channel operations became ready before the timeout.

[`ready_timeout`]: super::Select::ready_timeout

**Unit Struct**

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## crossbeam_channel::err::RecvError

*Struct*

An error returned from the [`recv`] method.

A message could not be received because the channel is empty and disconnected.

[`recv`]: super::Receiver::recv

**Unit Struct**

**Traits:** Error, Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## crossbeam_channel::err::RecvTimeoutError

*Enum*

An error returned from the [`recv_timeout`] method.

[`recv_timeout`]: super::Receiver::recv_timeout

**Variants:**
- `Timeout` - A message could not be received because the channel is empty and the operation timed out.
- `Disconnected` - The message could not be received because the channel is empty and disconnected.

**Methods:**

- `fn is_timeout(self: &Self) -> bool` - Returns `true` if the receive operation timed out.
- `fn is_disconnected(self: &Self) -> bool` - Returns `true` if the receive operation failed because the channel is disconnected.

**Traits:** Copy, Error, Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(err: RecvError) -> RecvTimeoutError`



## crossbeam_channel::err::SelectTimeoutError

*Struct*

An error returned from the [`select_timeout`] method.

Failed because none of the channel operations became ready before the timeout.

[`select_timeout`]: super::Select::select_timeout

**Unit Struct**

**Traits:** Error, Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## crossbeam_channel::err::SendError

*Struct*

An error returned from the [`send`] method.

The message could not be sent because the channel is disconnected.

The error contains the message so it can be recovered.

[`send`]: super::Sender::send

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Methods:**

- `fn into_inner(self: Self) -> T` - Unwraps the message.

**Traits:** Error, Copy, Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## crossbeam_channel::err::SendTimeoutError

*Enum*

An error returned from the [`send_timeout`] method.

The error contains the message being sent so it can be recovered.

[`send_timeout`]: super::Sender::send_timeout

**Generic Parameters:**
- T

**Variants:**
- `Timeout(T)` - The message could not be sent because the channel is full and the operation timed out.
- `Disconnected(T)` - The message could not be sent because the channel is disconnected.

**Methods:**

- `fn into_inner(self: Self) -> T` - Unwraps the message.
- `fn is_timeout(self: &Self) -> bool` - Returns `true` if the send operation timed out.
- `fn is_disconnected(self: &Self) -> bool` - Returns `true` if the send operation failed because the channel is disconnected.

**Traits:** Error, Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **From**
  - `fn from(err: SendError<T>) -> SendTimeoutError<T>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## crossbeam_channel::err::TryReadyError

*Struct*

An error returned from the [`try_ready`] method.

Failed because none of the channel operations were ready.

[`try_ready`]: super::Select::try_ready

**Unit Struct**

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## crossbeam_channel::err::TryRecvError

*Enum*

An error returned from the [`try_recv`] method.

[`try_recv`]: super::Receiver::try_recv

**Variants:**
- `Empty` - A message could not be received because the channel is empty.
- `Disconnected` - The message could not be received because the channel is empty and disconnected.

**Methods:**

- `fn is_empty(self: &Self) -> bool` - Returns `true` if the receive operation failed because the channel is empty.
- `fn is_disconnected(self: &Self) -> bool` - Returns `true` if the receive operation failed because the channel is disconnected.

**Traits:** Error, Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **From**
  - `fn from(err: RecvError) -> TryRecvError`



## crossbeam_channel::err::TrySelectError

*Struct*

An error returned from the [`try_select`] method.

Failed because none of the channel operations were ready.

[`try_select`]: super::Select::try_select

**Unit Struct**

**Traits:** Error, Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## crossbeam_channel::err::TrySendError

*Enum*

An error returned from the [`try_send`] method.

The error contains the message being sent so it can be recovered.

[`try_send`]: super::Sender::try_send

**Generic Parameters:**
- T

**Variants:**
- `Full(T)` - The message could not be sent because the channel is full.
- `Disconnected(T)` - The message could not be sent because the channel is disconnected.

**Methods:**

- `fn into_inner(self: Self) -> T` - Unwraps the message.
- `fn is_full(self: &Self) -> bool` - Returns `true` if the send operation failed because the channel is full.
- `fn is_disconnected(self: &Self) -> bool` - Returns `true` if the send operation failed because the channel is disconnected.

**Traits:** Copy, Error, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(err: SendError<T>) -> TrySendError<T>`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



