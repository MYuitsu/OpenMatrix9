# SPDX-License-Identifier: LGPL-2.1-or-later
cmake_minimum_required(VERSION 3.24)
if(CMAKE_SOURCE_DIR STREQUAL CMAKE_CURRENT_SOURCE_DIR)
    project(LamynusNative LANGUAGES CXX)
    include(cmake/StandaloneSDK.cmake)
endif()

if(BUILD_GUI)
    add_subdirectory(Gui)
endif()

set(Lamynus_Scripts
    Init.py
    ThreeDm.py
    ThreeDmModeling.py
    ThreeDmClipboard.py
    ThreeDmArchiveState.py
    ThreeDmStorage.py
    ThreeDmTextDot.py
    ThreeDmPointCloud.py
    ThreeDmHatch.py
    ThreeDmNativeFields.py
    ThreeDmMigration.py
    ThreeDmUpgrade.py
)

if(BUILD_GUI)
    list(APPEND Lamynus_Scripts
        InitGui.py
    )
endif()

add_custom_target(
    LamynusScripts ALL
    SOURCES
        ${Lamynus_Scripts}
)

fc_target_copy_resource(
    LamynusScripts
    ${CMAKE_CURRENT_SOURCE_DIR}
    ${CMAKE_BINARY_DIR}/Mod/Lamynus
    ${Lamynus_Scripts}
)
file(GLOB_RECURSE Lamynus_Resources CONFIGURE_DEPENDS RELATIVE "${CMAKE_CURRENT_SOURCE_DIR}" "${CMAKE_CURRENT_SOURCE_DIR}/Resources/*")
fc_target_copy_resource(LamynusScripts "${CMAKE_CURRENT_SOURCE_DIR}" "${CMAKE_BINARY_DIR}/Mod/Lamynus" ${Lamynus_Resources})

# Khi chỉ build LamynusGui thì vẫn copy InitGui.py
if(BUILD_GUI)
    add_dependencies(
        LamynusGui
        LamynusScripts
    )
endif()

install(
    FILES
        ${Lamynus_Scripts}
    DESTINATION
        Mod/Lamynus
)
install(DIRECTORY Resources DESTINATION Mod/Lamynus)
