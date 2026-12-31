#include "Phase3RustBridge.h"
#include "LayerRustAbi.h"
#include "Phase2Rust.h"
#pragma once
#include "GumballRust.h"
#include <cstddef>
#include <cstdint>
extern "C" {
// Synchronous bounded caller-owned buffers; Rust retains no foreign pointer.
struct LamynusOptionValue {std::uint32_t kind,choice;double number;};
struct LamynusOptionItem {std::uint32_t start,length,enabled,selected;};
static_assert(sizeof(LamynusOptionValue)==16&&sizeof(LamynusOptionItem)==16);
std::uint64_t lamynus_options_open(unsigned,double);
std::uint64_t lamynus_options_begin(const unsigned char*,std::size_t,double);
bool lamynus_options_define(std::uint64_t,const unsigned char*,std::size_t,unsigned,double,double,bool,const unsigned char*,std::size_t,const unsigned char*,std::size_t,unsigned);
bool lamynus_options_initial(std::uint64_t,const unsigned char*,std::size_t,unsigned,double,const unsigned char*,std::size_t);
bool lamynus_options_choice(std::uint64_t,const unsigned char*,std::size_t,const unsigned char*,std::size_t,const unsigned char*,std::size_t,bool,const unsigned char*,std::size_t);
bool lamynus_options_alias(std::uint64_t,const unsigned char*,std::size_t,const unsigned char*,std::size_t);
bool lamynus_options_greater(std::uint64_t,const unsigned char*,std::size_t,const unsigned char*,std::size_t,const unsigned char*,std::size_t);
bool lamynus_options_seal(std::uint64_t);
void lamynus_options_close(std::uint64_t);
unsigned lamynus_options_event(std::uint64_t,unsigned,const unsigned char*,std::size_t,double,std::uint64_t*);
bool lamynus_options_accept(std::uint64_t,std::uint64_t,bool);
std::size_t lamynus_options_snapshot(std::uint64_t,unsigned char*,std::size_t);
std::size_t lamynus_options_item_count(std::uint64_t);
std::uint64_t lamynus_options_revision(std::uint64_t);
std::size_t lamynus_options_change_count(std::uint64_t,std::uint64_t);
std::size_t lamynus_options_choice_name(std::uint64_t,const unsigned char*,std::size_t,std::size_t,unsigned char*,std::size_t);
std::size_t lamynus_options_change_text(std::uint64_t,std::uint64_t,std::size_t,unsigned char*,std::size_t);
bool lamynus_options_item(std::uint64_t,std::size_t,LamynusOptionItem*);
std::size_t lamynus_options_item_text(std::uint64_t,std::size_t,unsigned,unsigned char*,std::size_t);
std::size_t lamynus_options_message(std::uint64_t,unsigned,unsigned char*,std::size_t);
bool lamynus_options_value(std::uint64_t,const unsigned char*,std::size_t,std::uint64_t,LamynusOptionValue*);
bool lamynus_options_gate(std::uint64_t,const unsigned char*,std::size_t,bool,const unsigned char*,std::size_t);
bool lamynus_options_visible(std::uint64_t,const unsigned char*,std::size_t);
std::uint64_t lamynus_options_open_named(unsigned,double,const unsigned char*,std::size_t);
bool lamynus_options_sync_curve(std::uint64_t);
bool lamynus_options_sync_solid(std::uint64_t);
std::size_t lamynus_options_question_length(std::uint64_t);
std::size_t lamynus_options_invocation_line(const unsigned char*,std::size_t,unsigned char*,std::size_t);
bool lamynus_options_question(std::uint64_t,const unsigned char*,std::size_t);
bool lamynus_options_shown(std::uint64_t,const unsigned char*,std::size_t,bool);
unsigned lamynus_options_accept_curve(std::uint64_t,std::uint64_t);
}
extern "C" {
// Synchronous immutable UTF8 bytes; Rust retains no pointer. Status0 accepts
// bounded current-loop NURBS input, not native ownership or topology.
unsigned int lamynus_hatch_loop_input(const unsigned char* bytes,std::size_t length);
bool lamynus_curve_input_units(double);
// Synchronous caller-owned UTF8 bytes; query returns a nonzero session
// generation and copy requires that generation. No pointer retained.
struct LamynusCurveConstructionSummary {std::uint32_t status,reserved;std::size_t needed;std::uint64_t generation;};
LamynusCurveConstructionSummary lamynus_curve_construction_json(std::uint64_t,unsigned char*,std::size_t);
std::uint64_t lamynus_curve_generation();
std::uint64_t lamynus_curve_input_revision();
unsigned lamynus_curve_native_input_json(const unsigned char*,std::size_t);
static_assert(sizeof(LamynusCurveConstructionSummary)==24);
std::size_t lamynus_command_repeat_candidate();
bool lamynus_command_repeatable(std::size_t);
unsigned int lamynus_snap_effective_state();
void lamynus_snap_transient_clear();
void lamynus_snap_accept_point(bool);
unsigned int lamynus_snap_submit(const char*);
}
#include <cstddef>
extern "C" {
unsigned int lamynus_solid_kind(const char*);
bool lamynus_solid_start(const char*);
void lamynus_solid_cancel();
std::uint64_t lamynus_solid_generation();
// Caller-owned UTF8 bytes; query/copy is generation-bound and retains no pointer.
struct LamynusSolidConstructionSummary {std::uint32_t status,reserved;std::size_t needed;};
LamynusSolidConstructionSummary lamynus_solid_construction_json(std::uint64_t,unsigned char*,std::size_t);
std::size_t lamynus_prepared_result_limit();
struct LamynusSolidPublicationFrame { double expected[16],actual[16]; };
unsigned int lamynus_solid_publication_frame(LamynusSolidPublicationFrame);
unsigned int lamynus_solid_phase();
unsigned int lamynus_solid_reference_mode();
const char* lamynus_solid_mode_name();
unsigned int lamynus_solid_reference(double,double,double,double,double,double);
unsigned int lamynus_solid_resolve(double,double,double,double);
bool lamynus_solid_reference_frame(double*);
std::size_t lamynus_solid_constraints(double*);
double lamynus_solid_tangent_radius();
std::size_t lamynus_solid_point_count();
unsigned int lamynus_solid_fit_points(const double*,std::size_t);
bool lamynus_solid_pick_plane(double*);
unsigned int lamynus_solid_input(const char*);
unsigned int lamynus_solid_point(double,double,double,bool);
bool lamynus_solid_frame(const double*);
bool lamynus_solid_geometry(double*,bool,double,double,double,bool);
unsigned int lamynus_solid_wire_preview(double*,double*,double,double,double,bool);
bool lamynus_solid_height_drag(double*,const double*,const double*);
bool lamynus_solid_height_axis(double*);
std::size_t lamynus_solid_message(char*,std::size_t);
}
extern "C" {
unsigned lamynus_edit_kind(const char*);
bool lamynus_edit_set_option(unsigned,bool);
bool lamynus_edit_option(unsigned);
bool lamynus_edit_set_tolerance(double);
unsigned lamynus_history_command_kind(const char*);
unsigned lamynus_history_option(const char*);
int lamynus_history_parse_boolean(const char*);
bool lamynus_history_can_update(bool,bool);
bool lamynus_history_can_edit(bool,bool);
double lamynus_edit_tolerance();
bool lamynus_edit_start(const char*);
void lamynus_edit_cancel();
unsigned lamynus_edit_phase();
bool lamynus_edit_add(const char*);
bool lamynus_edit_finish();
void lamynus_edit_back();
bool lamynus_edit_undo();
bool lamynus_edit_cycle();
unsigned lamynus_edit_mode();
std::size_t lamynus_edit_count(unsigned);
bool lamynus_edit_delete_input(int);
}

extern "C"
{
bool lamynus_3dm_overlay_allowed(unsigned int capability,unsigned int action,bool knownReferences,bool isInstance);
std::ptrdiff_t lamynus_3dm_dependency_closure(std::size_t nodeCount,const std::size_t* offsets,const std::size_t* edges,std::size_t edgeCount,const std::size_t* selected,std::size_t selectedCount,std::size_t* output,std::size_t capacity);
std::ptrdiff_t lamynus_3dm_copy_budget(std::size_t bytes,std::size_t copies,std::size_t total);
unsigned int lamynus_surface_kind(const char*);
unsigned int lamynus_surface_sweep2_contact(std::size_t);
bool lamynus_surface_options_valid(unsigned int,unsigned int,bool);
bool lamynus_surface_transport(const double*,double*);
bool lamynus_surface_transport_height(const double*,bool,double*);
bool lamynus_surface_uniform_spline(const double*,std::size_t,bool);
bool lamynus_surface_refit(const double*,std::size_t,double,bool);
double lamynus_surface_refit_deviation();
double lamynus_surface_slash_parameter(const double*,std::size_t,double);
bool lamynus_surface_chain_start();
bool lamynus_surface_chain_add(const char*);
bool lamynus_surface_chain_finish(bool);
bool lamynus_surface_start(const char*);
bool lamynus_surface_add(const char*,bool closed);
bool lamynus_surface_finish();
bool lamynus_surface_undo();
bool lamynus_surface_back();
void lamynus_surface_cancel();
unsigned int lamynus_surface_phase();
std::size_t lamynus_surface_count();
std::size_t lamynus_surface_message(char*,std::size_t);
bool lamynus_3dm_archive_mode_valid(unsigned int mode);
bool lamynus_3dm_archive_capability_valid(unsigned int capability);
bool lamynus_3dm_archive_legacy_export_allowed(unsigned int mode);
unsigned int lamynus_3dm_operation(std::size_t index);
double lamynus_3dm_scale(double unitMm, double overrideMm);
bool lamynus_3dm_type_supported(unsigned int kind);
std::size_t lamynus_console_completion_count();
const char* lamynus_console_completion_name(std::size_t index);
unsigned int lamynus_console_completion_rank(std::size_t index,const char* input);
const char* lamynus_notes_metadata_key();
unsigned int lamynus_notes_decide(const unsigned char*, std::size_t, const unsigned char*, std::size_t);
bool lamynus_curve_start(const char* text);
unsigned int lamynus_curve_input(const char* text);
unsigned int lamynus_curve_point(double x,double y,double z);
void lamynus_curve_cancel();
bool lamynus_curve_active();
bool lamynus_curve_spline_publish();
bool lamynus_curve_preview_spline(const double* hover);
bool lamynus_curve_preview_spline_closed(const double* hover,bool close);
bool lamynus_spline_rebuild(const double* xyz,std::size_t count,std::size_t poles,std::size_t degree,bool closed);
bool lamynus_spline_options(std::size_t poles,std::size_t degree);
// Synchronous scalar request; Rust retains no caller storage or native owner.
unsigned lamynus_native_rebuild_capability(unsigned representation,unsigned stage,
    std::size_t inputCount,std::size_t pointCount,std::size_t degree,unsigned flags);
bool lamynus_native_rebuild_declared();
unsigned lamynus_native_curve_capability(unsigned representation,unsigned stage);
bool lamynus_native_curve_declared(std::size_t commandIndex);
unsigned lamynus_native_solid_capability(unsigned representation,unsigned stage);
bool lamynus_native_solid_declared(unsigned kind);
std::size_t lamynus_spline_degree();
bool lamynus_spline_periodic();
std::size_t lamynus_spline_pole_count();
double lamynus_spline_pole(std::size_t i,std::size_t axis);
std::size_t lamynus_spline_knot_count();
double lamynus_spline_knot(std::size_t i);
std::size_t lamynus_spline_multiplicity(std::size_t i);
double lamynus_spline_value(double u,std::size_t axis);
std::size_t lamynus_spline_message(char* buffer,std::size_t capacity);
std::size_t lamynus_curve_count();
std::size_t lamynus_curve_preview_count();
std::size_t lamynus_curve_outline(const double* hover,bool square);
double lamynus_curve_outline_coordinate(std::size_t point,std::size_t axis);
bool lamynus_curve_pick_plane(double* output);
bool lamynus_curve_circle_plan(double* output);
// Ellipse plan: center3, unit canonical major direction3, unit normal3, major/minor radii.
bool lamynus_curve_ellipse_plan(double* output);
bool lamynus_ellipse_deformable();
bool lamynus_ellipse_mark_foci();
double lamynus_ellipse_deviation();
unsigned lamynus_ellipse_reference_mode();
unsigned lamynus_ellipse_reference(double,double,double,double,double,double,unsigned);
unsigned lamynus_circle_reference_mode();
// Rust owns accepted-input identity and retention. Nonnull output is writable
// storage for capacity keys; a short buffer is left unchanged.
std::uint64_t lamynus_circle_input_context_key();
std::size_t lamynus_circle_input_context_keys(std::uint64_t*,std::size_t);
unsigned lamynus_circle_reference(double,double,double,double,double,double,unsigned);
unsigned lamynus_circle_solution_accept(double,double,double,double);
unsigned lamynus_circle_solution_accept_normal(double,double,double,double,double,double,double);
bool lamynus_circle_tangent_frame(const double*,std::size_t,const double*,double*);
bool lamynus_circle_validate_plan(const double*,double*);
bool lamynus_circle_history();
std::size_t lamynus_circle_history_snapshot(double*,double*,std::size_t);
bool lamynus_circle_history_replay(const double*,const double*,std::size_t,const double*,double*);
double lamynus_circle_history_radius(const double*,const double*);
bool lamynus_circle_tangent_vertical();
bool lamynus_circle_plane_frame(const double*,std::size_t,const double*,double*);
bool lamynus_circle_spatial_solve(const double*,const double*,std::size_t,const double*,bool,bool,int,bool (*)(void*,std::size_t,double,double*),void*,double*,char*,std::size_t);
unsigned lamynus_circle_fit_batch(const double*,std::size_t);
std::size_t lamynus_circle_constraints(double*);
bool lamynus_circle_frame(double*);
bool lamynus_circle_from_first();
int lamynus_circle_solution_index();
bool lamynus_circle_deformable();
double lamynus_circle_deviation(bool approx);
unsigned lamynus_circle_construction();
bool lamynus_circle_hover_measure(const double*,double*);
double lamynus_curve_preview_coordinate(std::size_t point,std::size_t axis);
bool lamynus_curve_preview_point(double x,double y,double z,bool shift,double* output);
double lamynus_curve_coordinate(std::size_t point,std::size_t axis);
std::size_t lamynus_curve_message(char* buffer,std::size_t capacity);

// Commands
std::size_t lamynus_command_count();
std::size_t lamynus_workspace_command_count();
std::size_t lamynus_workspace_command(std::size_t index);
bool lamynus_command_success(std::size_t index, unsigned int effects);
unsigned int lamynus_command_permissions(std::size_t index);

const char* lamynus_command_id(std::size_t index);

const char* lamynus_command_menu_text(std::size_t index);

const char* lamynus_command_tooltip(std::size_t index);

bool lamynus_command_is_active(std::size_t index);

const char* lamynus_command_execute(std::size_t index);

// Menus
std::size_t lamynus_menu_group_count();

const char* lamynus_menu_group_title(std::size_t group);

std::size_t lamynus_menu_group_command_count(std::size_t group);

const char* lamynus_menu_group_command_id(
    std::size_t group,
    std::size_t item
);

// Toolbars
std::size_t lamynus_toolbar_group_count();

const char* lamynus_toolbar_group_title(std::size_t group);

std::size_t lamynus_toolbar_group_command_count(std::size_t group);

const char* lamynus_toolbar_group_command_id(
    std::size_t group,
    std::size_t item
);

// Workbench lifecycle
std::size_t lamynus_sidebar_group_count();
const char* lamynus_sidebar_group_title(std::size_t group);
const char* lamynus_sidebar_group_color(std::size_t group);
unsigned int lamynus_sidebar_group_kind(std::size_t group);
std::size_t lamynus_sidebar_group_item_count(std::size_t group);
std::size_t lamynus_sidebar_group_item_command(std::size_t group, std::size_t item);
std::size_t lamynus_sidebar_quick_count();
std::size_t lamynus_sidebar_quick_command(std::size_t item);
const char* lamynus_command_icon(std::size_t index);
const char* lamynus_command_native_id(std::size_t index);
std::size_t lamynus_sidebar_selected_group();
bool lamynus_sidebar_select_group(std::size_t group);
unsigned int lamynus_sidebar_section_flags(std::size_t section);
bool lamynus_sidebar_set_section(std::size_t section, bool visible, bool collapsed);
void lamynus_sidebar_reset();
void lamynus_sidebar_record_execution(std::size_t command, bool success);
std::size_t lamynus_sidebar_history_count();
std::size_t lamynus_sidebar_history_command(std::size_t item);
void lamynus_workbench_activated();

void lamynus_workbench_deactivated();
double lamynus_core_view_rotation(std::size_t slot,std::size_t axis,bool plane);
bool lamynus_core_view_perspective(std::size_t slot);
unsigned int lamynus_core_grid_line_kind(int index);
double lamynus_core_perspective_height(double distance,double angle);
double lamynus_view_scaled_value(bool perspective,double value,double factor);
bool lamynus_view_tool_start(unsigned int kind);
bool lamynus_view_tool_press(double x,double y);
unsigned int lamynus_view_tool_motion(double x,double y,double height);
unsigned int lamynus_view_tool_release(double x,double y);
double lamynus_view_tool_value(std::size_t axis);
void lamynus_view_tool_cancel();
bool lamynus_core_crosshairs();
bool lamynus_core_crosshairs_toggle();
unsigned int lamynus_core_tabs_state();
bool lamynus_core_tabs_load(unsigned int state);
// PictureFrame output: corner3, center3, x3, y3, normal3, width, height.
bool lamynus_picture_frame_plan(const double* axes,const double* corner,const double* reference,double width,double aspect,unsigned int flags,double* output);
double lamynus_measure_distance(double ax,double ay,double az,double bx,double by,double bz,unsigned int unit);
double lamynus_measure_angle(const double* points);
unsigned int lamynus_snap_state();
bool lamynus_snap_load(unsigned int state);
bool lamynus_snap_toggle(unsigned int bit);
// Packed world XYZ / logical screen XY. SIZE_MAX means no snap.
std::size_t lamynus_snap_end_pick(const double* candidates,std::size_t count,double x,double y,double radius);
std::size_t lamynus_snap_mode_pick(const double* candidates,std::size_t count,double x,double y,double radius,unsigned int mode);
unsigned int lamynus_core_tabs_apply(const unsigned char* text,std::size_t length);
bool lamynus_curve_frame(double ox,double oy,double oz,double xx,double xy,double xz,double yx,double yy,double yz,double zx,double zy,double zz);
std::size_t lamynus_keyboard_count();
const char* lamynus_keyboard_key(std::size_t index);
const char* lamynus_keyboard_target(std::size_t index);
bool lamynus_ortho_enabled();
void lamynus_ortho_load(bool value);
bool lamynus_ortho_toggle();
bool lamynus_ortho_active(bool shift);
unsigned int lamynus_mouse_action(unsigned int button,unsigned int modifiers,bool perspective);
bool lamynus_mouse_moved(double ax,double ay,double bx,double by,double threshold);
bool lamynus_mouse_window_contains(double x0,double y0,double x1,double y1,double b0,double b1,double b2,double b3);
unsigned int lamynus_curve_mouse_point(double x,double y,double z,bool shift);

std::size_t lamynus_viewport_mode_count();
const char* lamynus_viewport_mode_name(std::size_t index);
int lamynus_viewport_native_mode(std::size_t index);
int lamynus_viewport_next_single(int current,std::size_t clicked);
}
