#![no_std]

// Property: for any reachable state of a capacity-4 u8 ring buffer with free
// space (head < 4, len < 4, arbitrary contents), push(x) succeeds, and popping
// len+1 times returns x on the last pop, after which the buffer is empty and a
// further pop returns None.
//
// test_ring_fifo     -> unsat
// testfail_ring_fifo -> sat: push writes one slot too far.

use verifier;

const CAP: usize = 4;

/// Fixed-capacity FIFO. `MUTANT = true` selects the buggy push.
struct Ring<const MUTANT: bool> {
    buf: [u8; CAP],
    head: usize,
    len: usize,
}

impl<const MUTANT: bool> Ring<MUTANT> {
    #[inline(never)]
    fn push(&mut self, x: u8) -> Result<(), u8> {
        if self.len == CAP {
            return Err(x);
        }
        let tail = if MUTANT {
            (self.head + self.len + 1) % CAP // bug: off by one slot
        } else {
            (self.head + self.len) % CAP
        };
        self.buf[tail] = x;
        self.len += 1;
        Ok(())
    }

    #[inline(never)]
    fn pop(&mut self) -> Option<u8> {
        if self.len == 0 {
            return None;
        }
        let v = self.buf[self.head];
        self.head = (self.head + 1) % CAP;
        self.len -= 1;
        Some(v)
    }
}

#[no_mangle]
pub extern "C" fn entrypt() {
    test_ring_fifo();
}

fn check<const MUTANT: bool>() {
    // Arbitrary state with free space. Bounds: head < CAP, len < CAP.
    let head: usize = verifier::any!();
    let len: usize = verifier::any!();
    verifier::assume!(head < CAP);
    verifier::assume!(len < CAP);
    let mut rb: Ring<MUTANT> = Ring {
        buf: [verifier::any!(), verifier::any!(), verifier::any!(), verifier::any!()],
        head,
        len,
    };

    let x: u8 = verifier::any!();
    verifier::vassert!(rb.push(x).is_ok());

    // Drain the `len` older elements; constant trip count so LLVM unrolls.
    for i in 0..CAP - 1 {
        if i == len {
            break;
        }
        verifier::vassert!(rb.pop().is_some());
    }

    // 19ebae2 pattern: compare against an opaque copy of x.
    let expected: u8 = verifier::any!();
    verifier::assume!(expected == x);
    verifier::vassert!(rb.pop() == Some(expected));
    verifier::vassert!(rb.pop().is_none());
}

#[no_mangle]
fn test_ring_fifo() {
    check::<false>();
}

#[no_mangle]
fn testfail_ring_fifo() {
    check::<true>();
}
