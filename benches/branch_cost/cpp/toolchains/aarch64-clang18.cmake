# Cross-compile the forum test for AArch64 Linux with Clang 18 on an x86-64 Ubuntu host,
# using the gcc-cross 13 libstdc++ and multiarch paths (no sysroot: glibc's libm.a is a
# linker script with absolute paths that a sysroot would prefix twice). Linked statically.
set(CMAKE_SYSTEM_NAME Linux)
set(CMAKE_SYSTEM_PROCESSOR aarch64)
set(CMAKE_C_COMPILER clang-18)
set(CMAKE_CXX_COMPILER clang++-18)
set(triple aarch64-linux-gnu)
set(CMAKE_C_COMPILER_TARGET ${triple})
set(CMAKE_CXX_COMPILER_TARGET ${triple})
set(common "--gcc-install-dir=/usr/lib/gcc-cross/aarch64-linux-gnu/13")
set(CMAKE_C_FLAGS_INIT "${common}")
set(CMAKE_CXX_FLAGS_INIT "${common}")
set(CMAKE_EXE_LINKER_FLAGS_INIT "${common} -static")
set(CMAKE_FIND_ROOT_PATH_MODE_PROGRAM NEVER)
set(CMAKE_FIND_ROOT_PATH_MODE_LIBRARY ONLY)
set(CMAKE_FIND_ROOT_PATH_MODE_INCLUDE ONLY)
