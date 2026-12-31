# SPDX-License-Identifier: LGPL-2.1-or-later

find_program(
    CARGO_EXECUTABLE
    cargo
    REQUIRED
)
include(../cmake/OpenNURBS.cmake)


# ============================================================
# Rust
# ============================================================

set(
    LAMYNUS_RUST_DIR
    "${CMAKE_CURRENT_SOURCE_DIR}/../rust"
)

set(
    LAMYNUS_RUST_TARGET_DIR
    "${CMAKE_CURRENT_BINARY_DIR}/rust-target"
    CACHE PATH "Rust archive cache for this standalone plugin checkout"
)


if(WIN32)

    set(
        LAMYNUS_RUST_LIB
        "${LAMYNUS_RUST_TARGET_DIR}/release/lamynus_rust.lib"
    )

else()

    set(
        LAMYNUS_RUST_LIB
        "${LAMYNUS_RUST_TARGET_DIR}/release/liblamynus_rust.a"
    )

endif()


file(
    GLOB_RECURSE
    LAMYNUS_RUST_SOURCES
    CONFIGURE_DEPENDS
    "${LAMYNUS_RUST_DIR}/src/*.rs"
)


add_custom_command(

    OUTPUT
        "${LAMYNUS_RUST_LIB}"

    COMMAND
        ${CMAKE_COMMAND}
        -E
        env
        "CARGO_TARGET_DIR=${LAMYNUS_RUST_TARGET_DIR}"
        ${CARGO_EXECUTABLE}
        build
        --locked
        --release
        --manifest-path
        "${LAMYNUS_RUST_DIR}/Cargo.toml"

    DEPENDS
        "${LAMYNUS_RUST_DIR}/Cargo.toml"
        "${LAMYNUS_RUST_DIR}/Cargo.lock"
        "${CMAKE_CURRENT_SOURCE_DIR}/../Resources/menu/layout.json"
        "${CMAKE_CURRENT_SOURCE_DIR}/../Resources/menu/CommandNames.txt"
        ${LAMYNUS_RUST_SOURCES}

    WORKING_DIRECTORY
        "${LAMYNUS_RUST_DIR}"

    COMMENT
        "Building Lamynus Rust core"

    VERBATIM
)


add_custom_target(
    LamynusRust
    DEPENDS
        "${LAMYNUS_RUST_LIB}"
)


add_library(
    LamynusRustLib
    STATIC
    IMPORTED
    GLOBAL
)



set_target_properties(
    LamynusRustLib
    PROPERTIES

    IMPORTED_LOCATION
        "${LAMYNUS_RUST_LIB}"
)


add_dependencies(
    LamynusRustLib
    LamynusRust
)

# The native import adapter calls the Rust worker-count policy. Propagate it to
# the import helper and standalone consumers as well as the GUI module.
target_link_libraries(LamynusThreeDm PUBLIC LamynusRustLib)
if(WIN32)
    target_link_libraries(LamynusThreeDm PUBLIC ws2_32 userenv ntdll bcrypt ole32 user32)
endif()



# ============================================================
# FreeCAD GUI module
# ============================================================

set(
    LamynusGui_SRCS
    GumballGeometry.cpp
    GumballGeometry.h
    GumballFrameObjects.cpp
    GumballFrameObjects.h
    GumballParametric.cpp
    GumballParametric.h
    GumballAssociativeScale.cpp
    GumballAssociativeScale.h
    GumballMeshComponents.cpp
    GumballMeshComponents.h
    GumballFrame.cpp
    GumballFrame.h
    GumballRust.h
    GumballController.cpp
    GumballController.h
    GumballOverlay.cpp
    GumballOverlay.h
    CoreUnits.cpp
    CoreUnits.h
    CoreObjects.cpp
    CoreObjects.h
    CoreGeometryContract.cpp
    CoreGeometryContract.h
    CageCapability.cpp
    CageCapability.h
    CoreTopologySnapshot.cpp
    CoreTopologySnapshot.h
    CoreShapeValidation.cpp
    CoreShapeValidation.h
    CorePreparedCad.cpp
    CorePreparedSnapshot.cpp
    CoreSurfaceResult.cpp
    CoreSolidResult.cpp
    CoreCurveNativeInput.cpp
    CoreCurveNativeInput.h
    CoreCurvePublication.cpp
    CoreCurvePublication.h
    CoreEditResult.cpp
    CoreBuilderTransform.cpp
    CoreBuilderTransform.h
    CorePreparedCad.h
    CoreEdgeSnapshot.cpp
    CoreEdgeSnapshot.h
    CoreSupportSnapshot.cpp
    CoreSupportSnapshot.h
    CoreSourceAttributes.cpp
    CoreSourceAttributes.h
    CoreDefinitionSnapshot.cpp
    CoreDefinitionSnapshot.h
    CoreDiscreteSnapshot.cpp
    CoreDiscreteSnapshot.h
    NativeFitPoints.cpp
    NativeFitPoints.h
    CoreTolerance.cpp
    CoreTolerance.h
    CoreCoordinates.cpp
    CoreCoordinates.h
    CoreSourceAttributes.cpp
    CoreSourceAttributes.h
    CoreDiscreteSnapshot.cpp
    CoreDiscreteSnapshot.h
    CoreCPlanes.cpp
    CoreCPlanes.h

    LayerClipboard.cpp
    LayerClipboard.h
    LayerClipboardPython.cpp
    LayerDocumentAdapter.cpp
    LayerCollectionAdapter.cpp
    LayerCollectionAdapter.h
    LayerCollectionAbi.h
    LayerSourceArchiveAdapter.cpp
    LayerSourceArchiveAdapter.h
    LayerSourcePayloadAbi.h
    LayerDocumentAdapter.h
    LayerDocumentPython.cpp
    LayerController.cpp
    LayerController.h
    Phase3Inputs.cpp
    ModelingCurveEditor.cpp
    ModelingCurveEditor.h
    ModelingCurveEditorDialog.cpp
    ModelingCurveEditorDialog.h
    CurveBasisTransfer.h
    Phase2Rust.h
    SnapObjectInfo.cpp
    SnapObjectInfo.h
    SnapQueryIndex.cpp
    SnapQueryIndex.h
    AppLamynusGui.cpp
    ThreeDmPython.cpp
    ThreeDmModeling.h
    ThreeDmHatchDialog.cpp
    ThreeDmHatchDialog.h
    ThreeDmMerge.cpp
    ThreeDmMerge.h
    CadPresentation.cpp
    CadPresentation.h
    CoreThreeDm.cpp
    CoreThreeDm.h

    Workbench.cpp
    Workbench.h

    Command.cpp
    CurveController.cpp
    CurveController.h
    CurveCircle.cpp
    CurveCircle.h
    CurveEllipse.cpp
    CurveEllipse.h
    CircleHistory.cpp
    CircleHistory.h
    CircleHistoryAdapter.cpp
    CircleHistoryAdapter.h
    CircleTangent.cpp
    CircleTangent.h
    CoreLayers.cpp
    CoreLayers.h
    SurfaceController.cpp
    EditController.cpp
    EditController.h
    EditGeometry.cpp
    EditCurveOptions.cpp
    EditMesh.cpp
    EditSpecialTypes.cpp
    EditSpecialTypes.h
    ExplodedText.cpp
    ExplodedText.h
    HistoryController.cpp
    HistoryController.h
    CageController.cpp
    CageController.h
    HistoryFeature.cpp
    HistoryFeature.h
    CurveParameterPoint.cpp
    CurveParameterPoint.h
    BuilderHistory.cpp
    BuilderHistory.h
    CageFeature.cpp
    CageFeature.h
    CageGeometry.cpp
    CageGeometry.h
    CageRust.h
    RetainedArchive.cpp
    RetainedArchive.h
    EditGeometry.h
    SurfaceController.h
    SolidController.cpp
    SolidController.h
    SolidReferences.cpp
    SolidReferences.h
    SurfaceGeometry.cpp
    SurfaceGeometry.h
    SurfaceLoft.cpp
    SurfaceLoft.h
    SurfaceSeams.cpp
    SurfaceSeams.h
    SurfaceRefit.cpp
    SurfaceRefit.h
    SurfaceConstraints.cpp
    SurfaceConstraints.h
    SurfaceHistory.cpp
    SurfaceHistory.h
    NativeSurfaceHistoryRequest.h
    CurveGeometry.cpp
    CurveGeometry.h
    CoreRebuild.cpp
    CoreRebuild.h
    CommandConsole.cpp
    CommandConsole.h
    CommandOptions.cpp
    CommandOptions.h
    CoreWorkspace.cpp
    CoreWorkspace.h
    CoreViewControls.cpp
    CoreViewControls.h
    CoreNotes.cpp
    CoreNotes.h
    CorePictureFrame.cpp
    CorePictureFrame.h
    CoreDistance.cpp
    CoreDistance.h
    CoreSnapGeometry.cpp
    CoreSnapGeometry.h
    CoreSnaps.cpp
    CoreSnaps.h
    CoreKeyboard.cpp
    CoreKeyboard.h
    CoreMouse.cpp
    CoreMouse.h
    CameraState.h

    RustBridge.h
    NativeCommands.h
    MatrixSidebar.h
    MatrixSidebar.cpp
)


add_library(
    LamynusGui
    SHARED

    ${LamynusGui_SRCS}
)


add_dependencies(
    LamynusGui
    LamynusRust
)

if(WIN32)
    target_compile_definitions(LamynusGui PRIVATE NOMINMAX)
endif()


target_include_directories(
    LamynusGui

    PRIVATE

    ${CMAKE_BINARY_DIR}

    ${CMAKE_SOURCE_DIR}/src

    ${CMAKE_BINARY_DIR}/src

    ${CMAKE_CURRENT_BINARY_DIR}
    ${OpenCASCADE_INCLUDE_DIR}
)


target_link_libraries(
    LamynusGui

    PRIVATE

    FreeCADGui
    LamynusThreeDm
    libfastsignals

    LamynusRustLib
    Qt6::Widgets
    TKOffset
)
if(TARGET Part)
    target_link_libraries(LamynusGui PRIVATE Part)
else()
    find_library(LAMYNUS_PART_LIBRARY NAMES Part
        HINTS "${FREECAD_SDK_BUILD}/src/Mod/Part/App" REQUIRED)
    target_link_libraries(LamynusGui PRIVATE "${LAMYNUS_PART_LIBRARY}")
endif()

if(TARGET Points)
    target_link_libraries(LamynusGui PRIVATE Points)
else()
    find_library(LAMYNUS_POINTS_LIBRARY NAMES Points
        HINTS "${FREECAD_SDK_BUILD}/src/Mod/Points/App" REQUIRED)
    target_link_libraries(LamynusGui PRIVATE "${LAMYNUS_POINTS_LIBRARY}")
endif()
if(MSVC)
    target_link_options(LamynusGui PRIVATE "/DELAYLOAD:Points.pyd")
    target_link_libraries(LamynusGui PRIVATE delayimp)
endif()
if(TARGET Mesh)
    target_link_libraries(LamynusGui PRIVATE Mesh)
else()
    find_library(LAMYNUS_MESH_LIBRARY NAMES Mesh
        HINTS "${FREECAD_SDK_BUILD}/src/Mod/Mesh/App" REQUIRED)
    target_link_libraries(LamynusGui PRIVATE "${LAMYNUS_MESH_LIBRARY}")
endif()
if(MSVC)
    target_link_options(LamynusGui PRIVATE "/DELAYLOAD:Mesh.pyd")
endif()
if(WIN32)
    target_link_libraries(LamynusGui PRIVATE ws2_32 userenv ntdll bcrypt ole32 user32)
endif()
# Mesh exports its STL storage readers on MSVC. Reuse the matching SDK module;
# delay loading keeps the plugin usable before any Mesh module is selected.
if(TARGET Mesh)
    target_link_libraries(LamynusGui PRIVATE Mesh)
else()
    find_library(LAMYNUS_MESH_LIBRARY NAMES Mesh
        HINTS "${FREECAD_SDK_BUILD}/src/Mod/Mesh/App" REQUIRED)
    target_link_libraries(LamynusGui PRIVATE "${LAMYNUS_MESH_LIBRARY}")
endif()
if(MSVC)
    target_link_options(LamynusGui PRIVATE "/DELAYLOAD:Mesh.pyd")
    target_link_libraries(LamynusGui PRIVATE delayimp)
endif()
target_compile_features(LamynusGui PRIVATE cxx_std_23)
foreach(lamynus_occ_lib TKGeomAlgo TKGeomBase TKG2d TKG3d TKMath TKernel)
    find_library(LAMYNUS_${lamynus_occ_lib}_LIBRARY NAMES ${lamynus_occ_lib}
        HINTS "${FREECAD_DEPENDENCY_PREFIX}/lib" "${OpenCASCADE_LIBRARY_DIR}" ${OpenCASCADE_LIBRARY_DIRS} REQUIRED)
    target_link_libraries(LamynusGui PRIVATE "${LAMYNUS_${lamynus_occ_lib}_LIBRARY}")
endforeach()
if(MSVC)
    target_compile_options(LamynusGui PRIVATE /utf-8 /FIFCGlobal.h /FIFCConfig.h /FIHostCompatibility.h)
    # Rust static archives and the native adapters are linked together. A full
    # link avoids retaining obsolete type records in the incremental PDB.
    target_link_options(LamynusGui PRIVATE /INCREMENTAL:NO)
else()
    target_compile_options(LamynusGui PRIVATE -include HostCompatibility.h)
endif()
target_include_directories(LamynusGui PRIVATE "${CMAKE_CURRENT_SOURCE_DIR}/../compat")
if(LAMYNUS_STOCK_HOST)
    target_compile_definitions(LamynusGui PRIVATE LAMYNUS_STOCK_FREECAD=1)
endif()


if(MSVC)

    target_compile_options(
        LamynusGui
        PRIVATE

        /wd4251
        /wd4273
    )

endif()


SET_BIN_DIR(
    LamynusGui
)

add_executable(LamynusThreeDmImportWorker ThreeDmImportWorker.cpp)
target_link_libraries(LamynusThreeDmImportWorker PRIVATE LamynusThreeDm)
SET_BIN_DIR(LamynusThreeDmImportWorker)
set_target_properties(LamynusThreeDmImportWorker PROPERTIES DEBUG_OUTPUT_NAME LamynusThreeDmImportWorker)
add_dependencies(LamynusGui LamynusThreeDmImportWorker)
install(TARGETS LamynusThreeDmImportWorker RUNTIME DESTINATION bin)
# Optional isolated native output for validation while an SDK instance is open.
set(LAMYNUS_RUNTIME_OUTPUT_DIR "" CACHE PATH "Isolated LamynusGui runtime output directory")
if(LAMYNUS_RUNTIME_OUTPUT_DIR)
    set_target_properties(LamynusGui PROPERTIES RUNTIME_OUTPUT_DIRECTORY "${LAMYNUS_RUNTIME_OUTPUT_DIR}")
    set_target_properties(LamynusThreeDmImportWorker PROPERTIES RUNTIME_OUTPUT_DIRECTORY "${LAMYNUS_RUNTIME_OUTPUT_DIR}")
endif()


SET_PYTHON_PREFIX_SUFFIX(
    LamynusGui
)


install(
    TARGETS
        LamynusGui

    DESTINATION
        ${CMAKE_INSTALL_LIBDIR}
)

# Exchange worker shares the one Rust layer and geometry policy core.
target_link_libraries(LamynusThreeDm PUBLIC LamynusRustLib)
if(WIN32)
    target_link_libraries(LamynusThreeDm PUBLIC ws2_32 userenv ntdll bcrypt)
endif()
