# The public 9.x CMake project lists a Rhino SDK debugger visualizer on
# its library target. OM9 only links the static library. Keep configure
# independent of the private SDK without modifying the pinned checkout.
set(OPENNURBS_BUILD_STATIC ON CACHE BOOL "Static SDK for OM9" FORCE)
add_subdirectory("${OM9_OPENNURBS_SOURCE}" opennurbs EXCLUDE_FROM_ALL)
set_target_properties(OpenNURBS PROPERTIES OUTPUT_NAME opennurbsStatic)
add_library(opennurbsStatic ALIAS OpenNURBS)
if(MSVC AND TARGET OpenNURBS)
    get_target_property(om9_shared_sources OpenNURBS SOURCES)
    list(FILTER om9_shared_sources EXCLUDE REGEX "/opennurbs[.]natvis$")
    set_property(TARGET OpenNURBS PROPERTY SOURCES "${om9_shared_sources}")
    target_compile_options(OpenNURBS PRIVATE /MP2)
    target_compile_options(OpenNURBS INTERFACE /UWIN32)
endif()
