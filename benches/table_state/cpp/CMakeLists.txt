cmake_minimum_required(VERSION 3.24)
project(table_state LANGUAGES C CXX)
set(CMAKE_CXX_EXTENSIONS OFF)
if(NOT CMAKE_BUILD_TYPE)
    set(CMAKE_BUILD_TYPE Release CACHE STRING "Build configuration" FORCE)
endif()
get_filename_component(GD_SOURCE_DIR_DEFAULT "../../../external/gd" ABSOLUTE BASE_DIR "${CMAKE_CURRENT_LIST_DIR}")
set(GD_SOURCE_DIR "${GD_SOURCE_DIR_DEFAULT}" CACHE PATH "GD source checkout")
include("${CMAKE_CURRENT_LIST_DIR}/../../cpp-reference/cmake/GdCore.cmake")
# gd_com.h (reached through gd_database_sqlite.h) names an unqualified nullptr_t, which
# Clang with libstdc++ 15 does not declare transitively. Build-only.
if(NOT APPLE)
    set(nullptr_shim "${CMAKE_CURRENT_BINARY_DIR}/gd-nullptr-shim.h")
    file(WRITE "${nullptr_shim}" "#pragma once\n#include <cstddef>\nusing std::nullptr_t;\n")
    target_compile_options(gd_core PRIVATE "SHELL:-include ${nullptr_shim}")
endif()

# ## Reproducers for unprotected table_column_buffer state (see ../README.md).
# With GD_ENABLE_SANITIZERS, gd::core carries the sanitizer flags to this target too.
add_executable(gd_table_state_repro table_state_repro.cpp)
target_compile_features(gd_table_state_repro PRIVATE cxx_std_20)
target_link_libraries(gd_table_state_repro PRIVATE gd::core)
