// SPDX-License-Identifier: LGPL-2.1-or-later
#pragma once
struct CameraParams {
    float3 eye, forward, right, up;
    float near_clip, far_clip, ortho;
};
struct Launch {
    OptixTraversableHandle scene;
    const float3* positions;
    unsigned char* light;
    CameraParams camera;
};
