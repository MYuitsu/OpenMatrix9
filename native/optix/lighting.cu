// SPDX-License-Identifier: LGPL-2.1-or-later
#include <optix.h>
#include "params.h"
extern "C" __constant__ Launch params;

static __device__ float3 add(float3 a, float3 b) {return make_float3(a.x+b.x,a.y+b.y,a.z+b.z);}
static __device__ float3 mul(float3 a,float t) {return make_float3(a.x*t,a.y*t,a.z*t);}
static __device__ float dot(float3 a,float3 b){return a.x*b.x+a.y*b.y+a.z*b.z;}
static __device__ float3 unit(float3 a){return mul(a,rsqrtf(fmaxf(dot(a,a),1.e-25f)));}
static __device__ float3 cross(float3 a,float3 b){
    return make_float3(a.y*b.z-a.z*b.y,a.z*b.x-a.x*b.z,a.x*b.y-a.y*b.x);
}
extern "C" __global__ void __miss__sky() { optixSetPayload_0(0); }
extern "C" __global__ void __closesthit__surface() {
    optixSetPayload_0(optixGetPrimitiveIndex()+1);
    optixSetPayload_1(__float_as_uint(optixGetRayTmax()));
}
extern "C" __global__ void __raygen__light() {
    const uint3 p=optixGetLaunchIndex(), size=optixGetLaunchDimensions();
    const CameraParams& c=params.camera;
    const float3 offset=add(mul(c.right,2.f*(p.x+.5f)/size.x-1.f),mul(c.up,1.f-2.f*(p.y+.5f)/size.y));
    const float3 o=add(c.eye,mul(offset,c.ortho));
    const float3 d=add(c.forward,mul(offset,1.f-c.ortho));
    unsigned hit=0,t=0;
    optixTrace(params.scene,o,d,c.near_clip,c.far_clip,0.f,255,OPTIX_RAY_FLAG_DISABLE_ANYHIT,0,1,0,hit,t);
    unsigned char light=255;
    if(hit) {
        const float3* v=params.positions+3*(hit-1);
        float3 n=unit(cross(add(v[1],mul(v[0],-1)),add(v[2],mul(v[0],-1))));
        if(dot(n,d)>0.f) n=mul(n,-1.f);
        const float3 origin=add(add(o,mul(d,__uint_as_float(t))),mul(n,0.0003f));
        const float3 key=unit(make_float3(.4f,-.7f,.6f));
        const float3 axis=dot(n,key)<0.f?mul(key,-1.f):key;
        const float3 x=unit(cross(axis,make_float3(0,0,1))), y=cross(axis,x);
        int blocked=0;
        // A finite studio light sampled on a low-discrepancy disk.
        for (int i=0;i<16;i++) {
            const float a=2.39996323f*i, r=.22f*sqrtf((i+.5f)/16.f);
            const float3 dir=add(axis,add(mul(x,r*cosf(a)),mul(y,r*sinf(a))));
            unsigned shadow=1;
            optixTrace(params.scene,origin,dir,.0001f,1.e12f,0.f,255,
                OPTIX_RAY_FLAG_TERMINATE_ON_FIRST_HIT|OPTIX_RAY_FLAG_DISABLE_ANYHIT|OPTIX_RAY_FLAG_DISABLE_CLOSESTHIT,
                0,1,0,shadow);
            blocked+=shadow;
        }
        light=255-11*blocked;
    }
    params.light[p.y*size.x+p.x]=light;
}
