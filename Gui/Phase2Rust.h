#pragma once
#include <cstddef>
#include <cstdint>
#include <stdexcept>
#include <string>
// Borrowed input/output buffers must remain valid and aligned during the call.
// Rust handles own numeric copies only; native CAD/Qt/document lifetime stays here.
extern "C" {
bool lamynus_modeling_snap_allowed(unsigned,bool,bool,unsigned);
struct LamynusBasisInput {double degree;std::uint32_t periodic;const double* poles;std::size_t poles_len;const double* weights;std::size_t weights_len;const double* knots;std::size_t knots_len;const double* multiplicities;std::size_t multiplicities_len;double first,last;};
struct LamynusBasisOutput {double degree;std::uint32_t periodic;double* poles;std::size_t poles_len;double* weights;std::size_t weights_len;double* knots;std::size_t knots_len;double* multiplicities;std::size_t multiplicities_len;double first,last;};
struct LamynusWitnessInput {std::uint64_t document,object,generation;const std::uint8_t* signature;std::size_t signature_len;};
struct LamynusWireInput {const std::uint64_t* vertex_degrees;std::size_t vertex_degrees_len;const std::uint64_t* ordered_edges;std::size_t ordered_edges_len;std::size_t expected_edges;};
struct LamynusRebuildOptions {std::size_t degree,point_count;std::uint32_t delete_input;};
struct LamynusRebuildInput {LamynusWitnessInput witness;std::uint32_t has_dependents;};
struct LamynusViewKey {std::uint64_t document,view,generation;std::uint32_t width,height;double camera[16];};
struct LamynusSnapRow {std::uint64_t object;double bounds[4];};
struct LamynusSnapLimits {std::size_t objects,per_object,total;};
struct LamynusSnapPoint {double world[3],screen[3];};
struct LamynusSnapResult {std::uint32_t complete,picked;double point[3];std::size_t nearby_objects,visited_objects,visited_topology,generated,max_per_object;};
std::uint64_t lamynus_phase2_snap_create();
void lamynus_phase2_snap_drop(std::uint64_t);
bool lamynus_phase2_snap_begin(std::uint64_t,const LamynusViewKey*);
bool lamynus_phase2_snap_add(std::uint64_t,const LamynusSnapRow*);
bool lamynus_phase2_snap_finish(std::uint64_t);
void lamynus_phase2_snap_abort(std::uint64_t);
void lamynus_phase2_snap_invalidate(std::uint64_t);
bool lamynus_phase2_snap_matches(std::uint64_t,const LamynusViewKey*);
std::uint64_t lamynus_phase2_query_create(std::uint64_t,const double*,double,std::uint32_t,const LamynusSnapLimits*);
std::size_t lamynus_phase2_query_objects(std::uint64_t,std::uint64_t*,std::size_t);
std::size_t lamynus_phase2_query_budget(std::uint64_t,std::uint64_t,std::uint32_t);
bool lamynus_phase2_query_cached(std::uint64_t,std::uint64_t,std::uint32_t);
bool lamynus_phase2_query_consume(std::uint64_t,std::uint64_t,std::uint32_t,const LamynusSnapPoint*,std::size_t,std::uint32_t,std::size_t);
void lamynus_phase2_query_abort(std::uint64_t);
bool lamynus_phase2_query_finish(std::uint64_t,LamynusSnapResult*);
std::size_t lamynus_phase2_query_points(std::uint64_t,double*,std::size_t);
void lamynus_phase2_query_drop(std::uint64_t);
bool lamynus_phase2_basis_validate(const LamynusBasisInput*);
bool lamynus_phase2_wire_validate(const LamynusWireInput*);
bool lamynus_phase2_join_options(std::size_t,std::size_t);
bool lamynus_phase2_join_selection(const std::uint64_t*,std::size_t,std::size_t);
std::uint64_t lamynus_phase2_session_create(const LamynusWitnessInput*,const LamynusBasisInput*);
bool lamynus_phase2_session_replace(std::uint64_t,const LamynusBasisInput*);
bool lamynus_phase2_session_check(std::uint64_t,const LamynusWitnessInput*);
bool lamynus_phase2_session_copy(std::uint64_t,LamynusBasisOutput*);
void lamynus_phase2_session_drop(std::uint64_t);
std::uint64_t lamynus_phase2_rebuild_create(const LamynusRebuildInput*,std::size_t,const LamynusRebuildOptions*);
bool lamynus_phase2_rebuild_replace(std::uint64_t,const LamynusRebuildOptions*);
bool lamynus_phase2_rebuild_check(std::uint64_t,const LamynusRebuildInput*,std::size_t);
void lamynus_phase2_rebuild_drop(std::uint64_t);
bool lamynus_phase2_rebuild_input_count(std::size_t);
bool lamynus_phase2_rebuild_get(std::uint64_t,LamynusRebuildOptions*);
std::size_t lamynus_phase2_error(std::uint64_t,char*,std::size_t);
}
namespace LamynusGui {
inline std::string phase2Error(std::uint64_t handle=0) {const auto n=lamynus_phase2_error(handle,nullptr,0);if(n>4096)return "Rust operation failed";std::string value(n,'\0');lamynus_phase2_error(handle,value.data(),n);if(!value.empty())value.pop_back();return value;}
inline void phase2Require(bool success,std::uint64_t handle=0) {if(!success)throw std::runtime_error(phase2Error(handle));}
}
