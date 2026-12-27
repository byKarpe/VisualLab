cmake_minimum_required(VERSION 3.22.1)
project("ndi_bridge")

add_library(ndi SHARED IMPORTED)
set_target_properties(ndi PROPERTIES IMPORTED_LOCATION
    ${CMAKE_SOURCE_DIR}/../jniLibs/${ANDROID_ABI}/libndi.so)

add_library(ndi_bridge SHARED ndi_bridge.cpp)
target_include_directories(ndi_bridge PRIVATE ${CMAKE_SOURCE_DIR}/include ${CMAKE_SOURCE_DIR}/Include)
target_link_libraries(ndi_bridge PRIVATE ndi log)
