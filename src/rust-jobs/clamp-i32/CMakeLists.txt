c_rust_llvm(clamp-i32 clamp-i32.c CUSTOM_PANIC_NO_STD)

# test_* -> unsat (property holds), testfail_* -> sat (mutant must be caught)
sea_discover_tests(clamp-i32)
