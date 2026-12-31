// SPDX-License-Identifier: LGPL-2.1-or-later
#pragma once
// Fixture-only entry instrumentation. Normal libraries compile every hook out;
// there is no observer, counter or test state in production native classes.
#ifdef LAMYNUS_NATIVE_INPUT_TRACE
namespace LamynusGui::ThreeDm::InputTrace {void entered(const char*);}
#define LAMYNUS_NATIVE_INPUT_ENTRY(name) ::LamynusGui::ThreeDm::InputTrace::entered(name)
#else
#define LAMYNUS_NATIVE_INPUT_ENTRY(name) ((void)0)
#endif
