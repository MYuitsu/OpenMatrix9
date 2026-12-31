// SPDX-License-Identifier: LGPL-2.1-or-later
// Windows CUDA driver + OptiX adapter. Rust serializes calls on a worker.
// No CUDA import dependency for machines without an NVIDIA driver.
#define NOMINMAX
#include <windows.h>
#include <initializer_list>
#include <cuda.h>
#include <vector_types.h>
#include <optix.h>
#include <optix_function_table_definition.h>
#include <optix_stubs.h>
#include "params.h"

#define STR_(s) #s
#define STR(s) STR_(s)
#define LOAD(f) auto f = reinterpret_cast<decltype(&::f)>(GetProcAddress(driver,STR(f))); if(!f) return -2
#define CHECK(f) do { auto rc=(f); if(rc!=0) return static_cast<int>(rc); } while(0)
struct alignas(OPTIX_SBT_RECORD_ALIGNMENT) Record {
    char header[OPTIX_SBT_RECORD_HEADER_SIZE];
};
struct Resources {
    decltype(&::cuMemFree) release;
    decltype(&::cuCtxPopCurrent) pop;
    decltype(&::cuDevicePrimaryCtxRelease) drop;
    CUdevice device;
    bool pushed=false;
    OptixDeviceContext context{};
    OptixModule module{};
    OptixProgramGroup groups[3]{};
    OptixPipeline pipeline{};
    CUdeviceptr vertices{}, scratch{}, gas{}, records{}, output{}, launch{};
    ~Resources() {
        if(pipeline) optixPipelineDestroy(pipeline);
        for(auto group:groups) if(group) optixProgramGroupDestroy(group);
        if(module) optixModuleDestroy(module);
        if(context) optixDeviceContextDestroy(context);
        for(auto ptr : {vertices,scratch,gas,records,output,launch}) if(ptr) release(ptr);
        CUcontext previous{};
        if(pushed) pop(&previous);
        drop(device);
    }
};

extern "C" int lamynus_optix_light(const char* ptx, size_t bytes, const float3* vertices,
    unsigned count, const CameraParams* camera, unsigned width, unsigned height,
    unsigned char* output) noexcept {
    static_assert(sizeof(CameraParams)==15*sizeof(float));
    static HMODULE driver=LoadLibraryExW(L"nvcuda.dll",nullptr,LOAD_LIBRARY_SEARCH_SYSTEM32);
    if(!driver) return -1;
    LOAD(cuInit); LOAD(cuDeviceGet); LOAD(cuDevicePrimaryCtxRetain); LOAD(cuDevicePrimaryCtxRelease);
    LOAD(cuCtxPushCurrent); LOAD(cuCtxPopCurrent); LOAD(cuMemAlloc); LOAD(cuMemFree);
    LOAD(cuMemcpyHtoD); LOAD(cuMemcpyDtoH); LOAD(cuCtxSynchronize);
    CHECK(cuInit(0));
    static const auto init=optixInit();
    CHECK(init);
    CUdevice device{};
    CUcontext primary{};
    CHECK(cuDeviceGet(&device,0));
    CHECK(cuDevicePrimaryCtxRetain(&primary,device));
    Resources r{cuMemFree,cuCtxPopCurrent,cuDevicePrimaryCtxRelease,device};
    CHECK(cuCtxPushCurrent(primary));
    r.pushed=true;
    OptixDeviceContextOptions options{};
    CHECK(optixDeviceContextCreate(primary,&options,&r.context));
    OptixModuleCompileOptions module{};
    OptixPipelineCompileOptions pipeline{};
    pipeline.traversableGraphFlags=OPTIX_TRAVERSABLE_GRAPH_FLAG_ALLOW_SINGLE_GAS;
    pipeline.numPayloadValues=2;
    pipeline.numAttributeValues=2;
    pipeline.pipelineLaunchParamsVariableName="params";
    pipeline.usesPrimitiveTypeFlags=OPTIX_PRIMITIVE_TYPE_FLAGS_TRIANGLE;
    CHECK(optixModuleCreate(r.context,&module,&pipeline,ptx,bytes,nullptr,nullptr,&r.module));
    OptixProgramGroupDesc desc[3]{};
    desc[0].kind=OPTIX_PROGRAM_GROUP_KIND_RAYGEN;
    desc[0].raygen={r.module,"__raygen__light"};
    desc[1].kind=OPTIX_PROGRAM_GROUP_KIND_MISS;
    desc[1].miss={r.module,"__miss__sky"};
    desc[2].kind=OPTIX_PROGRAM_GROUP_KIND_HITGROUP;
    desc[2].hitgroup.moduleCH=r.module;
    desc[2].hitgroup.entryFunctionNameCH="__closesthit__surface";
    OptixProgramGroupOptions group{};
    CHECK(optixProgramGroupCreate(r.context,desc,3,&group,nullptr,nullptr,r.groups));
    OptixPipelineLinkOptions link{};
    link.maxTraceDepth=1;
    CHECK(optixPipelineCreate(r.context,&pipeline,&link,r.groups,3,nullptr,nullptr,&r.pipeline));
    CHECK(optixPipelineSetStackSize(r.pipeline,0,0,2048,1));
    Record records[3]{};
    for(int i=0;i<3;i++) CHECK(optixSbtRecordPackHeader(r.groups[i],&records[i]));
    CHECK(cuMemAlloc(&r.records,sizeof(records)));
    CHECK(cuMemcpyHtoD(r.records,records,sizeof(records)));
    OptixShaderBindingTable sbt{};
    sbt.raygenRecord=r.records;
    sbt.missRecordBase=r.records+sizeof(Record);
    sbt.hitgroupRecordBase=r.records+2*sizeof(Record);
    sbt.missRecordCount=sbt.hitgroupRecordCount=1;
    sbt.missRecordStrideInBytes=sbt.hitgroupRecordStrideInBytes=sizeof(Record);

    CHECK(cuMemAlloc(&r.vertices,count*sizeof(float3)));
    CHECK(cuMemcpyHtoD(r.vertices,vertices,count*sizeof(float3)));
    unsigned flags=OPTIX_GEOMETRY_FLAG_DISABLE_ANYHIT;
    OptixBuildInput input{};
    input.type=OPTIX_BUILD_INPUT_TYPE_TRIANGLES;
    auto& tris=input.triangleArray;
    tris.vertexBuffers=&r.vertices;
    tris.vertexFormat=OPTIX_VERTEX_FORMAT_FLOAT3;
    tris.numVertices=count;
    tris.flags=&flags;
    tris.numSbtRecords=1;
    OptixAccelBuildOptions build{};
    build.buildFlags=OPTIX_BUILD_FLAG_PREFER_FAST_BUILD;
    build.operation=OPTIX_BUILD_OPERATION_BUILD;
    OptixAccelBufferSizes sizes{};
    CHECK(optixAccelComputeMemoryUsage(r.context,&build,&input,1,&sizes));
    CHECK(cuMemAlloc(&r.scratch,sizes.tempSizeInBytes));
    CHECK(cuMemAlloc(&r.gas,sizes.outputSizeInBytes));
    Launch params{};
    CHECK(optixAccelBuild(r.context,nullptr,&build,&input,1,r.scratch,sizes.tempSizeInBytes,
        r.gas,sizes.outputSizeInBytes,&params.scene,nullptr,0));
    CHECK(cuMemAlloc(&r.output,size_t(width)*height));
    params.positions=reinterpret_cast<const float3*>(r.vertices);
    params.light=reinterpret_cast<unsigned char*>(r.output);
    params.camera=*camera;
    CHECK(cuMemAlloc(&r.launch,sizeof(params)));
    CHECK(cuMemcpyHtoD(r.launch,&params,sizeof(params)));
    CHECK(optixLaunch(r.pipeline,nullptr,r.launch,sizeof(params),&sbt,width,height,1));
    CHECK(cuCtxSynchronize());
    CHECK(cuMemcpyDtoH(output,r.output,size_t(width)*height));
    return 0;
}
