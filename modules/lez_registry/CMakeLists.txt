# Minimal Rust Logos Module CMakeLists.txt
# The module lives entirely in the Rust crate under rust-lib/. The builder
# compiles it to a staticlib and links it into the plugin along with the
# generated Qt glue, so there are no C++ SOURCES to list here.

cmake_minimum_required(VERSION 3.14)
project(LezRegistryPlugin LANGUAGES CXX)

# Include the Logos Module CMake helper.
# For nix builds, this is provided via LOGOS_MODULE_BUILDER_ROOT.
if(DEFINED ENV{LOGOS_MODULE_BUILDER_ROOT})
    include($ENV{LOGOS_MODULE_BUILDER_ROOT}/cmake/LogosModule.cmake)
elseif(EXISTS "${CMAKE_CURRENT_SOURCE_DIR}/cmake/LogosModule.cmake")
    include(cmake/LogosModule.cmake)
else()
    message(FATAL_ERROR "LogosModule.cmake not found")
endif()

# Derive the module name from metadata.json — single source of truth.
file(READ "${CMAKE_CURRENT_SOURCE_DIR}/metadata.json" METADATA_JSON)
string(JSON MODULE_NAME GET ${METADATA_JSON} name)

# The LEZ wallet crate pulls in pcsc-sys (keycard support). A Rust staticlib drops the link flag of
# pcsc-sys, and the macOS link allows undefined symbols, so name the PCSC framework here.
# Linux links pcsclite (metadata.json adds it to the Linux build through nix.platforms).
# LEZ v0.4.1 also pulls in system-configuration (libp2p network watcher), same reason: name its framework.
set(PCSC_LIBS "")
if(APPLE)
    set(PCSC_LIBS "-Wl,-framework,PCSC" "-Wl,-framework,SystemConfiguration")
elseif(UNIX)
    set(PCSC_LIBS pcsclite)
endif()

logos_module(NAME ${MODULE_NAME} LINK_LIBRARIES ${PCSC_LIBS})
