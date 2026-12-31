include(FetchContent)
enable_language(C)
FetchContent_Declare(lamynus_opennurbs
    GIT_REPOSITORY https://github.com/mcneel/opennurbs.git
    GIT_TAG eb92af3ba1806b0a34a99aba0d3bda83e3d46083
    SOURCE_SUBDIR lamynus-fetch-only
)
FetchContent_MakeAvailable(lamynus_opennurbs)
if(NOT TARGET opennurbsStatic)
    add_subdirectory("${lamynus_opennurbs_SOURCE_DIR}" "${lamynus_opennurbs_BINARY_DIR}" EXCLUDE_FROM_ALL)
endif()
# The bundled zlib has prefixed symbols and belongs to openNURBS. Its public
# include path otherwise shadows the host zlib used by FreeCAD/zipios++.
# Keep the library's own include directories and transitive static linkage.
set_property(TARGET zlib PROPERTY INTERFACE_INCLUDE_DIRECTORIES "")
set_target_properties(opennurbsStatic PROPERTIES MSVC_RUNTIME_LIBRARY "MultiThreaded$<$<CONFIG:Debug>:Debug>DLL")
include(${CMAKE_CURRENT_LIST_DIR}/PolyEdgeArchive.cmake)
lamynus_repair_polyedge_read(opennurbsStatic "${lamynus_opennurbs_SOURCE_DIR}")
include(${CMAKE_CURRENT_LIST_DIR}/CurveOnSurfaceArchive.cmake)
lamynus_repair_curve_on_surface_read(opennurbsStatic "${lamynus_opennurbs_SOURCE_DIR}" "3cf041dd2b9ad4c4e97cfc132c3640b9a41c5a7f85a1c30352d2a7c3c7128d76")
include(${CMAKE_CURRENT_LIST_DIR}/RdkDocumentArchive.cmake)
lamynus_repair_rdk_document_write(opennurbsStatic "${lamynus_opennurbs_SOURCE_DIR}")
find_package(OpenCASCADE REQUIRED COMPONENTS FoundationClasses ModelingData ModelingAlgorithms)
find_package(Qt6 REQUIRED COMPONENTS Core)
add_library(LamynusThreeDm STATIC
    ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmModeling.cpp
    ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmThreadPool.cpp
    ${CMAKE_CURRENT_LIST_DIR}/../Gui/LayerExchangeAdapter.cpp
    ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmStaging.cpp
    ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmImportJobs.cpp
    ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmCurves.cpp
    ${CMAKE_CURRENT_LIST_DIR}/../Gui/CurveConversionContract.cpp
    ${CMAKE_CURRENT_LIST_DIR}/../Gui/PolycurveContract.cpp
    ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmSurfaces.cpp
    ${CMAKE_CURRENT_LIST_DIR}/../Gui/NurbsBasisAdapter.cpp
    ${CMAKE_CURRENT_LIST_DIR}/../Gui/NativeInputTree.cpp
    ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmMeshes.cpp
    ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmBrep.cpp
    ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmArchive.cpp
    ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmExplode.cpp
    ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmCage.cpp
    ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmInventory.cpp)
target_sources(LamynusThreeDm PRIVATE ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmTransforms.cpp ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmPointCloud.cpp ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmHatch.cpp)
target_sources(LamynusThreeDm PRIVATE ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmCurveOnSurface.cpp)
target_sources(LamynusThreeDm PRIVATE ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmCurveOnSurfaceSchema.cpp)
target_sources(LamynusThreeDm PRIVATE ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmNativeReferences.cpp)
target_sources(LamynusThreeDm PRIVATE ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmTrimMapping.cpp)
target_sources(LamynusThreeDm PRIVATE ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmClassRegistry.cpp)
target_sources(LamynusThreeDm PRIVATE ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmSolidShells.cpp)
target_sources(LamynusThreeDm PRIVATE ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmHatchLoops.cpp)
target_sources(LamynusThreeDm PRIVATE ${CMAKE_CURRENT_LIST_DIR}/../Gui/ThreeDmHatchLoopEdit.cpp)
target_include_directories(LamynusThreeDm PUBLIC ${CMAKE_CURRENT_LIST_DIR}/../Gui ${OpenCASCADE_INCLUDE_DIR})
target_link_libraries(LamynusThreeDm PUBLIC opennurbsStatic TKernel TKMath TKG2d TKG3d TKGeomBase TKBRep TKGeomAlgo TKTopAlgo TKPrim TKShHealing)
target_compile_features(LamynusThreeDm PUBLIC cxx_std_23)
target_link_libraries(LamynusThreeDm PUBLIC Qt6::Core)
if(MSVC)
    target_compile_options(LamynusThreeDm PRIVATE /utf-8 /bigobj)
    target_compile_definitions(LamynusThreeDm PUBLIC NOMINMAX)
    find_package(ZLIB REQUIRED)
    add_executable(LamynusThreeDmHeaderOrderTest EXCLUDE_FROM_ALL
        ${CMAKE_CURRENT_LIST_DIR}/../tests/native/three_dm_header_order.cpp)
    target_include_directories(LamynusThreeDmHeaderOrderTest PRIVATE ${CMAKE_CURRENT_LIST_DIR}/../compat)
    target_link_libraries(LamynusThreeDmHeaderOrderTest PRIVATE LamynusThreeDm ZLIB::ZLIB)
    set_target_properties(LamynusThreeDmHeaderOrderTest PROPERTIES RUNTIME_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}")
endif()

add_executable(LamynusThreeDmExplodeTest EXCLUDE_FROM_ALL ${CMAKE_CURRENT_LIST_DIR}/../tests/native/three_dm_explode.cpp)
target_link_libraries(LamynusThreeDmExplodeTest PRIVATE LamynusThreeDm)
add_executable(LamynusThreeDmCageTest EXCLUDE_FROM_ALL ${CMAKE_CURRENT_LIST_DIR}/../tests/native/three_dm_cage.cpp)
target_link_libraries(LamynusThreeDmCageTest PRIVATE LamynusThreeDm)
add_executable(LamynusCageGeometryTest EXCLUDE_FROM_ALL
    ${CMAKE_CURRENT_LIST_DIR}/../tests/native/cage_geometry.cpp
    ${CMAKE_CURRENT_LIST_DIR}/../Gui/CageGeometry.cpp)
target_include_directories(LamynusCageGeometryTest PRIVATE "${CMAKE_SOURCE_DIR}/../../src" "${CMAKE_BINARY_DIR}" "${FREECAD_SDK_BUILD}")
target_link_libraries(LamynusCageGeometryTest PRIVATE LamynusThreeDm FreeCADBase)
if(MSVC)
    target_compile_options(LamynusCageGeometryTest PRIVATE /utf-8 /FIFCGlobal.h /FIFCConfig.h)
endif()
