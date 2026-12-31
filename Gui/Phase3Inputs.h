// SPDX-License-Identifier: LGPL-2.1-or-later
#pragma once
#include <Python.h>
#include "CurveGeometry.h"
#include "Phase3RustBridge.h"
#include <memory>
#include <string>
#include <stdexcept>
#include <array>
#include <utility>
#include <vector>
namespace App {class Document;}
namespace LamynusGui {
struct Phase3SnapshotState;
using Phase3Snapshot=std::shared_ptr<Phase3SnapshotState>;
Phase3Snapshot capturePhase3Object(App::Document&,const std::string&,const std::string& sub={});
void verifyPhase3Object(App::Document&,const Phase3Snapshot&);
LamynusPhase3Facts phase3ShapeFacts(PyObject*,bool protectedInput=false);
void phase3Require(std::uint32_t);
void phase3Validate(unsigned,const std::vector<LamynusPhase3Facts>&,bool complete=true);
bool phase3SurfaceJoinSelection();
CurvePyRef publishedSurfaceSplineShape();
std::vector<std::array<double,3>> sampleCurve(PyObject*,std::size_t);
}
