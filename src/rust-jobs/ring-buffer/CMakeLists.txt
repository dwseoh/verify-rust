c_rust_llvm(ring-buffer ring-buffer.c CUSTOM_PANIC_NO_STD)

# test_* -> unsat (property holds), testfail_* -> sat (mutant must be caught)
sea_discover_tests(ring-buffer)
