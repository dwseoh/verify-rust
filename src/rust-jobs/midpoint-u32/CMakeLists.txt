c_rust_llvm(midpoint-u32 midpoint-u32.c CUSTOM_PANIC_NO_STD)

# test_* -> unsat (property holds), testfail_* -> sat (mutant must be caught)
sea_discover_tests(midpoint-u32)
