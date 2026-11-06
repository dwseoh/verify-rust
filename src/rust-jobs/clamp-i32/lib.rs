#![no_std]

// Property: for all i32 x, lo, hi with lo <= hi, clamp(x, lo, hi) returns lo
// if x < lo, hi if x > hi, else x (so the result always lies in [lo, hi]).
//
// test_clamp     -> unsat: the property holds for every input.
// testfail_clamp -> sat:   a mutant with an off-by-one bound check is caught.

use verifier;

/// Saturating clamp. Requires lo <= hi.
#[inline(never)]
fn clamp(x: i32, lo: i32, hi: i32) -> i32 {
    if x < lo {
        lo
    } else if x > hi {
        hi
    } else {
        x
    }
}

/// Mutant: off-by-one on the upper side; `x >= hi` returns `hi - 1`.
#[inline(never)]
fn clamp_mutant(x: i32, lo: i32, hi: i32) -> i32 {
    if x < lo {
        lo
    } else if x >= hi {
        hi.wrapping_sub(1)
    } else {
        x
    }
}

#[no_mangle]
pub extern "C" fn entrypt() {
    test_clamp();
}

// The expected value comes from a second any!() tied to the inputs only by
// assume!, which rustc cannot see through (19ebae2 pattern). With clamp marked
// #[inline(never)] a direct `lo <= r && r <= hi` assert also survived to the
// bitcode in a control run; the pattern keeps the check alive if that changes.
fn check(f: fn(i32, i32, i32) -> i32) {
    let x: i32 = verifier::any!();
    let lo: i32 = verifier::any!();
    let hi: i32 = verifier::any!();
    verifier::assume!(lo <= hi);

    let r = f(x, lo, hi);

    let expected: i32 = verifier::any!();
    if x < lo {
        verifier::assume!(expected == lo);
    } else if x > hi {
        verifier::assume!(expected == hi);
    } else {
        verifier::assume!(expected == x);
    }

    verifier::vassert!(r == expected);
}

#[no_mangle]
fn test_clamp() {
    check(clamp);
}

#[no_mangle]
fn testfail_clamp() {
    check(clamp_mutant);
}
