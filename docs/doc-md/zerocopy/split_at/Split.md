**zerocopy > split_at > Split**

# Module: split_at::Split

## Contents

**Functions**

- [`via_immutable`](#via_immutable) - Produces the split parts of `self`, using [`Immutable`] to ensure that
- [`via_into_bytes`](#via_into_bytes) - Produces the split parts of `self`, using [`IntoBytes`] to ensure that
- [`via_no_dynamic_padding`](#via_no_dynamic_padding) - Produces the split parts of `self` using a compile-time assertion to
- [`via_runtime_check`](#via_runtime_check) - Produces the split parts of `self`, using a dynamic check to ensure that

---

## zerocopy::split_at::Split::via_immutable

*Function*

Produces the split parts of `self`, using [`Immutable`] to ensure that
it is sound to have concurrent references to both parts.

# Examples

```
use zerocopy::{SplitAt, FromBytes};
# use zerocopy_derive::*;

#[derive(SplitAt, FromBytes, KnownLayout, Immutable)]
#[repr(C)]
struct Packet {
    length: u8,
    body: [u8],
}

// These bytes encode a `Packet`.
let bytes = &[4, 1, 2, 3, 4, 5, 6, 7, 8, 9][..];

let packet = Packet::ref_from_bytes(bytes).unwrap();

assert_eq!(packet.length, 4);
assert_eq!(packet.body, [1, 2, 3, 4, 5, 6, 7, 8, 9]);

// Attempt to split `packet` at `length`.
let split = packet.split_at(packet.length as usize).unwrap();

// Use the `Immutable` bound on `Packet` to prove that it's okay to
// return concurrent references to `packet` and `rest`.
let (packet, rest) = split.via_immutable();

assert_eq!(packet.length, 4);
assert_eq!(packet.body, [1, 2, 3, 4]);
assert_eq!(rest, [5, 6, 7, 8, 9]);
```

<h5 id='method.split_via_immutable.codegen'>
    <a class='doc-anchor' href='#method.split_via_immutable.codegen'>§</a>
    Code Generation
</h5>

 This abstraction is safe and cheap, but does not necessarily
 have zero runtime cost. The codegen you experience in practice
 will depend on optimization level, the layout of the destination
 type, and what the compiler can prove about the source.


 The below examples illustrate typical codegen for
 increasingly complex types:


<div class='codegen-tabs' style='--arity: 2'>
    <details name='tab-split_via_immutable' style='--n: 1'open>
        <summary><h6>Unsized</h6></summary>
        <div>


<div class='codegen-tabs' style='--arity: 4'>
    <details name='tab-split_via_immutable_dynamic_size' style='--n: 1'>
        <summary><h6>Format</h6></summary>
        <div>

 ```ignore
use zerocopy_derive::*;

// The only valid value of this type are the bytes `0xC0C0`.
#[derive(TryFromBytes, KnownLayout, Immutable, IntoBytes)]
#[repr(u16)]
pub enum C0C0 {
    _XC0C0 = 0xC0C0,
}

macro_rules! define_packet {
    ($name: ident, $trait: ident, $leading_field: ty) => {
        #[derive($trait, KnownLayout, Immutable, IntoBytes, SplitAt)]
        #[repr(C, align(2))]
        pub struct $name {
            magic_number: $leading_field,
            mug_size: u8,
            temperature: u8,
            marshmallows: [[u8; 2]],
        }
    };
}

/// Packet begins with bytes 0xC0C0.
define_packet!(CocoPacket, TryFromBytes, C0C0);

/// Packet begins with any two bytes.
define_packet!(LocoPacket, FromBytes, [u8; 2]);

 ```

</div>
    </details>
    <details name='tab-split_via_immutable_dynamic_size' style='--n: 2'>
        <summary><h6>Benchmark</h6></summary>
        <div>

 ```ignore
use zerocopy::*;

#[path = "formats/coco_dynamic_size.rs"]
mod format;

#[unsafe(no_mangle)]
fn bench_split_via_immutable_dynamic_size(
    split: Split<&format::CocoPacket>,
) -> (&format::CocoPacket, &[[u8; 2]]) {
    split.via_immutable()
}

 ```

</div>
    </details>
    <details name='tab-split_via_immutable_dynamic_size' style='--n: 3'open>
        <summary><h6>Assembly</h6></summary>
        <div>

 ```plain
bench_split_via_immutable_dynamic_size:
	mov rax, rdi
	mov rcx, qword ptr [rsi]
	mov rdx, qword ptr [rsi + 8]
	mov rsi, qword ptr [rsi + 16]
	lea rdi, [rcx + 2*rsi]
	add rdi, 4
	sub rdx, rsi
	mov qword ptr [rax], rcx
	mov qword ptr [rax + 8], rsi
	mov qword ptr [rax + 16], rdi
	mov qword ptr [rax + 24], rdx
	ret

 ```

</div>
    </details>
    <details name='tab-split_via_immutable_dynamic_size' style='--n: 4'>
        <summary><h6>Machine Code Analysis</h6></summary>
        <div>

 ```plain
Iterations:        100
Instructions:      1200
Total Cycles:      509
Total uOps:        1200

Dispatch Width:    4
uOps Per Cycle:    2.36
IPC:               2.36
Block RThroughput: 4.0


Instruction Info:
[1]: #uOps
[2]: Latency
[3]: RThroughput
[4]: MayLoad
[5]: MayStore
[6]: HasSideEffects (U)

[1]    [2]    [3]    [4]    [5]    [6]    Instructions:
 1      1     0.33                        mov	rax, rdi
 1      5     0.50    *                   mov	rcx, qword ptr [rsi]
 1      5     0.50    *                   mov	rdx, qword ptr [rsi + 8]
 1      5     0.50    *                   mov	rsi, qword ptr [rsi + 16]
 1      1     0.50                        lea	rdi, [rcx + 2*rsi]
 1      1     0.33                        add	rdi, 4
 1      1     0.33                        sub	rdx, rsi
 1      1     1.00           *            mov	qword ptr [rax], rcx
 1      1     1.00           *            mov	qword ptr [rax + 8], rsi
 1      1     1.00           *            mov	qword ptr [rax + 16], rdi
 1      1     1.00           *            mov	qword ptr [rax + 24], rdx
 1      1     1.00                  U     ret


Resources:
[0]   - SBDivider
[1]   - SBFPDivider
[2]   - SBPort0
[3]   - SBPort1
[4]   - SBPort4
[5]   - SBPort5
[6.0] - SBPort23
[6.1] - SBPort23


Resource pressure per iteration:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  
 -      -     1.66   1.66   4.00   1.68   3.50   3.50   

Resource pressure by instruction:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  Instructions:
 -      -     0.34   0.33    -     0.33    -      -     mov	rax, rdi
 -      -      -      -      -      -     0.49   0.51   mov	rcx, qword ptr [rsi]
 -      -      -      -      -      -     0.51   0.49   mov	rdx, qword ptr [rsi + 8]
 -      -      -      -      -      -     0.01   0.99   mov	rsi, qword ptr [rsi + 16]
 -      -     0.33   0.67    -      -      -      -     lea	rdi, [rcx + 2*rsi]
 -      -     0.63   0.34    -     0.03    -      -     add	rdi, 4
 -      -     0.36   0.32    -     0.32    -      -     sub	rdx, rsi
 -      -      -      -     1.00    -     0.50   0.50   mov	qword ptr [rax], rcx
 -      -      -      -     1.00    -     0.50   0.50   mov	qword ptr [rax + 8], rsi
 -      -      -      -     1.00    -     0.98   0.02   mov	qword ptr [rax + 16], rdi
 -      -      -      -     1.00    -     0.51   0.49   mov	qword ptr [rax + 24], rdx
 -      -      -      -      -     1.00    -      -     ret

 ```

</div>
    </details></div>

</div>
    </details>
    <details name='tab-split_via_immutable' style='--n: 2'>
        <summary><h6>Dynamically Padded</h6></summary>
        <div>


<div class='codegen-tabs' style='--arity: 4'>
    <details name='tab-split_via_immutable_dynamic_padding' style='--n: 1'>
        <summary><h6>Format</h6></summary>
        <div>

 ```ignore
use zerocopy_derive::*;

// The only valid value of this type are the bytes `0xC0C0`.
#[derive(TryFromBytes, KnownLayout, Immutable)]
#[repr(u16)]
pub enum C0C0 {
    _XC0C0 = 0xC0C0,
}

#[derive(FromBytes, KnownLayout, Immutable, SplitAt)]
#[repr(C, align(4))]
pub struct Packet<Magic> {
    magic_number: Magic,
    milk: u8,
    mug_size: u8,
    temperature: [u8; 5],
    marshmallows: [[u8; 3]],
}

/// A packet begining with the magic number `0xC0C0`.
pub type CocoPacket = Packet<C0C0>;

/// A packet beginning with any two initialized bytes.
pub type LocoPacket = Packet<[u8; 2]>;

 ```

</div>
    </details>
    <details name='tab-split_via_immutable_dynamic_padding' style='--n: 2'>
        <summary><h6>Benchmark</h6></summary>
        <div>

 ```ignore
use zerocopy::*;

#[path = "formats/coco_dynamic_padding.rs"]
mod format;

#[unsafe(no_mangle)]
fn bench_split_via_immutable_dynamic_padding(
    split: Split<&format::CocoPacket>,
) -> (&format::CocoPacket, &[[u8; 3]]) {
    split.via_immutable()
}

 ```

</div>
    </details>
    <details name='tab-split_via_immutable_dynamic_padding' style='--n: 3'open>
        <summary><h6>Assembly</h6></summary>
        <div>

 ```plain
bench_split_via_immutable_dynamic_padding:
	mov rax, rdi
	mov rcx, qword ptr [rsi]
	mov rdx, qword ptr [rsi + 8]
	mov rsi, qword ptr [rsi + 16]
	lea rdi, [rsi + 2*rsi]
	add rdi, rcx
	add rdi, 9
	sub rdx, rsi
	mov qword ptr [rax], rcx
	mov qword ptr [rax + 8], rsi
	mov qword ptr [rax + 16], rdi
	mov qword ptr [rax + 24], rdx
	ret

 ```

</div>
    </details>
    <details name='tab-split_via_immutable_dynamic_padding' style='--n: 4'>
        <summary><h6>Machine Code Analysis</h6></summary>
        <div>

 ```plain
Iterations:        100
Instructions:      1300
Total Cycles:      510
Total uOps:        1300

Dispatch Width:    4
uOps Per Cycle:    2.55
IPC:               2.55
Block RThroughput: 4.0


Instruction Info:
[1]: #uOps
[2]: Latency
[3]: RThroughput
[4]: MayLoad
[5]: MayStore
[6]: HasSideEffects (U)

[1]    [2]    [3]    [4]    [5]    [6]    Instructions:
 1      1     0.33                        mov	rax, rdi
 1      5     0.50    *                   mov	rcx, qword ptr [rsi]
 1      5     0.50    *                   mov	rdx, qword ptr [rsi + 8]
 1      5     0.50    *                   mov	rsi, qword ptr [rsi + 16]
 1      1     0.50                        lea	rdi, [rsi + 2*rsi]
 1      1     0.33                        add	rdi, rcx
 1      1     0.33                        add	rdi, 9
 1      1     0.33                        sub	rdx, rsi
 1      1     1.00           *            mov	qword ptr [rax], rcx
 1      1     1.00           *            mov	qword ptr [rax + 8], rsi
 1      1     1.00           *            mov	qword ptr [rax + 16], rdi
 1      1     1.00           *            mov	qword ptr [rax + 24], rdx
 1      1     1.00                  U     ret


Resources:
[0]   - SBDivider
[1]   - SBFPDivider
[2]   - SBPort0
[3]   - SBPort1
[4]   - SBPort4
[5]   - SBPort5
[6.0] - SBPort23
[6.1] - SBPort23


Resource pressure per iteration:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  
 -      -     2.00   2.00   4.00   2.00   3.50   3.50   

Resource pressure by instruction:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  Instructions:
 -      -     0.03   0.93    -     0.04    -      -     mov	rax, rdi
 -      -      -      -      -      -     0.49   0.51   mov	rcx, qword ptr [rsi]
 -      -      -      -      -      -     1.00    -     mov	rdx, qword ptr [rsi + 8]
 -      -      -      -      -      -     0.01   0.99   mov	rsi, qword ptr [rsi + 16]
 -      -     0.93   0.07    -      -      -      -     lea	rdi, [rsi + 2*rsi]
 -      -     0.05   0.02    -     0.93    -      -     add	rdi, rcx
 -      -     0.49   0.49    -     0.02    -      -     add	rdi, 9
 -      -     0.50   0.49    -     0.01    -      -     sub	rdx, rsi
 -      -      -      -     1.00    -     0.50   0.50   mov	qword ptr [rax], rcx
 -      -      -      -     1.00    -     0.50   0.50   mov	qword ptr [rax + 8], rsi
 -      -      -      -     1.00    -     0.49   0.51   mov	qword ptr [rax + 16], rdi
 -      -      -      -     1.00    -     0.51   0.49   mov	qword ptr [rax + 24], rdx
 -      -      -      -      -     1.00    -      -     ret

 ```

</div>
    </details></div>

</div>
    </details></div>

```rust
fn via_immutable(self: Self) -> (&'a T, &'a [<T as >::Elem])
```



## zerocopy::split_at::Split::via_into_bytes

*Function*

Produces the split parts of `self`, using [`IntoBytes`] to ensure that
it is sound to have concurrent references to both parts.

# Examples

```
use zerocopy::{SplitAt, FromBytes};
# use zerocopy_derive::*;

#[derive(SplitAt, FromBytes, KnownLayout, Immutable, IntoBytes)]
#[repr(C)]
struct Packet<B: ?Sized> {
    length: u8,
    body: B,
}

// These bytes encode a `Packet`.
let bytes = &[4, 1, 2, 3, 4, 5, 6, 7, 8, 9][..];

let packet = Packet::<[u8]>::ref_from_bytes(bytes).unwrap();

assert_eq!(packet.length, 4);
assert_eq!(packet.body, [1, 2, 3, 4, 5, 6, 7, 8, 9]);

// Attempt to split `packet` at `length`.
let split = packet.split_at(packet.length as usize).unwrap();

// Use the `IntoBytes` bound on `Packet` to prove that it's okay to
// return concurrent references to `packet` and `rest`.
let (packet, rest) = split.via_into_bytes();

assert_eq!(packet.length, 4);
assert_eq!(packet.body, [1, 2, 3, 4]);
assert_eq!(rest, [5, 6, 7, 8, 9]);
```

<h5 id='method.split_via_into_bytes.codegen'>
    <a class='doc-anchor' href='#method.split_via_into_bytes.codegen'>§</a>
    Code Generation
</h5>

See [`Split::via_immutable`](#method.split_via_immutable.codegen).

```rust
fn via_into_bytes(self: Self) -> (&'a T, &'a [<T as >::Elem])
```



## zerocopy::split_at::Split::via_no_dynamic_padding

*Function*

Produces the split parts of `self` using a compile-time assertion to
ensure that it is unconditionally sound to have concurrent references to
both parts.

When possible, you should prefer using [`Self::via_into_bytes`], which
ensures this safety property through regular trait bounds.

# Examples

In the below example, a single byte of padding exists (on most
platforms) between `Packet<[u16]>`'s `length` and `body` fields,
precluding the use of [`Self::via_into_bytes`].

```
use zerocopy::SplitAt;
# use zerocopy_derive::*;

#[derive(SplitAt, KnownLayout)]
#[repr(C)]
struct Packet<B: ?Sized> {
    length: u8,
    body: B,
}

let packet: &Packet<[u16]> = &Packet { length: 4, body: [1u16, 2, 3, 4, 5, 6, 7, 8, 9] };

assert_eq!(packet.length, 4);
assert_eq!(packet.body, [1, 2, 3, 4, 5, 6, 7, 8, 9]);

if let Some(split) = packet.split_at(packet.length as usize) {
    // Every body length requires no trailing padding.
    let (packet, rest) = split.via_no_dynamic_padding();
    assert_eq!(packet.length, 4);
    assert_eq!(packet.body, [1, 2, 3, 4]);
    assert_eq!(rest, [5, 6, 7, 8, 9]);
} else {
    unreachable!("The packet's length field is within its body");
}
```

# Compile-Time Assertions

This method rejects at compile-time any type that admits dynamic
trailing padding. In the below example, some `split_at` indices would
produce left parts whose trailing padding overlaps with the right part:

```compile_fail,E0080
use zerocopy::SplitAt;
# use zerocopy_derive::*;

#[derive(SplitAt, KnownLayout)]
#[repr(C, align(2))]
struct Packet<B: ?Sized> {
    length: u16,
    body: B,
}

let packet: &Packet<[u8]> = &Packet { length: 4, body: [1u8, 2, 3, 4, 5, 6, 7, 8, 9] };

if let Some(split) = packet.split_at(packet.length as usize) {
    let _ = split.via_no_dynamic_padding(); // ⚠ Compile Error!
} else {
    unreachable!("The packet's length field is within its body");
}
```

If you need to split such types, use [`Self::via_runtime_check`].

<h5 id='method.split_via_no_dynamic_padding.codegen'>
    <a class='doc-anchor' href='#method.split_via_no_dynamic_padding.codegen'>§</a>
    Code Generation
</h5>

See [`Split::via_immutable`](#method.split_via_immutable.codegen).

```rust
fn via_no_dynamic_padding(self: Self) -> (&'a T, &'a [<T as >::Elem])
```



## zerocopy::split_at::Split::via_runtime_check

*Function*

Produces the split parts of `self`, using a dynamic check to ensure that
it is sound to have concurrent references to both parts. You should
prefer using [`Self::via_immutable`], [`Self::via_into_bytes`], or
[`Self::via_no_dynamic_padding`], which perform no runtime check.

Note that this check is overly conservative if `T` is [`Immutable`]; for
some types, this check will reject some splits which
[`Self::via_immutable`] will accept.

# Examples

```
use zerocopy::SplitAt;
# use zerocopy_derive::*;

#[derive(SplitAt, KnownLayout)]
#[repr(C, align(2))]
struct Packet<B: ?Sized> {
    length: u16,
    body: B,
}

let packet: &Packet<[u8]> = &Packet { length: 4, body: [1u8, 2, 3, 4, 5, 6, 7, 8, 9] };

assert_eq!(packet.length, 4);
assert_eq!(packet.body, [1, 2, 3, 4, 5, 6, 7, 8, 9]);

// The two-byte prefix and four-byte body need no trailing padding.
if let Some(split) = packet.split_at(packet.length as usize) {
    if let Ok((packet, rest)) = split.via_runtime_check() {
        assert_eq!(packet.length, 4);
        assert_eq!(packet.body, [1, 2, 3, 4]);
        assert_eq!(rest, [5, 6, 7, 8, 9]);
    } else {
        unreachable!("A four-byte body requires no trailing padding");
    }
} else {
    unreachable!("The packet's length field is within its body");
}

// A three-byte body needs a padding byte that would overlap `rest`.
if let Some(split) = packet.split_at((packet.length - 1) as usize) {
    assert!(split.via_runtime_check().is_err());
} else {
    unreachable!("One less than the packet's length is within its body");
}
```

<h5 id='method.split_via_runtime_check.codegen'>
    <a class='doc-anchor' href='#method.split_via_runtime_check.codegen'>§</a>
    Code Generation
</h5>

 This abstraction is safe and cheap, but does not necessarily
 have zero runtime cost. The codegen you experience in practice
 will depend on optimization level, the layout of the destination
 type, and what the compiler can prove about the source.


 The below examples illustrate typical codegen for
 increasingly complex types:


<div class='codegen-tabs' style='--arity: 2'>
    <details name='tab-split_via_runtime_check' style='--n: 1'open>
        <summary><h6>Unsized</h6></summary>
        <div>


<div class='codegen-tabs' style='--arity: 4'>
    <details name='tab-split_via_runtime_check_dynamic_size' style='--n: 1'>
        <summary><h6>Format</h6></summary>
        <div>

 ```ignore
use zerocopy_derive::*;

// The only valid value of this type are the bytes `0xC0C0`.
#[derive(TryFromBytes, KnownLayout, Immutable, IntoBytes)]
#[repr(u16)]
pub enum C0C0 {
    _XC0C0 = 0xC0C0,
}

macro_rules! define_packet {
    ($name: ident, $trait: ident, $leading_field: ty) => {
        #[derive($trait, KnownLayout, Immutable, IntoBytes, SplitAt)]
        #[repr(C, align(2))]
        pub struct $name {
            magic_number: $leading_field,
            mug_size: u8,
            temperature: u8,
            marshmallows: [[u8; 2]],
        }
    };
}

/// Packet begins with bytes 0xC0C0.
define_packet!(CocoPacket, TryFromBytes, C0C0);

/// Packet begins with any two bytes.
define_packet!(LocoPacket, FromBytes, [u8; 2]);

 ```

</div>
    </details>
    <details name='tab-split_via_runtime_check_dynamic_size' style='--n: 2'>
        <summary><h6>Benchmark</h6></summary>
        <div>

 ```ignore
use zerocopy::*;

#[path = "formats/coco_dynamic_size.rs"]
mod format;

#[unsafe(no_mangle)]
fn bench_split_via_runtime_check_dynamic_size(
    split: Split<&format::CocoPacket>,
) -> Option<(&format::CocoPacket, &[[u8; 2]])> {
    split.via_runtime_check().ok()
}

 ```

</div>
    </details>
    <details name='tab-split_via_runtime_check_dynamic_size' style='--n: 3'open>
        <summary><h6>Assembly</h6></summary>
        <div>

 ```plain
bench_split_via_runtime_check_dynamic_size:
	mov rax, rdi
	mov rcx, qword ptr [rsi]
	mov rdx, qword ptr [rsi + 8]
	mov rsi, qword ptr [rsi + 16]
	lea rdi, [rcx + 2*rsi]
	add rdi, 4
	sub rdx, rsi
	mov qword ptr [rax], rcx
	mov qword ptr [rax + 8], rsi
	mov qword ptr [rax + 16], rdi
	mov qword ptr [rax + 24], rdx
	ret

 ```

</div>
    </details>
    <details name='tab-split_via_runtime_check_dynamic_size' style='--n: 4'>
        <summary><h6>Machine Code Analysis</h6></summary>
        <div>

 ```plain
Iterations:        100
Instructions:      1200
Total Cycles:      509
Total uOps:        1200

Dispatch Width:    4
uOps Per Cycle:    2.36
IPC:               2.36
Block RThroughput: 4.0


Instruction Info:
[1]: #uOps
[2]: Latency
[3]: RThroughput
[4]: MayLoad
[5]: MayStore
[6]: HasSideEffects (U)

[1]    [2]    [3]    [4]    [5]    [6]    Instructions:
 1      1     0.33                        mov	rax, rdi
 1      5     0.50    *                   mov	rcx, qword ptr [rsi]
 1      5     0.50    *                   mov	rdx, qword ptr [rsi + 8]
 1      5     0.50    *                   mov	rsi, qword ptr [rsi + 16]
 1      1     0.50                        lea	rdi, [rcx + 2*rsi]
 1      1     0.33                        add	rdi, 4
 1      1     0.33                        sub	rdx, rsi
 1      1     1.00           *            mov	qword ptr [rax], rcx
 1      1     1.00           *            mov	qword ptr [rax + 8], rsi
 1      1     1.00           *            mov	qword ptr [rax + 16], rdi
 1      1     1.00           *            mov	qword ptr [rax + 24], rdx
 1      1     1.00                  U     ret


Resources:
[0]   - SBDivider
[1]   - SBFPDivider
[2]   - SBPort0
[3]   - SBPort1
[4]   - SBPort4
[5]   - SBPort5
[6.0] - SBPort23
[6.1] - SBPort23


Resource pressure per iteration:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  
 -      -     1.66   1.66   4.00   1.68   3.50   3.50   

Resource pressure by instruction:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  Instructions:
 -      -     0.34   0.33    -     0.33    -      -     mov	rax, rdi
 -      -      -      -      -      -     0.49   0.51   mov	rcx, qword ptr [rsi]
 -      -      -      -      -      -     0.51   0.49   mov	rdx, qword ptr [rsi + 8]
 -      -      -      -      -      -     0.01   0.99   mov	rsi, qword ptr [rsi + 16]
 -      -     0.33   0.67    -      -      -      -     lea	rdi, [rcx + 2*rsi]
 -      -     0.63   0.34    -     0.03    -      -     add	rdi, 4
 -      -     0.36   0.32    -     0.32    -      -     sub	rdx, rsi
 -      -      -      -     1.00    -     0.50   0.50   mov	qword ptr [rax], rcx
 -      -      -      -     1.00    -     0.50   0.50   mov	qword ptr [rax + 8], rsi
 -      -      -      -     1.00    -     0.98   0.02   mov	qword ptr [rax + 16], rdi
 -      -      -      -     1.00    -     0.51   0.49   mov	qword ptr [rax + 24], rdx
 -      -      -      -      -     1.00    -      -     ret

 ```

</div>
    </details></div>

</div>
    </details>
    <details name='tab-split_via_runtime_check' style='--n: 2'>
        <summary><h6>Dynamically Padded</h6></summary>
        <div>


<div class='codegen-tabs' style='--arity: 4'>
    <details name='tab-split_via_runtime_check_dynamic_padding' style='--n: 1'>
        <summary><h6>Format</h6></summary>
        <div>

 ```ignore
use zerocopy_derive::*;

// The only valid value of this type are the bytes `0xC0C0`.
#[derive(TryFromBytes, KnownLayout, Immutable)]
#[repr(u16)]
pub enum C0C0 {
    _XC0C0 = 0xC0C0,
}

#[derive(FromBytes, KnownLayout, Immutable, SplitAt)]
#[repr(C, align(4))]
pub struct Packet<Magic> {
    magic_number: Magic,
    milk: u8,
    mug_size: u8,
    temperature: [u8; 5],
    marshmallows: [[u8; 3]],
}

/// A packet begining with the magic number `0xC0C0`.
pub type CocoPacket = Packet<C0C0>;

/// A packet beginning with any two initialized bytes.
pub type LocoPacket = Packet<[u8; 2]>;

 ```

</div>
    </details>
    <details name='tab-split_via_runtime_check_dynamic_padding' style='--n: 2'>
        <summary><h6>Benchmark</h6></summary>
        <div>

 ```ignore
use zerocopy::*;

#[path = "formats/coco_dynamic_padding.rs"]
mod format;

#[unsafe(no_mangle)]
fn bench_split_via_runtime_check_dynamic_padding(
    split: Split<&format::CocoPacket>,
) -> Option<(&format::CocoPacket, &[[u8; 3]])> {
    split.via_runtime_check().ok()
}

 ```

</div>
    </details>
    <details name='tab-split_via_runtime_check_dynamic_padding' style='--n: 3'open>
        <summary><h6>Assembly</h6></summary>
        <div>

 ```plain
bench_split_via_runtime_check_dynamic_padding:
	mov rax, rdi
	mov rdx, qword ptr [rsi + 16]
	lea ecx, [rdx - 1]
	test cl, 3
	jne .LBB5_1
	mov rcx, qword ptr [rsi]
	mov rsi, qword ptr [rsi + 8]
	lea rdi, [rdx + 2*rdx]
	add rdi, rcx
	add rdi, 9
	sub rsi, rdx
	mov qword ptr [rax + 8], rdx
	mov qword ptr [rax + 16], rdi
	mov qword ptr [rax + 24], rsi
	mov qword ptr [rax], rcx
	ret
.LBB5_1:
	xor ecx, ecx
	mov qword ptr [rax], rcx
	ret

 ```

</div>
    </details>
    <details name='tab-split_via_runtime_check_dynamic_padding' style='--n: 4'>
        <summary><h6>Machine Code Analysis</h6></summary>
        <div>

 ```plain
Iterations:        100
Instructions:      1900
Total Cycles:      708
Total uOps:        1900

Dispatch Width:    4
uOps Per Cycle:    2.68
IPC:               2.68
Block RThroughput: 5.0


Instruction Info:
[1]: #uOps
[2]: Latency
[3]: RThroughput
[4]: MayLoad
[5]: MayStore
[6]: HasSideEffects (U)

[1]    [2]    [3]    [4]    [5]    [6]    Instructions:
 1      1     0.33                        mov	rax, rdi
 1      5     0.50    *                   mov	rdx, qword ptr [rsi + 16]
 1      1     0.50                        lea	ecx, [rdx - 1]
 1      1     0.33                        test	cl, 3
 1      1     1.00                        jne	.LBB5_1
 1      5     0.50    *                   mov	rcx, qword ptr [rsi]
 1      5     0.50    *                   mov	rsi, qword ptr [rsi + 8]
 1      1     0.50                        lea	rdi, [rdx + 2*rdx]
 1      1     0.33                        add	rdi, rcx
 1      1     0.33                        add	rdi, 9
 1      1     0.33                        sub	rsi, rdx
 1      1     1.00           *            mov	qword ptr [rax + 8], rdx
 1      1     1.00           *            mov	qword ptr [rax + 16], rdi
 1      1     1.00           *            mov	qword ptr [rax + 24], rsi
 1      1     1.00           *            mov	qword ptr [rax], rcx
 1      1     1.00                  U     ret
 1      0     0.25                        xor	ecx, ecx
 1      1     1.00           *            mov	qword ptr [rax], rcx
 1      1     1.00                  U     ret


Resources:
[0]   - SBDivider
[1]   - SBFPDivider
[2]   - SBPort0
[3]   - SBPort1
[4]   - SBPort4
[5]   - SBPort5
[6.0] - SBPort23
[6.1] - SBPort23


Resource pressure per iteration:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  
 -      -     2.99   3.00   5.00   4.01   4.00   4.00   

Resource pressure by instruction:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  Instructions:
 -      -     0.99    -      -     0.01    -      -     mov	rax, rdi
 -      -      -      -      -      -      -     1.00   mov	rdx, qword ptr [rsi + 16]
 -      -      -     1.00    -      -      -      -     lea	ecx, [rdx - 1]
 -      -      -     0.98    -     0.02    -      -     test	cl, 3
 -      -      -      -      -     1.00    -      -     jne	.LBB5_1
 -      -      -      -      -      -     1.00    -     mov	rcx, qword ptr [rsi]
 -      -      -      -      -      -     0.99   0.01   mov	rsi, qword ptr [rsi + 8]
 -      -     1.00    -      -      -      -      -     lea	rdi, [rdx + 2*rdx]
 -      -     0.01   0.01    -     0.98    -      -     add	rdi, rcx
 -      -      -     1.00    -      -      -      -     add	rdi, 9
 -      -     0.99   0.01    -      -      -      -     sub	rsi, rdx
 -      -      -      -     1.00    -     1.00    -     mov	qword ptr [rax + 8], rdx
 -      -      -      -     1.00    -      -     1.00   mov	qword ptr [rax + 16], rdi
 -      -      -      -     1.00    -     0.01   0.99   mov	qword ptr [rax + 24], rsi
 -      -      -      -     1.00    -     0.99   0.01   mov	qword ptr [rax], rcx
 -      -      -      -      -     1.00    -      -     ret
 -      -      -      -      -      -      -      -     xor	ecx, ecx
 -      -      -      -     1.00    -     0.01   0.99   mov	qword ptr [rax], rcx
 -      -      -      -      -     1.00    -      -     ret

 ```

</div>
    </details></div>

</div>
    </details></div>

```rust
fn via_runtime_check(self: Self) -> Result<(&'a T, &'a [<T as >::Elem]), Self>
```



