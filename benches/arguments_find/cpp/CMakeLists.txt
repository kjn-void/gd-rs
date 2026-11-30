cmake_minimum_required(VERSION 3.24)
project(arguments_find LANGUAGES C CXX)
set(CMAKE_CXX_EXTENSIONS OFF)
if(NOT CMAKE_BUILD_TYPE)
    set(CMAKE_BUILD_TYPE Release CACHE STRING "Build configuration" FORCE)
endif()
get_filename_component(GD_SOURCE_DIR_DEFAULT "../../../external/gd" ABSOLUTE BASE_DIR "${CMAKE_CURRENT_LIST_DIR}")
set(GD_SOURCE_DIR "${GD_SOURCE_DIR_DEFAULT}" CACHE PATH "GD source checkout")
include("${CMAKE_CURRENT_LIST_DIR}/../../cpp-reference/cmake/GdCore.cmake")
include(CheckIncludeFileCXX)
set(saved_required_flags "${CMAKE_REQUIRED_FLAGS}")
set(CMAKE_REQUIRED_FLAGS "${CMAKE_REQUIRED_FLAGS} -std=c++23")
check_include_file_cxx(print GD_ARGUMENTS_FIND_HAS_PRINT_HEADER)
set(CMAKE_REQUIRED_FLAGS "${saved_required_flags}")
set(benchmark_source "${GD_SOURCE_DIR}/source/gd_benchmark.cpp")
if(APPLE OR NOT GD_ARGUMENTS_FIND_HAS_PRINT_HEADER)
    # Adapt generated copies only. GCC 13 lacks an unused <print> include;
    # Darwin size_t is ambiguous in GD's reporting helpers. Neither adaptation
    # changes the timing or lookup implementation.
    set(benchmark_compat "${CMAKE_CURRENT_BINARY_DIR}/gd-benchmark-compat")
    file(MAKE_DIRECTORY "${benchmark_compat}")
    file(READ "${GD_SOURCE_DIR}/source/gd_benchmark.h" benchmark_header)
    if(NOT GD_ARGUMENTS_FIND_HAS_PRINT_HEADER)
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
add_executable(arguments_find "../../cpp-reference/arguments_find_benchmark.cpp" "${benchmark_source}")
target_compile_features(arguments_find PRIVATE cxx_std_23)
target_link_libraries(arguments_find PRIVATE gd::core)
if(DEFINED benchmark_compat)
    target_include_directories(arguments_find BEFORE PRIVATE "${benchmark_compat}")
endif()

# The original forum TEST_CASE is opt-in, keeping Catch2 out of timing builds.
option(ARGUMENTS_FIND_FORUM_TEST "Build the original Catch2 arguments-find test" OFF)
if(ARGUMENTS_FIND_FORUM_TEST)
    set(CATCH_BUILD_TESTING OFF CACHE BOOL "" FORCE)
    set(CATCH_BUILD_EXAMPLES OFF CACHE BOOL "" FORCE)
    FetchContent_Declare(arguments_find_catch2
        URL https://codeload.github.com/catchorg/Catch2/tar.gz/2b60af89e23d28eefc081bc930831ee9d45ea58b
        URL_HASH SHA256=553e6c94498c42edaecc9c8459f1a320a7e4cf49155635cf7123212bb9f09cf2
        DOWNLOAD_EXTRACT_TIMESTAMP FALSE
    ) # Catch2 v3.8.1
    FetchContent_MakeAvailable(arguments_find_catch2)
    add_executable(gd_arguments_find_forum_test
        "../../cpp-reference/arguments_find_forum_test.cpp" "${benchmark_source}")
    target_compile_features(gd_arguments_find_forum_test PRIVATE cxx_std_23)
    target_link_libraries(gd_arguments_find_forum_test PRIVATE gd::core Catch2::Catch2WithMain)
    if(DEFINED benchmark_compat)
        target_include_directories(gd_arguments_find_forum_test BEFORE PRIVATE "${benchmark_compat}")
    endif()
    if(APPLE)
        find_program(ARGUMENTS_FIND_DSYMUTIL dsymutil REQUIRED)
        add_custom_command(TARGET gd_arguments_find_forum_test POST_BUILD
            COMMAND "${ARGUMENTS_FIND_DSYMUTIL}" "$<TARGET_FILE:gd_arguments_find_forum_test>"
            COMMENT "Generating GD forum-test debug symbols"
            VERBATIM)
    endif()
    enable_testing()
    add_test(NAME gd_arguments_find_forum_test
        COMMAND gd_arguments_find_forum_test "\\[benchmark\\] arguments find")
endif()
