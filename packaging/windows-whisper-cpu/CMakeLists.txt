cmake_minimum_required(VERSION 3.20)
project(PolymathWhisperCpuProbe LANGUAGES C)

if(NOT MSVC OR NOT CMAKE_SIZEOF_VOID_P EQUAL 8)
    message(FATAL_ERROR "Build the Whisper CPU probe with x64 MSVC")
endif()

add_executable(whisper-cpu-probe ../windows-whisper-cpu.c)
target_compile_options(whisper-cpu-probe PRIVATE /arch:SSE2)
set_property(TARGET whisper-cpu-probe PROPERTY MSVC_RUNTIME_LIBRARY MultiThreaded)
