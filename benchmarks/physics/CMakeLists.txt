cmake_minimum_required(VERSION 3.20)
project(LumaPhysicsTrial LANGUAGES CXX)
set(CMAKE_ARCHIVE_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/lib")
set(DOUBLE_PRECISION ON CACHE BOOL "")
set(CROSS_PLATFORM_DETERMINISTIC ON CACHE BOOL "")
foreach(opt GENERATE_DEBUG_SYMBOLS INTERPROCEDURAL_OPTIMIZATION
        DEBUG_RENDERER_IN_DEBUG_AND_RELEASE PROFILER_IN_DEBUG_AND_RELEASE
        ENABLE_OBJECT_STREAM ENABLE_INSTALL ENABLE_ALL_WARNINGS
        JPH_USE_MTL JPH_USE_DX12 JPH_USE_VK JPH_USE_CPU_COMPUTE)
    set(${opt} OFF CACHE BOOL "")
endforeach()
add_subdirectory("${JOLT_SOURCE}/Build" jolt EXCLUDE_FROM_ALL)
add_library(trial STATIC jolt.cpp)
target_compile_features(trial PRIVATE cxx_std_17)
target_link_libraries(trial PRIVATE Jolt)
target_compile_options(trial PRIVATE -fno-rtti -fno-exceptions -ffp-contract=off)
