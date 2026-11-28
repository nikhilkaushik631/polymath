# Target-scoped CMake setup for Pocket's statically linked SentencePiece parser.
# The shared C++ runtime is copied from this same NDK into the APK.
if(NOT DEFINED ENV{ANDROID_NDK_HOME})
  message(FATAL_ERROR "ANDROID_NDK_HOME must identify the pinned Android NDK")
endif()
set(ANDROID_ABI arm64-v8a CACHE STRING "" FORCE)
set(ANDROID_PLATFORM android-26 CACHE STRING "" FORCE)
set(ANDROID_STL c++_shared CACHE STRING "" FORCE)
set(SPM_ENABLE_SHARED OFF CACHE BOOL "" FORCE)
set(SPM_BUILD_TEST OFF CACHE BOOL "" FORCE)
set(SPM_ENABLE_TCMALLOC OFF CACHE BOOL "" FORCE)
include("$ENV{ANDROID_NDK_HOME}/build/cmake/android.toolchain.cmake")
# SentencePiece's bundled protobuf calls Android logging, including in the
# helper executables built by its upstream install target.
set(CMAKE_CXX_STANDARD_LIBRARIES "-latomic -lm -llog" CACHE STRING "" FORCE)
