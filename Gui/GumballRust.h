// SPDX-License-Identifier: LGPL-2.1-or-later
#pragma once
#include <cstddef>
#include <cstdint>
extern "C" std::int32_t lamynus_gumball_component_frame(const double(*)[3],std::size_t,const std::uint32_t(*)[3],std::size_t,std::uint32_t,std::uint32_t,std::uint32_t,double*);
// Value records only; native owners remain on the GUI thread. Mirrors repr(C).
struct LamynusGumballSource {
    std::uint64_t document,object,generation,revision,epoch,parent;
    double world[16];
};
struct LamynusGumballBegin {
    std::uint64_t document,view_generation,unit_generation;
    double mm_per_unit,frame[12],cplane[12],ray_origin[3],ray_direction[3];
    std::uint32_t handle,modifiers;
};
struct LamynusGumballEvent {
    std::uint32_t kind,key,pressed,auto_repeat;
    double ray_origin[3],ray_direction[3],world_point[3];
};
struct LamynusGumballSnapshot {
    std::uint32_t enabled,phase,alignment,handle,operation,copy,source_count,constrained;
    std::uint64_t generation;
    double frame[12],matrix[16],constraint;
};
static_assert(sizeof(LamynusGumballSource)==176);
static_assert(sizeof(LamynusGumballBegin)==280);
static_assert(sizeof(LamynusGumballEvent)==88);
static_assert(sizeof(LamynusGumballSnapshot)==272);
struct LamynusGumballSettings {
    double colors[9],move_length,move_thickness,rotate_radius,rotate_thickness;
    double arrow_length,arrow_width,scale_size,origin_size,plane_size,plane_offset;
    double menu_size,menu_x,menu_y,pick_radius,strength;
    unsigned snappy,orbit;
};
struct LamynusGumballProjection {double right[3],up[3],forward[3],world_per_pixel;};
struct LamynusGumballLayout {unsigned visible[14];double anchors[3][3],reference[3];};
static_assert(sizeof(LamynusGumballSettings)==200);
static_assert(sizeof(LamynusGumballProjection)==80);
static_assert(sizeof(LamynusGumballLayout)==152);
struct LamynusGumballOwnerScale {double placement[16],factors[3];};
extern "C" {
unsigned lamynus_gumball_owner_scale(const double*,const double*,const double*,unsigned,LamynusGumballOwnerScale*);
unsigned lamynus_gumball_mesh_directions(const double(*)[3],std::size_t,double*);
unsigned lamynus_gumball_settings(std::uint64_t,const LamynusGumballSettings*,LamynusGumballSettings*);
unsigned lamynus_gumball_restore_defaults(std::uint64_t);
unsigned lamynus_gumball_extents(std::uint64_t,const double(*)[3],std::size_t);
unsigned lamynus_gumball_layout(std::uint64_t,const LamynusGumballProjection*,const double(*)[3],std::size_t,LamynusGumballLayout*);
std::uint32_t lamynus_gumball_owner_frame(std::uint64_t,const LamynusGumballSource*,const double*,const double*);
std::uint64_t lamynus_gumball_create();
unsigned lamynus_gumball_command(const unsigned char*,std::size_t,unsigned*,unsigned*);
unsigned lamynus_gumball_destroy(std::uint64_t);
unsigned lamynus_gumball_begin(std::uint64_t,const LamynusGumballBegin*,const LamynusGumballSource*,std::size_t);
unsigned lamynus_gumball_event(std::uint64_t,const LamynusGumballEvent*);
unsigned lamynus_gumball_input(std::uint64_t,const unsigned char*,std::size_t);
unsigned lamynus_gumball_snapshot(std::uint64_t,LamynusGumballSnapshot*);
unsigned lamynus_gumball_report(std::uint64_t,unsigned char*,std::size_t,std::size_t*);
unsigned lamynus_gumball_sources(std::uint64_t,LamynusGumballSource*,std::size_t,std::size_t*);
unsigned lamynus_gumball_frame(std::uint64_t,const double*,const double*);
unsigned lamynus_gumball_frame_from_directions(const double*,const double*,const double*,double*);
unsigned lamynus_gumball_selection_alignment(unsigned,std::size_t,unsigned,unsigned*);
}
