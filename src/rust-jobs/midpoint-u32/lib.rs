#![no_std]

// Property: for all u32 a, b, midpoint(a, b) does not panic (no overflow) and
// equals floor((a + b) / 2) computed exactly in u64.
//
// Overflow checks are on (dev profile) and panics are verifier errors
// (sea-lib `panic_error`), so "does not panic" is checked too.
//
// test_midpoint     -> unsat
// testfail_midpoint -> sat: the textbook `(a + b) / 2` with wrapping add.

use verifier;

/// Overflow-free floor midpoint.
#[inline(never)]
fn midpoint(a: u32, b: u32) -> u32 {
    (a & b) + ((a ^ b) >> 1)
}

/// Mutant: wraps when a + b > u32::MAX.
#[inline(never)]
fn midpoint_mutant(a: u32, b: u32) -> u32 {
    a.wrapping_add(b) / 2
}

#[no_mangle]
pub extern "C" fn entrypt() {
    test_midpoint();
}

fn check(f: fn(u32, u32) -> u32) {
    let a: u32 = verifier::any!();
    let b: u32 = verifier::any!();

    let m = f(a, b);

    // 19ebae2 pattern: expected is opaque to rustc, tied to a, b only by assume!.
    let expected: u32 = verifier::any!();
    verifier::assume!(expected as u64 == (a as u64 + b as u64) / 2);

    verifier::vassert!(m == expected);
}

#[no_mangle]
fn test_midpoint() {
    check(midpoint);
}

#[no_mangle]
fn testfail_midpoint() {
    check(midpoint_mutant);
}
