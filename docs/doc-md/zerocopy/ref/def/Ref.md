**zerocopy > ref > def > Ref**

# Module: ref::def::Ref

## Contents

**Functions**

- [`into_mut`](#into_mut) - Converts this `Ref` into a mutable reference.
- [`into_ref`](#into_ref) - Converts this `Ref` into a reference.

---

## zerocopy::ref::def::Ref::into_mut

*Function*

Converts this `Ref` into a mutable reference.

`into_mut` consumes the `Ref`, and returns a mutable reference to `T`.

Note: this is an associated function, which means that you have to call
it as `Ref::into_mut(r)` instead of `r.into_mut()`. This is so that
there is no conflict with a method on the inner type.

<h5 id='method.ref_type_into_mut.codegen'>
    <a class='doc-anchor' href='#method.ref_type_into_mut.codegen'>§</a>
    Code Generation
</h5>

 This abstraction is safe and cheap, but does not necessarily
 have zero runtime cost. The codegen you experience in practice
 will depend on optimization level, the layout of the destination
 type, and what the compiler can prove about the source.


 The below examples illustrate typical codegen for
 increasingly complex types:


<div class='codegen-tabs' style='--arity: 2'>
    <details name='tab-ref_type_into_mut' style='--n: 1'open>
        <summary><h6>Sized</h6></summary>
        <div>


<div class='codegen-tabs' style='--arity: 4'>
    <details name='tab-ref_type_into_mut_static_size' style='--n: 1'>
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
        #[derive($trait, KnownLayout, Immutable, IntoBytes)]
        #[repr(C, align(2))]
        pub struct $name {
            magic_number: $leading_field,
            mug_size: u8,
            temperature: u8,
            marshmallows: [u8; 2],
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
    <details name='tab-ref_type_into_mut_static_size' style='--n: 2'>
        <summary><h6>Benchmark</h6></summary>
        <div>

 ```ignore
// Copyright 2026 The Fuchsia Authors
//
// Licensed under a BSD-style license <LICENSE-BSD>, Apache License, Version 2.0
// <LICENSE-APACHE or https://www.apache.org/licenses/LICENSE-2.0>, or the MIT
// license <LICENSE-MIT or https://opensource.org/licenses/MIT>, at your option.
// This file may not be copied, modified, or distributed except according to
// those terms.

use zerocopy::Ref;

#[path = "formats/coco_static_size.rs"]
mod format;

#[unsafe(no_mangle)]
fn bench_ref_type_into_mut_static_size(
    source: Ref<&mut [u8], format::LocoPacket>,
) -> &mut format::LocoPacket {
    Ref::into_mut(source)
}

 ```

</div>
    </details>
    <details name='tab-ref_type_into_mut_static_size' style='--n: 3'open>
        <summary><h6>Assembly</h6></summary>
        <div>

 ```plain
bench_ref_type_into_mut_static_size:
	mov rax, qword ptr [rdi]
	ret

 ```

</div>
    </details>
    <details name='tab-ref_type_into_mut_static_size' style='--n: 4'>
        <summary><h6>Machine Code Analysis</h6></summary>
        <div>

 ```plain
Iterations:        100
Instructions:      200
Total Cycles:      103
Total uOps:        200

Dispatch Width:    4
uOps Per Cycle:    1.94
IPC:               1.94
Block RThroughput: 1.0


Instruction Info:
[1]: #uOps
[2]: Latency
[3]: RThroughput
[4]: MayLoad
[5]: MayStore
[6]: HasSideEffects (U)

[1]    [2]    [3]    [4]    [5]    [6]    Instructions:
 1      5     0.50    *                   mov	rax, qword ptr [rdi]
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
 -      -      -      -      -     1.00   0.50   0.50   

Resource pressure by instruction:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  Instructions:
 -      -      -      -      -      -     0.50   0.50   mov	rax, qword ptr [rdi]
 -      -      -      -      -     1.00    -      -     ret

 ```

</div>
    </details></div>

</div>
    </details>
    <details name='tab-ref_type_into_mut' style='--n: 2'>
        <summary><h6>Unsized</h6></summary>
        <div>


<div class='codegen-tabs' style='--arity: 4'>
    <details name='tab-ref_type_into_mut_dynamic_size' style='--n: 1'>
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
    <details name='tab-ref_type_into_mut_dynamic_size' style='--n: 2'>
        <summary><h6>Benchmark</h6></summary>
        <div>

 ```ignore
// Copyright 2026 The Fuchsia Authors
//
// Licensed under a BSD-style license <LICENSE-BSD>, Apache License, Version 2.0
// <LICENSE-APACHE or https://www.apache.org/licenses/LICENSE-2.0>, or the MIT
// license <LICENSE-MIT or https://opensource.org/licenses/MIT>, at your option.
// This file may not be copied, modified, or distributed except according to
// those terms.

use zerocopy::Ref;

#[path = "formats/coco_dynamic_size.rs"]
mod format;

#[unsafe(no_mangle)]
fn bench_ref_type_into_mut_dynamic_size(
    source: Ref<&mut [u8], format::LocoPacket>,
) -> &mut format::LocoPacket {
    Ref::into_mut(source)
}

 ```

</div>
    </details>
    <details name='tab-ref_type_into_mut_dynamic_size' style='--n: 3'open>
        <summary><h6>Assembly</h6></summary>
        <div>

 ```plain
bench_ref_type_into_mut_dynamic_size:
	mov rdx, qword ptr [rdi + 16]
	mov rax, qword ptr [rdi]
	mov rcx, qword ptr [rdi + 8]
	mov esi, 1
	movabs rdi, 4611686018427387902
	cmp rdx, rdi
	jae .LBB8_3
	test al, 1
	jne .LBB8_2
	lea rdi, [2*rdx + 4]
	cmp rcx, rdi
	jne .LBB8_3
	ret
.LBB8_2:
	xor esi, esi
.LBB8_3:
	sub rsp, 24
	mov qword ptr [rsp], rsi
	mov qword ptr [rsp + 8], rax
	mov qword ptr [rsp + 16], rcx
	lea rdi, [rip + .Lanon.HASH.2]
	lea rcx, [rip + .Lanon.HASH.1]
	lea r8, [rip + .Lanon.HASH.4]
	mov rdx, rsp
	mov esi, 54
	call qword ptr [rip + core::result::unwrap_failed@GOTPCREL]

 ```

</div>
    </details>
    <details name='tab-ref_type_into_mut_dynamic_size' style='--n: 4'>
        <summary><h6>Machine Code Analysis</h6></summary>
        <div>

 ```plain
Iterations:        100
Instructions:      2400
Total Cycles:      1647
Total uOps:        2700

Dispatch Width:    4
uOps Per Cycle:    1.64
IPC:               1.46
Block RThroughput: 6.8


Instruction Info:
[1]: #uOps
[2]: Latency
[3]: RThroughput
[4]: MayLoad
[5]: MayStore
[6]: HasSideEffects (U)

[1]    [2]    [3]    [4]    [5]    [6]    Instructions:
 1      5     0.50    *                   mov	rdx, qword ptr [rdi + 16]
 1      5     0.50    *                   mov	rax, qword ptr [rdi]
 1      5     0.50    *                   mov	rcx, qword ptr [rdi + 8]
 1      1     0.33                        mov	esi, 1
 1      1     0.33                        movabs	rdi, 4611686018427387902
 1      1     0.33                        cmp	rdx, rdi
 1      1     1.00                        jae	.LBB8_3
 1      1     0.33                        test	al, 1
 1      1     1.00                        jne	.LBB8_2
 1      1     0.50                        lea	rdi, [2*rdx + 4]
 1      1     0.33                        cmp	rcx, rdi
 1      1     1.00                        jne	.LBB8_3
 1      1     1.00                  U     ret
 1      0     0.25                        xor	esi, esi
 1      1     0.33                        sub	rsp, 24
 1      1     1.00           *            mov	qword ptr [rsp], rsi
 1      1     1.00           *            mov	qword ptr [rsp + 8], rax
 1      1     1.00           *            mov	qword ptr [rsp + 16], rcx
 1      1     0.50                        lea	rdi, [rip + .Lanon.HASH.2]
 1      1     0.50                        lea	rcx, [rip + .Lanon.HASH.1]
 1      1     0.50                        lea	r8, [rip + .Lanon.HASH.4]
 1      1     0.33                        mov	rdx, rsp
 1      1     0.33                        mov	esi, 54
 4      7     1.00    *                   call	qword ptr [rip + core::result::unwrap_failed@GOTPCREL]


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
 -      -     5.15   5.74   4.00   6.11   3.98   4.02   

Resource pressure by instruction:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  Instructions:
 -      -      -      -      -      -     0.71   0.29   mov	rdx, qword ptr [rdi + 16]
 -      -      -      -      -      -     0.72   0.28   mov	rax, qword ptr [rdi]
 -      -      -      -      -      -     0.29   0.71   mov	rcx, qword ptr [rdi + 8]
 -      -     0.83   0.16    -     0.01    -      -     mov	esi, 1
 -      -     0.16   0.84    -      -      -      -     movabs	rdi, 4611686018427387902
 -      -     0.80   0.04    -     0.16    -      -     cmp	rdx, rdi
 -      -      -      -      -     1.00    -      -     jae	.LBB8_3
 -      -     0.13   0.74    -     0.13    -      -     test	al, 1
 -      -      -      -      -     1.00    -      -     jne	.LBB8_2
 -      -     0.10   0.90    -      -      -      -     lea	rdi, [2*rdx + 4]
 -      -     0.09   0.91    -      -      -      -     cmp	rcx, rdi
 -      -      -      -      -     1.00    -      -     jne	.LBB8_3
 -      -      -      -      -     1.00    -      -     ret
 -      -      -      -      -      -      -      -     xor	esi, esi
 -      -     0.29   0.13    -     0.58    -      -     sub	rsp, 24
 -      -      -      -     1.00    -     0.72   0.28   mov	qword ptr [rsp], rsi
 -      -      -      -     1.00    -     0.28   0.72   mov	qword ptr [rsp + 8], rax
 -      -      -      -     1.00    -     0.72   0.28   mov	qword ptr [rsp + 16], rcx
 -      -     0.76   0.24    -      -      -      -     lea	rdi, [rip + .Lanon.HASH.2]
 -      -     0.82   0.18    -      -      -      -     lea	rcx, [rip + .Lanon.HASH.1]
 -      -     0.92   0.08    -      -      -      -     lea	r8, [rip + .Lanon.HASH.4]
 -      -     0.09   0.68    -     0.23    -      -     mov	rdx, rsp
 -      -     0.16   0.84    -      -      -      -     mov	esi, 54
 -      -      -      -     1.00   1.00   0.54   1.46   call	qword ptr [rip + core::result::unwrap_failed@GOTPCREL]

 ```

</div>
    </details></div>

</div>
    </details></div>

```rust
fn into_mut(r: Self) -> &'a  mut T
```



## zerocopy::ref::def::Ref::into_ref

*Function*

Converts this `Ref` into a reference.

`into_ref` consumes the `Ref`, and returns a reference to `T`.

Note: this is an associated function, which means that you have to call
it as `Ref::into_ref(r)` instead of `r.into_ref()`. This is so that
there is no conflict with a method on the inner type.

<h5 id='method.ref_type_into_ref.codegen'>
    <a class='doc-anchor' href='#method.ref_type_into_ref.codegen'>§</a>
    Code Generation
</h5>

 This abstraction is safe and cheap, but does not necessarily
 have zero runtime cost. The codegen you experience in practice
 will depend on optimization level, the layout of the destination
 type, and what the compiler can prove about the source.


 The below examples illustrate typical codegen for
 increasingly complex types:


<div class='codegen-tabs' style='--arity: 3'>
    <details name='tab-ref_type_into_ref' style='--n: 1'open>
        <summary><h6>Sized</h6></summary>
        <div>


<div class='codegen-tabs' style='--arity: 4'>
    <details name='tab-ref_type_into_ref_static_size' style='--n: 1'>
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
        #[derive($trait, KnownLayout, Immutable, IntoBytes)]
        #[repr(C, align(2))]
        pub struct $name {
            magic_number: $leading_field,
            mug_size: u8,
            temperature: u8,
            marshmallows: [u8; 2],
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
    <details name='tab-ref_type_into_ref_static_size' style='--n: 2'>
        <summary><h6>Benchmark</h6></summary>
        <div>

 ```ignore
// Copyright 2026 The Fuchsia Authors
//
// Licensed under a BSD-style license <LICENSE-BSD>, Apache License, Version 2.0
// <LICENSE-APACHE or https://www.apache.org/licenses/LICENSE-2.0>, or the MIT
// license <LICENSE-MIT or https://opensource.org/licenses/MIT>, at your option.
// This file may not be copied, modified, or distributed except according to
// those terms.

use zerocopy::Ref;

#[path = "formats/coco_static_size.rs"]
mod format;

#[unsafe(no_mangle)]
fn bench_ref_type_into_ref_static_size(
    source: Ref<&[u8], format::LocoPacket>,
) -> &format::LocoPacket {
    Ref::into_ref(source)
}

 ```

</div>
    </details>
    <details name='tab-ref_type_into_ref_static_size' style='--n: 3'open>
        <summary><h6>Assembly</h6></summary>
        <div>

 ```plain
bench_ref_type_into_ref_static_size:
	mov rax, qword ptr [rdi]
	ret

 ```

</div>
    </details>
    <details name='tab-ref_type_into_ref_static_size' style='--n: 4'>
        <summary><h6>Machine Code Analysis</h6></summary>
        <div>

 ```plain
Iterations:        100
Instructions:      200
Total Cycles:      103
Total uOps:        200

Dispatch Width:    4
uOps Per Cycle:    1.94
IPC:               1.94
Block RThroughput: 1.0


Instruction Info:
[1]: #uOps
[2]: Latency
[3]: RThroughput
[4]: MayLoad
[5]: MayStore
[6]: HasSideEffects (U)

[1]    [2]    [3]    [4]    [5]    [6]    Instructions:
 1      5     0.50    *                   mov	rax, qword ptr [rdi]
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
 -      -      -      -      -     1.00   0.50   0.50   

Resource pressure by instruction:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  Instructions:
 -      -      -      -      -      -     0.50   0.50   mov	rax, qword ptr [rdi]
 -      -      -      -      -     1.00    -      -     ret

 ```

</div>
    </details></div>

</div>
    </details>
    <details name='tab-ref_type_into_ref' style='--n: 2'>
        <summary><h6>Unsized</h6></summary>
        <div>


<div class='codegen-tabs' style='--arity: 4'>
    <details name='tab-ref_type_into_ref_dynamic_size' style='--n: 1'>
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
    <details name='tab-ref_type_into_ref_dynamic_size' style='--n: 2'>
        <summary><h6>Benchmark</h6></summary>
        <div>

 ```ignore
// Copyright 2026 The Fuchsia Authors
//
// Licensed under a BSD-style license <LICENSE-BSD>, Apache License, Version 2.0
// <LICENSE-APACHE or https://www.apache.org/licenses/LICENSE-2.0>, or the MIT
// license <LICENSE-MIT or https://opensource.org/licenses/MIT>, at your option.
// This file may not be copied, modified, or distributed except according to
// those terms.

use zerocopy::Ref;

#[path = "formats/coco_dynamic_size.rs"]
mod format;

#[unsafe(no_mangle)]
fn bench_ref_type_into_ref_dynamic_size(
    source: Ref<&[u8], format::LocoPacket>,
) -> &format::LocoPacket {
    Ref::into_ref(source)
}

 ```

</div>
    </details>
    <details name='tab-ref_type_into_ref_dynamic_size' style='--n: 3'open>
        <summary><h6>Assembly</h6></summary>
        <div>

 ```plain
bench_ref_type_into_ref_dynamic_size:
	mov rdx, qword ptr [rdi + 16]
	mov rax, qword ptr [rdi]
	mov rcx, qword ptr [rdi + 8]
	mov esi, 1
	movabs rdi, 4611686018427387902
	cmp rdx, rdi
	jae .LBB8_3
	test al, 1
	jne .LBB8_2
	lea rdi, [2*rdx + 4]
	cmp rcx, rdi
	jne .LBB8_3
	ret
.LBB8_2:
	xor esi, esi
.LBB8_3:
	sub rsp, 24
	mov qword ptr [rsp], rsi
	mov qword ptr [rsp + 8], rax
	mov qword ptr [rsp + 16], rcx
	lea rdi, [rip + .Lanon.HASH.2]
	lea rcx, [rip + .Lanon.HASH.1]
	lea r8, [rip + .Lanon.HASH.4]
	mov rdx, rsp
	mov esi, 54
	call qword ptr [rip + core::result::unwrap_failed@GOTPCREL]

 ```

</div>
    </details>
    <details name='tab-ref_type_into_ref_dynamic_size' style='--n: 4'>
        <summary><h6>Machine Code Analysis</h6></summary>
        <div>

 ```plain
Iterations:        100
Instructions:      2400
Total Cycles:      1647
Total uOps:        2700

Dispatch Width:    4
uOps Per Cycle:    1.64
IPC:               1.46
Block RThroughput: 6.8


Instruction Info:
[1]: #uOps
[2]: Latency
[3]: RThroughput
[4]: MayLoad
[5]: MayStore
[6]: HasSideEffects (U)

[1]    [2]    [3]    [4]    [5]    [6]    Instructions:
 1      5     0.50    *                   mov	rdx, qword ptr [rdi + 16]
 1      5     0.50    *                   mov	rax, qword ptr [rdi]
 1      5     0.50    *                   mov	rcx, qword ptr [rdi + 8]
 1      1     0.33                        mov	esi, 1
 1      1     0.33                        movabs	rdi, 4611686018427387902
 1      1     0.33                        cmp	rdx, rdi
 1      1     1.00                        jae	.LBB8_3
 1      1     0.33                        test	al, 1
 1      1     1.00                        jne	.LBB8_2
 1      1     0.50                        lea	rdi, [2*rdx + 4]
 1      1     0.33                        cmp	rcx, rdi
 1      1     1.00                        jne	.LBB8_3
 1      1     1.00                  U     ret
 1      0     0.25                        xor	esi, esi
 1      1     0.33                        sub	rsp, 24
 1      1     1.00           *            mov	qword ptr [rsp], rsi
 1      1     1.00           *            mov	qword ptr [rsp + 8], rax
 1      1     1.00           *            mov	qword ptr [rsp + 16], rcx
 1      1     0.50                        lea	rdi, [rip + .Lanon.HASH.2]
 1      1     0.50                        lea	rcx, [rip + .Lanon.HASH.1]
 1      1     0.50                        lea	r8, [rip + .Lanon.HASH.4]
 1      1     0.33                        mov	rdx, rsp
 1      1     0.33                        mov	esi, 54
 4      7     1.00    *                   call	qword ptr [rip + core::result::unwrap_failed@GOTPCREL]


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
 -      -     5.15   5.74   4.00   6.11   3.98   4.02   

Resource pressure by instruction:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  Instructions:
 -      -      -      -      -      -     0.71   0.29   mov	rdx, qword ptr [rdi + 16]
 -      -      -      -      -      -     0.72   0.28   mov	rax, qword ptr [rdi]
 -      -      -      -      -      -     0.29   0.71   mov	rcx, qword ptr [rdi + 8]
 -      -     0.83   0.16    -     0.01    -      -     mov	esi, 1
 -      -     0.16   0.84    -      -      -      -     movabs	rdi, 4611686018427387902
 -      -     0.80   0.04    -     0.16    -      -     cmp	rdx, rdi
 -      -      -      -      -     1.00    -      -     jae	.LBB8_3
 -      -     0.13   0.74    -     0.13    -      -     test	al, 1
 -      -      -      -      -     1.00    -      -     jne	.LBB8_2
 -      -     0.10   0.90    -      -      -      -     lea	rdi, [2*rdx + 4]
 -      -     0.09   0.91    -      -      -      -     cmp	rcx, rdi
 -      -      -      -      -     1.00    -      -     jne	.LBB8_3
 -      -      -      -      -     1.00    -      -     ret
 -      -      -      -      -      -      -      -     xor	esi, esi
 -      -     0.29   0.13    -     0.58    -      -     sub	rsp, 24
 -      -      -      -     1.00    -     0.72   0.28   mov	qword ptr [rsp], rsi
 -      -      -      -     1.00    -     0.28   0.72   mov	qword ptr [rsp + 8], rax
 -      -      -      -     1.00    -     0.72   0.28   mov	qword ptr [rsp + 16], rcx
 -      -     0.76   0.24    -      -      -      -     lea	rdi, [rip + .Lanon.HASH.2]
 -      -     0.82   0.18    -      -      -      -     lea	rcx, [rip + .Lanon.HASH.1]
 -      -     0.92   0.08    -      -      -      -     lea	r8, [rip + .Lanon.HASH.4]
 -      -     0.09   0.68    -     0.23    -      -     mov	rdx, rsp
 -      -     0.16   0.84    -      -      -      -     mov	esi, 54
 -      -      -      -     1.00   1.00   0.54   1.46   call	qword ptr [rip + core::result::unwrap_failed@GOTPCREL]

 ```

</div>
    </details></div>

</div>
    </details>
    <details name='tab-ref_type_into_ref' style='--n: 3'>
        <summary><h6>Dynamically Padded</h6></summary>
        <div>


<div class='codegen-tabs' style='--arity: 4'>
    <details name='tab-ref_type_into_ref_dynamic_padding' style='--n: 1'>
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
    <details name='tab-ref_type_into_ref_dynamic_padding' style='--n: 2'>
        <summary><h6>Benchmark</h6></summary>
        <div>

 ```ignore
// Copyright 2026 The Fuchsia Authors
//
// Licensed under a BSD-style license <LICENSE-BSD>, Apache License, Version 2.0
// <LICENSE-APACHE or https://www.apache.org/licenses/LICENSE-2.0>, or the MIT
// license <LICENSE-MIT or https://opensource.org/licenses/MIT>, at your option.
// This file may not be copied, modified, or distributed except according to
// those terms.

use zerocopy::Ref;

#[path = "formats/coco_dynamic_padding.rs"]
mod format;

#[unsafe(no_mangle)]
fn bench_ref_type_into_ref_dynamic_padding(
    source: Ref<&[u8], format::LocoPacket>,
) -> &format::LocoPacket {
    Ref::into_ref(source)
}

 ```

</div>
    </details>
    <details name='tab-ref_type_into_ref_dynamic_padding' style='--n: 3'open>
        <summary><h6>Assembly</h6></summary>
        <div>

 ```plain
bench_ref_type_into_ref_dynamic_padding:
	mov rdx, qword ptr [rdi + 16]
	mov rax, qword ptr [rdi]
	mov rcx, qword ptr [rdi + 8]
	mov esi, 1
	movabs rdi, 3074457345618258599
	cmp rdx, rdi
	jae .LBB8_3
	test al, 3
	jne .LBB8_2
	lea rdi, [rdx + 2*rdx]
	or rdi, 3
	add rdi, 9
	cmp rcx, rdi
	jne .LBB8_3
	ret
.LBB8_2:
	xor esi, esi
.LBB8_3:
	sub rsp, 24
	mov qword ptr [rsp], rsi
	mov qword ptr [rsp + 8], rax
	mov qword ptr [rsp + 16], rcx
	lea rdi, [rip + .Lanon.HASH.2]
	lea rcx, [rip + .Lanon.HASH.1]
	lea r8, [rip + .Lanon.HASH.4]
	mov rdx, rsp
	mov esi, 54
	call qword ptr [rip + core::result::unwrap_failed@GOTPCREL]

 ```

</div>
    </details>
    <details name='tab-ref_type_into_ref_dynamic_padding' style='--n: 4'>
        <summary><h6>Machine Code Analysis</h6></summary>
        <div>

 ```plain
Iterations:        100
Instructions:      2600
Total Cycles:      1812
Total uOps:        2900

Dispatch Width:    4
uOps Per Cycle:    1.60
IPC:               1.43
Block RThroughput: 7.3


Instruction Info:
[1]: #uOps
[2]: Latency
[3]: RThroughput
[4]: MayLoad
[5]: MayStore
[6]: HasSideEffects (U)

[1]    [2]    [3]    [4]    [5]    [6]    Instructions:
 1      5     0.50    *                   mov	rdx, qword ptr [rdi + 16]
 1      5     0.50    *                   mov	rax, qword ptr [rdi]
 1      5     0.50    *                   mov	rcx, qword ptr [rdi + 8]
 1      1     0.33                        mov	esi, 1
 1      1     0.33                        movabs	rdi, 3074457345618258599
 1      1     0.33                        cmp	rdx, rdi
 1      1     1.00                        jae	.LBB8_3
 1      1     0.33                        test	al, 3
 1      1     1.00                        jne	.LBB8_2
 1      1     0.50                        lea	rdi, [rdx + 2*rdx]
 1      1     0.33                        or	rdi, 3
 1      1     0.33                        add	rdi, 9
 1      1     0.33                        cmp	rcx, rdi
 1      1     1.00                        jne	.LBB8_3
 1      1     1.00                  U     ret
 1      0     0.25                        xor	esi, esi
 1      1     0.33                        sub	rsp, 24
 1      1     1.00           *            mov	qword ptr [rsp], rsi
 1      1     1.00           *            mov	qword ptr [rsp + 8], rax
 1      1     1.00           *            mov	qword ptr [rsp + 16], rcx
 1      1     0.50                        lea	rdi, [rip + .Lanon.HASH.2]
 1      1     0.50                        lea	rcx, [rip + .Lanon.HASH.1]
 1      1     0.50                        lea	r8, [rip + .Lanon.HASH.4]
 1      1     0.33                        mov	rdx, rsp
 1      1     0.33                        mov	esi, 54
 4      7     1.00    *                   call	qword ptr [rip + core::result::unwrap_failed@GOTPCREL]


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
 -      -     6.41   6.42   4.00   6.17   3.99   4.01   

Resource pressure by instruction:
[0]    [1]    [2]    [3]    [4]    [5]    [6.0]  [6.1]  Instructions:
 -      -      -      -      -      -     0.54   0.46   mov	rdx, qword ptr [rdi + 16]
 -      -      -      -      -      -     0.50   0.50   mov	rax, qword ptr [rdi]
 -      -      -      -      -      -     0.49   0.51   mov	rcx, qword ptr [rdi + 8]
 -      -     0.52   0.47    -     0.01    -      -     mov	esi, 1
 -      -     0.47   0.53    -      -      -      -     movabs	rdi, 3074457345618258599
 -      -     0.47   0.53    -      -      -      -     cmp	rdx, rdi
 -      -      -      -      -     1.00    -      -     jae	.LBB8_3
 -      -     0.54   0.44    -     0.02    -      -     test	al, 3
 -      -      -      -      -     1.00    -      -     jne	.LBB8_2
 -      -     0.44   0.56    -      -      -      -     lea	rdi, [rdx + 2*rdx]
 -      -     0.48   0.52    -      -      -      -     or	rdi, 3
 -      -     0.48   0.48    -     0.04    -      -     add	rdi, 9
 -      -     0.51   0.39    -     0.10    -      -     cmp	rcx, rdi
 -      -      -      -      -     1.00    -      -     jne	.LBB8_3
 -      -      -      -      -     1.00    -      -     ret
 -      -      -      -      -      -      -      -     xor	esi, esi
 -      -     0.53   0.47    -      -      -      -     sub	rsp, 24
 -      -      -      -     1.00    -     0.52   0.48   mov	qword ptr [rsp], rsi
 -      -      -      -     1.00    -     0.48   0.52   mov	qword ptr [rsp + 8], rax
 -      -      -      -     1.00    -     0.52   0.48   mov	qword ptr [rsp + 16], rcx
 -      -     0.49   0.51    -      -      -      -     lea	rdi, [rip + .Lanon.HASH.2]
 -      -     0.46   0.54    -      -      -      -     lea	rcx, [rip + .Lanon.HASH.1]
 -      -     0.54   0.46    -      -      -      -     lea	r8, [rip + .Lanon.HASH.4]
 -      -     0.04   0.06    -     0.90    -      -     mov	rdx, rsp
 -      -     0.44   0.46    -     0.10    -      -     mov	esi, 54
 -      -      -      -     1.00   1.00   0.94   1.06   call	qword ptr [rip + core::result::unwrap_failed@GOTPCREL]

 ```

</div>
    </details></div>

</div>
    </details></div>

```rust
fn into_ref(r: Self) -> &'a T
```



