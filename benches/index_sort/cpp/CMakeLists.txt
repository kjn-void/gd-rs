cmake_minimum_required(VERSION 3.24)

project(index_sort LANGUAGES C CXX)
set(CMAKE_CXX_EXTENSIONS OFF)

if(NOT CMAKE_BUILD_TYPE AND NOT CMAKE_CONFIGURATION_TYPES)
    set(CMAKE_BUILD_TYPE Release CACHE STRING "Build configuration" FORCE)
endif()

include(FetchContent)

get_filename_component(
    GD_SOURCE_DIR_DEFAULT
    "${CMAKE_CURRENT_LIST_DIR}/../../../external/gd"
    ABSOLUTE
)
set(GD_SOURCE_DIR "${GD_SOURCE_DIR_DEFAULT}" CACHE PATH
    "Path to the C++ GD source tree")

if(NOT EXISTS "${GD_SOURCE_DIR}/source/gd_table_column-buffer.cpp")
    message(FATAL_ERROR
        "GD source is missing at ${GD_SOURCE_DIR}; run git submodule update --init external/gd")
endif()

set(FETCHCONTENT_UPDATES_DISCONNECTED ON)

# Reuse the gd-rs recipe that builds the pinned GD sources.
include("${CMAKE_CURRENT_LIST_DIR}/../../cpp-reference/cmake/GdCore.cmake")

set(BENCHMARK_ENABLE_TESTING OFF CACHE BOOL "" FORCE)
set(BENCHMARK_ENABLE_INSTALL OFF CACHE BOOL "" FORCE)
set(BENCHMARK_ENABLE_GTEST_TESTS OFF CACHE BOOL "" FORCE)
FetchContent_Declare(
    googlebenchmark
    GIT_REPOSITORY https://github.com/google/benchmark.git
    GIT_TAG 192ef10025eb2c4cdd392bc502f0c852196baa48 # v1.9.5
    GIT_SHALLOW TRUE
)
FetchContent_MakeAvailable(googlebenchmark)

add_executable(index_sort_benchmark index_sort_benchmark.cpp)
target_compile_features(index_sort_benchmark PRIVATE cxx_std_20)
# gd_table_row_iterator.h: std::sort over a GD table's rows, for cases 01s-03s.
target_include_directories(index_sort_benchmark PRIVATE "${CMAKE_CURRENT_LIST_DIR}/../../cpp-reference")
target_link_libraries(index_sort_benchmark PRIVATE gd::core benchmark::benchmark)

# Physical, index, and key sort on each of the seven columns (forum post 21314807),
# plus std::sort over a GD row index, or cached SoA keys followed by a gather.
add_executable(sort_methods_benchmark sort_methods_benchmark.cpp)
target_compile_features(sort_methods_benchmark PRIVATE cxx_std_20)
target_include_directories(sort_methods_benchmark PRIVATE "${CMAKE_CURRENT_LIST_DIR}/../../cpp-reference")
target_link_libraries(sort_methods_benchmark PRIVATE gd::core benchmark::benchmark)

enable_testing()
add_executable(gd_key_sort_verify "${CMAKE_CURRENT_LIST_DIR}/../../cpp-reference/gd_table_key_sort_verify.cpp")
target_compile_features(gd_key_sort_verify PRIVATE cxx_std_20)
target_include_directories(gd_key_sort_verify PRIVATE "${CMAKE_CURRENT_LIST_DIR}/../../cpp-reference")
target_link_libraries(gd_key_sort_verify PRIVATE gd::core)
add_test(NAME gd_key_sort_verify COMMAND gd_key_sort_verify)

add_executable(soa_row_iterator_verify "${CMAKE_CURRENT_LIST_DIR}/../../cpp-reference/soa_table_row_iterator_verify.cpp")
target_compile_features(soa_row_iterator_verify PRIVATE cxx_std_20)
target_include_directories(soa_row_iterator_verify PRIVATE "${CMAKE_CURRENT_LIST_DIR}/../../cpp-reference")
add_test(NAME soa_row_iterator_verify COMMAND soa_row_iterator_verify)

# Manual diagnostic: nonzero means the upstream proxy did not write the table.
# Keep it separate from CTest's healthy-path checks while the upstream bug exists.
add_executable(gd_cell_assignment_verify
    "${CMAKE_CURRENT_LIST_DIR}/../../cpp-reference/gd_cell_assignment_verify.cpp")
target_compile_features(gd_cell_assignment_verify PRIVATE cxx_std_23)
target_link_libraries(gd_cell_assignment_verify PRIVATE gd::core)

# Build the timing harness from the same GD checkout as the table library.
option(INDEX_SORT_CACHE_BENCHMARK "Build the Linux/macOS warm/cold cache experiment" OFF)
if(INDEX_SORT_CACHE_BENCHMARK)
    if(NOT CMAKE_SYSTEM_NAME MATCHES "^(Linux|Darwin)$")
        message(FATAL_ERROR "The cache experiment currently supports Linux and macOS")
    endif()
    set(cache_upstream "${CMAKE_CURRENT_BINARY_DIR}/upstream-benchmark")
    file(MAKE_DIRECTORY "${cache_upstream}")
    foreach(file IN ITEMS gd_benchmark.h gd_benchmark.cpp)
        if(NOT EXISTS "${GD_SOURCE_DIR}/source/${file}")
            message(FATAL_ERROR "GD checkout lacks source/${file}; update external/gd")
        endif()
        configure_file("${GD_SOURCE_DIR}/source/${file}" "${cache_upstream}/${file}" COPYONLY)
    endforeach()
    set(cache_benchmark_source "${cache_upstream}/gd_benchmark.cpp")
    if(APPLE)
        # Darwin size_t is unsigned long, while pinned GD's uint64_t overload is
        # unsigned long long. Only the unused reporting helpers need this cast.
        file(READ "${cache_benchmark_source}" cache_benchmark_text)
        string(REPLACE "arguments_.append(\"Iterations\", result_.m_uIterations);"
            "arguments_.append(\"Iterations\", static_cast<std::uint64_t>(result_.m_uIterations));"
            cache_benchmark_text "${cache_benchmark_text}")
        # Temporary patch until GD detects cache sizes on macOS: without it every
        # level falls back to a fixed guess. Apple Silicon reports the performance
        # cores under hw.perflevel0 (the plain keys describe its efficiency cores
        # and are the only keys on Intel Macs). It has no L3 key, so level 3 keeps
        # GD's 32 MiB fallback there.
        # The replacements are C++ code, which contains semicolons, so they can't
        # be CMake list elements.
        macro(cache_patch anchor replacement)
            string(FIND "${cache_benchmark_text}" "${anchor}" anchor_position)
            if(anchor_position EQUAL -1)
                message(FATAL_ERROR "GD's gd_benchmark.cpp changed; update the macOS cache-size patch")
            endif()
            string(REPLACE "${anchor}" "${replacement}" cache_benchmark_text "${cache_benchmark_text}")
        endmacro()
        cache_patch("_GD_BEGIN" [=[
#if defined(__APPLE__)
#  include <sys/sysctl.h>   // gd-rs temporary patch
#endif

_GD_BEGIN]=])
        cache_patch("#elif defined(__linux__) && defined(_SC_LEVEL1_DCACHE_SIZE)" [=[
#elif defined(__APPLE__)   // gd-rs temporary patch
   auto sysctl_ = [](const char* pbszName) -> std::size_t {
      std::uint64_t uValue = 0;
      std::size_t uLength = sizeof(uValue);
      return sysctlbyname(pbszName, &uValue, &uLength, nullptr, 0) == 0 ? static_cast<std::size_t>(uValue) : 0;
   };
   if( iLevel == 1 ) uSize = sysctl_("hw.perflevel0.l1dcachesize");
   else if( iLevel == 2 ) uSize = sysctl_("hw.perflevel0.l2cachesize");
   if( uSize == 0 && iLevel == 1 ) uSize = sysctl_("hw.l1dcachesize");
   else if( uSize == 0 && iLevel == 2 ) uSize = sysctl_("hw.l2cachesize");
   else if( uSize == 0 && iLevel == 3 ) uSize = sysctl_("hw.l3cachesize");
#elif defined(__linux__) && defined(_SC_LEVEL1_DCACHE_SIZE)]=])
        set(cache_benchmark_source "${cache_upstream}/gd_benchmark_compat.cpp")
        file(WRITE "${cache_benchmark_source}" "${cache_benchmark_text}")
    endif()
    add_executable(cache_temperature_benchmark cache_temperature_benchmark.cpp
        "${cache_benchmark_source}")
    # Upstream includes <print>; the benchmark itself needs only C++20.
    target_compile_features(cache_temperature_benchmark PRIVATE cxx_std_23)
    target_include_directories(cache_temperature_benchmark PRIVATE
        "${cache_upstream}" "${CMAKE_CURRENT_LIST_DIR}/../../cpp-reference")
    target_link_libraries(cache_temperature_benchmark PRIVATE gd::core)
    add_executable(cache_workflows_benchmark cache_workflows_benchmark.cpp
        "${cache_benchmark_source}")
    target_compile_features(cache_workflows_benchmark PRIVATE cxx_std_23)
    target_include_directories(cache_workflows_benchmark PRIVATE
        "${cache_upstream}" "${CMAKE_CURRENT_LIST_DIR}/../../cpp-reference")
    target_link_libraries(cache_workflows_benchmark PRIVATE gd::core)
    add_executable(cache_workflow_launcher cache_workflow_launcher.cpp)
    target_compile_features(cache_workflow_launcher PRIVATE cxx_std_20)
    add_executable(gd_cache_flush_verify
        "${CMAKE_CURRENT_LIST_DIR}/../../cpp-reference/gd_cache_flush_verify.cpp"
        "${cache_benchmark_source}")
    target_compile_features(gd_cache_flush_verify PRIVATE cxx_std_23)
    target_include_directories(gd_cache_flush_verify PRIVATE
        "${cache_upstream}" "${CMAKE_CURRENT_LIST_DIR}/../../cpp-reference")
    target_link_libraries(gd_cache_flush_verify PRIVATE gd::core)
    add_test(NAME gd_cache_flush_verify COMMAND gd_cache_flush_verify --verify)
endif()
