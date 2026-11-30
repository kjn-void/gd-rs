cmake_minimum_required(VERSION 3.24)
project(expression_lua LANGUAGES C CXX)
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

# ## Lua 5.4.9, pinned to the lua/lua GitHub tag. Built as a static C library with the
# standard library set; the interpreter, compiler driver and test sources are excluded.
FetchContent_Declare(expression_lua_lua
    URL https://codeload.github.com/lua/lua/tar.gz/refs/tags/v5.4.9
    URL_HASH SHA256=76def9b3b100e029bfbe37c985d869d0ed993a0cf1a157df282d6dcd9d6a4e15
    DOWNLOAD_EXTRACT_TIMESTAMP FALSE
)
FetchContent_MakeAvailable(expression_lua_lua)
file(GLOB lua_sources "${expression_lua_lua_SOURCE_DIR}/l*.c")
list(REMOVE_ITEM lua_sources
    "${expression_lua_lua_SOURCE_DIR}/lua.c"
    "${expression_lua_lua_SOURCE_DIR}/luac.c"
    "${expression_lua_lua_SOURCE_DIR}/ltests.c")
add_library(expression_lua_lua STATIC ${lua_sources})
set_target_properties(expression_lua_lua PROPERTIES C_STANDARD 99 C_EXTENSIONS OFF)
target_compile_definitions(expression_lua_lua PRIVATE LUA_USE_POSIX)
target_include_directories(expression_lua_lua PUBLIC "${expression_lua_lua_SOURCE_DIR}")
if(NOT WIN32)
    target_link_libraries(expression_lua_lua PUBLIC m)
endif()

# The forum test includes "lua/lua.h"; forward that installed-layout path.
set(lua_compat_include "${CMAKE_CURRENT_BINARY_DIR}/lua-compat-include")
foreach(header lua.h lauxlib.h lualib.h luaconf.h)
    file(GENERATE OUTPUT "${lua_compat_include}/lua/${header}"
        CONTENT "#pragma once\n#include <${header}>\n")
endforeach()
target_include_directories(expression_lua_lua PUBLIC "${lua_compat_include}")

# ## GD benchmark timing source, with the same build-only adaptations as arguments_find.
include(CheckIncludeFileCXX)
set(saved_required_flags "${CMAKE_REQUIRED_FLAGS}")
set(CMAKE_REQUIRED_FLAGS "${CMAKE_REQUIRED_FLAGS} -std=c++23")
check_include_file_cxx(print GD_EXPRESSION_LUA_HAS_PRINT_HEADER)
set(CMAKE_REQUIRED_FLAGS "${saved_required_flags}")
set(benchmark_source "${GD_SOURCE_DIR}/source/gd_benchmark.cpp")
if(APPLE OR NOT GD_EXPRESSION_LUA_HAS_PRINT_HEADER)
    # Adapt generated copies only. GCC 13 lacks an unused <print> include;
    # Darwin size_t is ambiguous in GD's reporting helpers. Neither adaptation
    # changes the timing loop.
    set(benchmark_compat "${CMAKE_CURRENT_BINARY_DIR}/gd-benchmark-compat")
    file(MAKE_DIRECTORY "${benchmark_compat}")
    file(READ "${GD_SOURCE_DIR}/source/gd_benchmark.h" benchmark_header)
    if(NOT GD_EXPRESSION_LUA_HAS_PRINT_HEADER)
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
FetchContent_Declare(expression_lua_catch2
    URL https://codeload.github.com/catchorg/Catch2/tar.gz/2b60af89e23d28eefc081bc930831ee9d45ea58b
    URL_HASH SHA256=553e6c94498c42edaecc9c8459f1a320a7e4cf49155635cf7123212bb9f09cf2
    DOWNLOAD_EXTRACT_TIMESTAMP FALSE
) # Catch2 v3.8.1
FetchContent_MakeAvailable(expression_lua_catch2)

add_executable(gd_expression_lua_forum_test
    "../../cpp-reference/expression_lua_forum_test.cpp" "${benchmark_source}")
target_compile_features(gd_expression_lua_forum_test PRIVATE cxx_std_23)
target_link_libraries(gd_expression_lua_forum_test
    PRIVATE gd::core expression_lua_lua Catch2::Catch2WithMain)
if(DEFINED benchmark_compat)
    target_include_directories(gd_expression_lua_forum_test BEFORE PRIVATE "${benchmark_compat}")
endif()
# The bug-fixed copy (external/gd-opt) assigns with `+=`, which changes one forum check.
option(GD_EXPRESSION_FIXED "Build against the bug-fixed gd-expression copy" OFF)
if(GD_EXPRESSION_FIXED)
    target_compile_definitions(gd_expression_lua_forum_test PRIVATE GD_EXPRESSION_FIXED)
    # expected results for every fixed defect, and Lua as an oracle for random programs
    add_executable(gd_expression_fixes_test expression_fixes_test.cpp)
    target_compile_features(gd_expression_fixes_test PRIVATE cxx_std_20)
    target_link_libraries(gd_expression_fixes_test PRIVATE gd::core expression_lua_lua Catch2::Catch2WithMain)
endif()
enable_testing()
add_test(NAME gd_expression_lua_forum_test COMMAND gd_expression_lua_forum_test "[benchmark]")

# ## Differential checker: build against both GD checkouts and diff the outputs.
add_executable(gd_expression_diff expression_diff.cpp)
target_compile_features(gd_expression_diff PRIVATE cxx_std_20)
target_link_libraries(gd_expression_diff PRIVATE gd::core)

# ## Reproducers for defects in the original engine (see ../BUGS.md).
add_executable(gd_expression_bugs expression_bugs.cpp)
target_compile_features(gd_expression_bugs PRIVATE cxx_std_20)
target_link_libraries(gd_expression_bugs PRIVATE gd::core)
