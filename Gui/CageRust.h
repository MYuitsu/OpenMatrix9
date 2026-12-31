// SPDX-License-Identifier: LGPL-2.1-or-later
#pragma once
#include <cstddef>
struct LamynusCageHandle;
struct LamynusCageDescriptor {
    std::size_t counts[3],degrees[3];
    const double* knots[3];std::size_t knot_lengths[3];
    const double* points;std::size_t point_count;
    const double* weights;std::size_t weight_count;
    double world_to_parameter[16];
    unsigned region;double local_min[3],local_max[3],falloff;
};
extern "C" {
int lamynus_cage_box_parameters(const double*,const double*,std::size_t*,std::size_t*);
int lamynus_cage_box_fill(const std::size_t*,const std::size_t*,const double*,const double*,double*,std::size_t,double*,std::size_t,double*,std::size_t,double*,std::size_t,double*);
int lamynus_cage_create(const LamynusCageDescriptor*,LamynusCageHandle**);
// Synchronous borrowed values only; neither query retains native storage.
int lamynus_cage_validate_descriptor(const LamynusCageDescriptor*,const double*);
int lamynus_cage_binding_admit(const double*,std::size_t,const double*,std::size_t,const void*,std::size_t,unsigned,bool);
int lamynus_cage_create_placed(const LamynusCageDescriptor*,const double*,LamynusCageHandle**);
void lamynus_cage_destroy(LamynusCageHandle*);
int lamynus_cage_deform(const LamynusCageHandle*,const double*,std::size_t,double*,std::size_t);
int lamynus_cage_evaluate(const LamynusCageHandle*,const double*,std::size_t,double*,std::size_t);
int lamynus_cage_inverse(const LamynusCageHandle*,const double*,std::size_t,double*,std::size_t);
int lamynus_cage_apply(const LamynusCageHandle*,const double*,const double*,std::size_t,double*,std::size_t);
int lamynus_cage_affine(const LamynusCageHandle*,double*);
}
