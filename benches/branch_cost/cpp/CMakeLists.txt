cmake_minimum_required(VERSION 3.24)
project(branch_cost LANGUAGES C CXX)
set(CMAKE_CXX_EXTENSIONS OFF)
if(NOT CMAKE_BUILD_TYPE)
    set(CMAKE_BUILD_TYPE Release CACHE STRING "Build configuration" FORCE)
endif()
get_filename_component(GD_SOURCE_DIR_DEFAULT "../../../external/gd" ABSOLUTE BASE_DIR "${CMAKE_CURRENT_LIST_DIR}")
set(GD_SOURCE_DIR "${GD_SOURCE_DIR_DEFAULT}" CACHE PATH "GD source checkout")
include("${CMAKE_CURRENT_LIST_DIR}/../../cpp-reference/cmake/GdCore.cmake")
# gd_com.h (reached through gd_database_sqlite.h) names an unqualified nullptr_t, which
# Clang with libstdc++ 15 does not declare transitively. Build-only; gd_core is not timed.
if(NOT APPLE)
    set(nullptr_shim "${CMAKE_CURRENT_BINARY_DIR}/gd-nullptr-shim.h")
    file(WRITE "${nullptr_shim}" "#pragma once\n#include <cstddef>\nusing std::nullptr_t;\n")
    target_compile_options(gd_core PRIVATE "SHELL:-include ${nullptr_shim}")
endif()

# ## GD benchmark timing source, with the same build-only adaptations as arguments_find.
include(CheckIncludeFileCXX)
set(saved_required_flags "${CMAKE_REQUIRED_FLAGS}")
set(CMAKE_REQUIRED_FLAGS "${CMAKE_REQUIRED_FLAGS} -std=c++23")
check_include_file_cxx(print GD_BRANCH_COST_HAS_PRINT_HEADER)
set(CMAKE_REQUIRED_FLAGS "${saved_required_flags}")
set(benchmark_source "${GD_SOURCE_DIR}/source/gd_benchmark.cpp")
if(APPLE OR NOT GD_BRANCH_COST_HAS_PRINT_HEADER)
    # Adapt generated copies only. GCC 13 lacks an unused <print> include;
    # Darwin size_t is ambiguous in GD's reporting helpers. Neither adaptation
    # changes the timing loop.
    set(benchmark_compat "${CMAKE_CURRENT_BINARY_DIR}/gd-benchmark-compat")
    file(MAKE_DIRECTORY "${benchmark_compat}")
    file(READ "${GD_SOURCE_DIR}/source/gd_benchmark.h" benchmark_header)
    if(NOT GD_BRANCH_COST_HAS_PRINT_HEADER)
        string(REPLACE "#include <print>" "" benchmark_header "${benchmark_header}")
    endif()
    file(WRITE "${benchmark_compat}/gd_benchmark.h" "${benchmark_header}")
    file(READ "${benchmark_source}" benchmark_text)
    if(APPLE)
        string(REPLACE "arguments_.append(\"Iterations\", result_.m_uIterations);"
            "arguments_.append(\"Iterations\", static_cast<std::uint64_t>(result_.m_uIterations));"
            benchmark_text "${benchmark_text}")
    endif()
    set(benchmark_source "${benchmark_compat}/gd_benchmark.cpp")
    file(WRITE "${benchmark_source}" "${benchmark_text}")
endif()

# ## Catch2 v3.8.1 supplies TEST_CASE, CHECK and main.
set(CATCH_BUILD_TESTING OFF CACHE BOOL "" FORCE)
set(CATCH_BUILD_EXAMPLES OFF CACHE BOOL "" FORCE)
FetchContent_Declare(branch_cost_catch2
    URL https://codeload.github.com/catchorg/Catch2/tar.gz/2b60af89e23d28eefc081bc930831ee9d45ea58b
    URL_HASH SHA256=553e6c94498c42edaecc9c8459f1a320a7e4cf49155635cf7123212bb9f09cf2
    DOWNLOAD_EXTRACT_TIMESTAMP FALSE
) # Catch2 v3.8.1
FetchContent_MakeAvailable(branch_cost_catch2)

add_executable(gd_branch_cost_forum_test
    "../../cpp-reference/branch_cost_forum_test.cpp" "${benchmark_source}")
target_compile_features(gd_branch_cost_forum_test PRIVATE cxx_std_23)
target_link_libraries(gd_branch_cost_forum_test PRIVATE gd::core Catch2::Catch2WithMain)
if(DEFINED benchmark_compat)
    target_include_directories(gd_branch_cost_forum_test BEFORE PRIVATE "${benchmark_compat}")
endif()
enable_testing()
add_test(NAME gd_branch_cost_forum_test COMMAND gd_branch_cost_forum_test "[benchmark]")

# ## Follow-up: how long a repeating pattern each CPU's branch predictor can learn.
# Plain executable (no Catch2); the kernel's inline asm keeps the branch on every compiler.
add_executable(branch_pattern_sweep "../../cpp-reference/branch_pattern_sweep.cpp" "${benchmark_source}")
target_compile_features(branch_pattern_sweep PRIVATE cxx_std_23)
target_link_libraries(branch_pattern_sweep PRIVATE gd::core)
if(DEFINED benchmark_compat)
    target_include_directories(branch_pattern_sweep BEFORE PRIVATE "${benchmark_compat}")
endif()
