// SPDX-License-Identifier: LGPL-2.1-or-later
// M03 LAMYNUS-L2-01-09 geometry creation adapters.
//
// Each entry point is one complete operation: typed scalar/point arrays in, one owned exact B-Rep
// snapshot out. Validation that belongs to the domain (winding, planarity, profile simplicity,
// rail frames, sweep section placement) happens in Rust before the call; the C++ here only maps
// already-validated data onto the OCCT construction API and contains its exceptions.
#include "brep_snapshot.hxx"
#include <vector>
#include <cmath>

#include <BRepBuilderAPI_MakeEdge.hxx>
#include <BRepBuilderAPI_MakeFace.hxx>
#include <Geom_BSplineCurve.hxx>
#include <ShapeFix_Face.hxx>
#include <ShapeFix_Wire.hxx>
#include <GeomProjLib.hxx>
#include <Geom2dAPI_PointsToBSpline.hxx>
#include <Geom2d_BSplineCurve.hxx>
#include <ShapeAnalysis_Surface.hxx>
#include <TColgp_Array1OfPnt2d.hxx>
#include <Geom2d_Curve.hxx>
#include <gp_Pnt2d.hxx>
#include <gp_Vec2d.hxx>
#include <BRep_Builder.hxx>
#include <algorithm>
#include <BRepLib.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <BRepTopAdaptor_FClass2d.hxx>
#include <BRepCheck.hxx>
#include <BRepCheck_Result.hxx>
#include <BRepCheck_ListOfStatus.hxx>
#include <TopExp_Explorer.hxx>
#include <sstream>
#include <string>
#include <Precision.hxx>
#include <TColgp_Array1OfPnt.hxx>
#include <BRepBuilderAPI_MakePolygon.hxx>
#include <BRepBuilderAPI_MakeVertex.hxx>
#include <BRepBuilderAPI_MakeWire.hxx>
#include <BRepBuilderAPI_Sewing.hxx>
#include <Message_ProgressIndicator.hxx>
#include <BRepBuilderAPI_TransitionMode.hxx>
#include <BRepAlgoAPI_Fuse.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <BRepCheck_Shell.hxx>
#include <BRepLib.hxx>
#include <Geom_Circle.hxx>
#include <BRepOffsetAPI_MakeFilling.hxx>
#include <BRepOffsetAPI_MakePipeShell.hxx>
#include <BRepOffsetAPI_ThruSections.hxx>
#include <BRepFill_TypeOfContact.hxx>
#include <BRepPrimAPI_MakeBox.hxx>
#include <BRepPrimAPI_MakeCone.hxx>
#include <BRepPrimAPI_MakeCylinder.hxx>
#include <BRepPrimAPI_MakePrism.hxx>
#include <BRepPrimAPI_MakeRevol.hxx>
#include <BRepPrimAPI_MakeSphere.hxx>
#include <Geom_BSplineSurface.hxx>
#include <TColgp_Array2OfPnt.hxx>
#include <TColStd_Array2OfReal.hxx>
#include <TColStd_Array1OfReal.hxx>
#include <TColStd_Array1OfInteger.hxx>
#include <TopoDS_Shell.hxx>
#include <TopoDS_Solid.hxx>
#include <TopoDS.hxx>
#include <TopExp_Explorer.hxx>
#include <BRepGProp.hxx>
#include <GProp_GProps.hxx>
#include <ShapeAnalysis_Shell.hxx>
#include <BRepBuilderAPI_MakeSolid.hxx>
#include <BRepPrimAPI_MakeTorus.hxx>
#include <BRep_Builder.hxx>
#include <GeomAbs_Shape.hxx>
#include <gp_Ax1.hxx>
#include <gp_Ax2.hxx>
#include <gp_Pnt.hxx>
#include <gp_Vec.hxx>
#include <TopoDS_Face.hxx>
#include <TopoDS_Vertex.hxx>
#include <TopoDS_Wire.hxx>

namespace {

void require_finite(const double* values, size_t count, const char* what) {
 if (!values && count) throw std::invalid_argument(what);
 for (size_t i = 0; i < count; ++i)
  if (!std::isfinite(values[i])) throw std::invalid_argument(what);
}

void require_positive(double value, const char* what) {
 if (!std::isfinite(value) || value <= 0) throw std::invalid_argument(what);
}

TopoDS_Wire make_wire(const double* points, size_t count) {
 if (!points || count < 3) throw std::invalid_argument("profile needs at least three points");
 require_finite(points, count * 3, "profile point");
 BRepBuilderAPI_MakePolygon polygon;
 for (size_t i = 0; i < count; ++i) {
  const double* p = points + 3 * i;
  polygon.Add(gp_Pnt(p[0], p[1], p[2]));
 }
 polygon.Close();
 if (!polygon.IsDone()) throw std::invalid_argument("profile is not a closed wire");
 return polygon.Wire();
}

TopoDS_Wire make_open_wire(const double* points, size_t count) {
 if (!points || count < 2) throw std::invalid_argument("open profile needs at least two points");
 require_finite(points, count * 3, "profile point");
 BRepBuilderAPI_MakePolygon polygon;
 for (size_t i = 0; i < count; ++i) {
  const double* p = points + 3 * i;
  polygon.Add(gp_Pnt(p[0], p[1], p[2]));
 }
 if (!polygon.IsDone()) throw std::invalid_argument("profile is not a wire");
 return polygon.Wire();
}

TopoDS_Face make_planar_face(const double* points, size_t count) {
 BRepBuilderAPI_MakeFace face(make_wire(points, count), true);
 if (!face.IsDone()) throw std::invalid_argument("profile is not a planar face");
 return face.Face();
}

TopoDS_Shape checked(const TopoDS_Shape& shape, const char* what) {
 if (shape.IsNull() || !BRepCheck_Analyzer(shape).IsValid())
  throw std::runtime_error(what);
 return shape;
}

}  // namespace

extern "C" int lamynus_occt_primitive_profile(int kind, const double* params, size_t count, double deflection, double angular,
                                  size_t max_points, size_t max_nodes, size_t max_bytes,
                                  LamynusBrepSink sink, void* context, char* message, int capacity) {
 try {
  require_finite(params, count, "primitive parameter");
  TopoDS_Shape shape;
  switch (kind) {
   case 0: {  // box: x, y, z
    if (count != 3) throw std::invalid_argument("box needs three sizes");
    for (int i = 0; i < 3; ++i) require_positive(params[i], "box size");
    shape = BRepPrimAPI_MakeBox(params[0], params[1], params[2]).Shape();
    break;
   }
   case 1: {  // sphere: radius
    if (count != 1) throw std::invalid_argument("sphere needs one radius");
    require_positive(params[0], "sphere radius");
    shape = BRepPrimAPI_MakeSphere(params[0]).Shape();
    break;
   }
   case 2: {  // cylinder: radius, height
    if (count != 2) throw std::invalid_argument("cylinder needs radius and height");
    require_positive(params[0], "cylinder radius");
    require_positive(params[1], "cylinder height");
    shape = BRepPrimAPI_MakeCylinder(params[0], params[1]).Shape();
    break;
   }
   case 3: {  // cone: bottom radius, top radius, height
    if (count != 3) throw std::invalid_argument("cone needs two radii and a height");
    require_positive(params[0], "cone bottom radius");
    if (!std::isfinite(params[1]) || params[1] < 0) throw std::invalid_argument("cone top radius");
    require_positive(params[2], "cone height");
    shape = BRepPrimAPI_MakeCone(params[0], params[1], params[2]).Shape();
    break;
   }
   case 4: {  // torus: ring radius, tube radius
    if (count != 2) throw std::invalid_argument("torus needs ring and tube radii");
    require_positive(params[0], "torus ring radius");
    require_positive(params[1], "torus tube radius");
    if (params[1] >= params[0]) throw std::invalid_argument("torus tube is not smaller than its ring");
    shape = BRepPrimAPI_MakeTorus(params[0], params[1]).Shape();
    break;
   }
   case 5: {  // exact rational biquadratic ellipsoid net supplied by Rust
    if (count != 180) throw std::invalid_argument("ellipsoid needs 45 poles and weights");
    TColgp_Array2OfPnt poles(1, 9, 1, 5);
    TColStd_Array2OfReal weights(1, 9, 1, 5);
    for (int u = 0; u < 9; ++u) {
     for (int v = 0; v < 5; ++v) {
      const int i = u * 5 + v;
      poles.SetValue(u + 1, v + 1, gp_Pnt(params[3*i], params[3*i+1], params[3*i+2]));
      require_positive(params[135 + i], "ellipsoid weight");
      weights.SetValue(u + 1, v + 1, params[135 + i]);
     }
    }
    TColStd_Array1OfReal u_knots(1, 5), v_knots(1, 3);
    TColStd_Array1OfInteger u_mults(1, 5), v_mults(1, 3);
    for (int i = 1; i <= 5; ++i) {
     u_knots.SetValue(i, i - 1);
     u_mults.SetValue(i, (i == 1 || i == 5) ? 3 : 2);
    }
    for (int i = 1; i <= 3; ++i) {
     v_knots.SetValue(i, i - 1);
     v_mults.SetValue(i, (i == 1 || i == 3) ? 3 : 2);
    }
    Handle(Geom_BSplineSurface) surface = new Geom_BSplineSurface(
        poles, weights, u_knots, v_knots, u_mults, v_mults, 2, 2, false, false);
    // Natural bounds recognize the duplicated U seam and collapsed pole rows. A single
    // face retains the seam pcurves and degenerate pole edges without approximate sewing.
    BRepBuilderAPI_MakeFace face(surface, 1.0e-7);
    if (!face.IsDone()) throw std::runtime_error("ellipsoid face failed");
    TopoDS_Shell shell;
    BRep_Builder builder;
    builder.MakeShell(shell);
    builder.Add(shell, face.Face());
    if (BRepCheck_Shell(shell).Closed() != BRepCheck_NoError)
     throw std::runtime_error("ellipsoid shell has free boundaries");
    shell.Closed(true);
    BRepBuilderAPI_MakeSolid solid(shell);
    if (!solid.IsDone()) throw std::runtime_error("ellipsoid solid failed");
    TopoDS_Solid result = solid.Solid();
    if (!BRepLib::OrientClosedSolid(result))
     throw std::runtime_error("ellipsoid is not a closed orientable solid");
    shape = result;
    break;
   }
   case 6: {  // pyramid: sides, base circumradius, height (apex on the axis)
    if (count != 3) throw std::invalid_argument("pyramid needs sides, radius and height");
    if (!std::isfinite(params[0]) || params[0] < 3 || params[0] != std::floor(params[0]))
     throw std::invalid_argument("pyramid sides");
    require_positive(params[1], "pyramid base radius");
    require_positive(params[2], "pyramid height");
    const int sides = int(params[0]);
    BRepBuilderAPI_MakePolygon base;
    for (int i = 0; i < sides; ++i) {
     const double angle = 2.0 * M_PI * double(i) / double(sides);
     base.Add(gp_Pnt(params[1] * std::cos(angle), params[1] * std::sin(angle), 0.0));
    }
    base.Close();
    if (!base.IsDone()) throw std::runtime_error("pyramid base wire");
    BRepOffsetAPI_ThruSections sections(true, true, 1.0e-6);
    sections.CheckCompatibility(false);
    sections.AddWire(base.Wire());
    sections.AddVertex(BRepBuilderAPI_MakeVertex(gp_Pnt(0.0, 0.0, params[2])));
    sections.Build();
    if (!sections.IsDone()) throw std::runtime_error("pyramid build failed");
    shape = sections.Shape();
    break;
   }
   case 7: {  // pyramid over a Rust-validated planar profile, apex on the local axis
    if (count < 10 || (count - 1) % 3 != 0) throw std::invalid_argument("pyramid profile parameters");
    require_positive(params[0], "pyramid profile height");
    const size_t vertices = (count - 1) / 3;
    if (vertices > max_points || vertices > max_bytes / 512) throw std::invalid_argument("pyramid profile budget");
    BRepOffsetAPI_ThruSections sections(true, true, 1.0e-6);
    sections.CheckCompatibility(false);
    sections.AddWire(make_wire(params + 1, vertices));
    sections.AddVertex(BRepBuilderAPI_MakeVertex(gp_Pnt(0.0, 0.0, params[0])));
    sections.Build();
    if (!sections.IsDone()) throw std::runtime_error("pyramid profile build failed");
    shape = sections.Shape();
    break;
   }
   default:
    throw std::invalid_argument("unknown primitive kind");
  }
  return lamynus_emit_brep_snapshot(checked(shape, "invalid primitive shape"), deflection, max_points,
                                max_nodes, max_bytes, sink, context, message, capacity, angular);
 } catch (const Standard_Failure& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 2;
 } catch (const std::exception& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 1;
 } catch (...) {
  if (message && capacity > 0) std::snprintf(message, capacity, "Unknown primitive failure");
  return 2;
 }
}

extern "C" int lamynus_occt_extrude(const double* points, size_t count, const double* direction,
                                int capped, double deflection, size_t max_points, size_t max_nodes,
                                size_t max_bytes, LamynusBrepSink sink, void* context, char* message,
                                int capacity) {
 try {
  require_finite(direction, 3, "extrusion direction");
  const double length = std::sqrt(direction[0] * direction[0] + direction[1] * direction[1] +
                                  direction[2] * direction[2]);
  if (!std::isfinite(length) || length <= 1.0e-12)
   throw std::invalid_argument("extrusion direction is zero");
  if (capped < 0 || capped > 2) throw std::invalid_argument("invalid extrusion profile mode");
  const TopoDS_Shape profile = capped == 1 ? TopoDS_Shape(make_planar_face(points, count))
                               : capped == 2 ? TopoDS_Shape(make_wire(points, count))
                                             : TopoDS_Shape(make_open_wire(points, count));
  BRepPrimAPI_MakePrism prism(profile, gp_Vec(direction[0], direction[1], direction[2]));
  return lamynus_emit_brep_snapshot(checked(prism.Shape(), "invalid extrusion"), deflection, max_points,
                                max_nodes, max_bytes, sink, context, message, capacity);
 } catch (const Standard_Failure& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 2;
 } catch (const std::exception& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 1;
 } catch (...) {
  if (message && capacity > 0) std::snprintf(message, capacity, "Unknown extrusion failure");
  return 2;
 }
}

extern "C" int lamynus_occt_revolve(const double* points, size_t count, const double* axis, double angle,
                                double deflection, size_t max_points, size_t max_nodes,
                                size_t max_bytes, LamynusBrepSink sink, void* context, char* message,
                                int capacity) {
 try {
  require_finite(axis, 6, "revolution axis");
  const double length = std::sqrt(axis[3] * axis[3] + axis[4] * axis[4] + axis[5] * axis[5]);
  if (!std::isfinite(length) || length <= 1.0e-12)
   throw std::invalid_argument("revolution axis direction is zero");
  if (!std::isfinite(angle) || std::fabs(angle) <= 1.0e-12 || std::fabs(angle) > 2.0 * M_PI + 1.0e-9)
   throw std::invalid_argument("revolution angle");
  const gp_Ax1 revolution(gp_Pnt(axis[0], axis[1], axis[2]), gp_Dir(axis[3], axis[4], axis[5]));
  const TopoDS_Face profile = make_planar_face(points, count);
  BRepPrimAPI_MakeRevol revol(profile, revolution, angle, false);
  return lamynus_emit_brep_snapshot(checked(revol.Shape(), "invalid revolution"), deflection, max_points,
                                max_nodes, max_bytes, sink, context, message, capacity);
 } catch (const Standard_Failure& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 2;
 } catch (const std::exception& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 1;
 } catch (...) {
  if (message && capacity > 0) std::snprintf(message, capacity, "Unknown revolution failure");
  return 2;
 }
}

extern "C" int lamynus_occt_planar(const double* points, size_t count, const double* plane,
                               double deflection, size_t max_points, size_t max_nodes,
                               size_t max_bytes, LamynusBrepSink sink, void* context, char* message,
                               int capacity) {
 try {
  require_finite(plane, 6, "planar face plane");
  const gp_Pln surface(gp_Pnt(plane[0], plane[1], plane[2]), gp_Dir(plane[3], plane[4], plane[5]));
  BRepBuilderAPI_MakeFace face(surface, make_wire(points, count), true);
  if (!face.IsDone()) throw std::runtime_error("planar face build failed");
  return lamynus_emit_brep_snapshot(checked(face.Face(), "invalid planar face"), deflection, max_points,
                                max_nodes, max_bytes, sink, context, message, capacity);
 } catch (const Standard_Failure& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 2;
 } catch (const std::exception& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 1;
 } catch (...) {
  if (message && capacity > 0) std::snprintf(message, capacity, "Unknown planar failure");
  return 2;
 }
}
namespace {
// A clamped expanded knot vector as OCCT's distinct knots and multiplicities.
void split_knots(const double* knots, size_t count, std::vector<double>& unique, std::vector<int>& mults) {
 for (size_t i = 0; i < count; ++i) {
  if (!std::isfinite(knots[i])) throw std::invalid_argument("trimmed face knot");
  if (!unique.empty() && knots[i] < unique.back()) throw std::invalid_argument("trimmed face knots decrease");
  if (unique.empty() || knots[i] - unique.back() > 1.0e-14) { unique.push_back(knots[i]); mults.push_back(1); }
  else ++mults.back();
 }
}
}  // namespace
namespace {
// BRepCheck's findings on a face, its wires and edges (for error messages).
std::string check_report(const TopoDS_Shape& shape) {
 BRepCheck_Analyzer analyzer(shape);
 std::ostringstream out;
 const TopAbs_ShapeEnum kinds[] = {TopAbs_FACE, TopAbs_WIRE, TopAbs_EDGE, TopAbs_VERTEX};
 for (TopAbs_ShapeEnum kind : kinds) {
  int index = 0;
  for (TopExp_Explorer it(shape, kind); it.More(); it.Next(), ++index) {
   Handle(BRepCheck_Result) result = analyzer.Result(it.Current());
   if (result.IsNull()) continue;
   for (BRepCheck_ListIteratorOfListOfStatus st(result->Status()); st.More(); st.Next()) {
    if (st.Value() == BRepCheck_NoError) continue;
    out << (kind == TopAbs_FACE ? "face" : kind == TopAbs_WIRE ? "wire" : kind == TopAbs_EDGE ? "edge" : "vertex")
        << index << ":";
    BRepCheck::Print(st.Value(), out);
    out << " ";
   }
   if (kind == TopAbs_EDGE || kind == TopAbs_WIRE) {
    for (TopExp_Explorer f(shape, TopAbs_FACE); f.More(); f.Next()) {
     result->InitContextIterator();
     for (; result->MoreShapeInContext(); result->NextShapeInContext()) {
      for (BRepCheck_ListIteratorOfListOfStatus st(result->StatusOnShape()); st.More(); st.Next()) {
       if (st.Value() == BRepCheck_NoError) continue;
       out << (kind == TopAbs_WIRE ? "wire" : "edge") << index << "@face:";
       BRepCheck::Print(st.Value(), out);
       out << " ";
      }
     }
     break;
    }
   }
  }
 }
 std::string text = out.str();
 return text.empty() ? std::string("no BRepCheck status") : text;
}
}  // namespace
extern "C" int lamynus_occt_trimmed_face(const size_t* shape, const double* poles, const double* weights,
                                     const double* u_knots, const double* v_knots, size_t curve_count,
                                     const size_t* curves, const double* curve_poles,
                                     const double* curve_weights, const double* curve_knots,
                                     double deflection, size_t max_points, size_t max_nodes,
                                     size_t max_bytes, LamynusBrepSink sink, void* context, char* message,
                                     int capacity) {
 try {
  if (!shape || !poles || !weights || !u_knots || !v_knots) throw std::invalid_argument("trimmed face buffers");
  const int du = int(shape[0]), dv = int(shape[1]), nu = int(shape[2]), nv = int(shape[3]);
  TColgp_Array2OfPnt net(1, nu, 1, nv);
  TColStd_Array2OfReal net_weights(1, nu, 1, nv);
  for (int i = 0; i < nu; ++i)
   for (int j = 0; j < nv; ++j) {
    const size_t k = size_t(i) * size_t(nv) + size_t(j);
    net.SetValue(i + 1, j + 1, gp_Pnt(poles[3 * k], poles[3 * k + 1], poles[3 * k + 2]));
    if (!(weights[k] > 0.0)) throw std::invalid_argument("trimmed face weight");
    net_weights.SetValue(i + 1, j + 1, weights[k]);
   }
  std::vector<double> uk, vk;
  std::vector<int> um, vm;
  split_knots(u_knots, size_t(nu + du + 1), uk, um);
  split_knots(v_knots, size_t(nv + dv + 1), vk, vm);
  TColStd_Array1OfReal ua(1, int(uk.size())), va(1, int(vk.size()));
  TColStd_Array1OfInteger uma(1, int(um.size())), vma(1, int(vm.size()));
  for (int i = 0; i < int(uk.size()); ++i) { ua.SetValue(i + 1, uk[i]); uma.SetValue(i + 1, um[i]); }
  for (int i = 0; i < int(vk.size()); ++i) { va.SetValue(i + 1, vk[i]); vma.SetValue(i + 1, vm[i]); }
  Handle(Geom_BSplineSurface) surface =
      new Geom_BSplineSurface(net, net_weights, ua, va, uma, vma, du, dv, false, false);
  if (curve_count == 0) {
   BRepBuilderAPI_MakeFace whole(surface, Precision::Confusion());
   if (!whole.IsDone()) throw std::runtime_error("surface face build failed");
   return lamynus_emit_brep_snapshot(checked(whole.Face(), "invalid surface face"), deflection, max_points,
                                 max_nodes, max_bytes, sink, context, message, capacity);
  }
  if (!curves || !curve_poles || !curve_weights || !curve_knots) throw std::invalid_argument("trimmed face curves");
  // The bare face of the surface: its wires are replaced by the loops below.
  BRepBuilderAPI_MakeFace bare(surface, Precision::Confusion());
  if (!bare.IsDone()) throw std::runtime_error("surface face build failed");
  TopoDS_Face face = TopoDS::Face(bare.Face().EmptyCopied());
  BRep_Builder builder;
  const double tol = 1.0e-6;
  // One wire per loop, curves end to end; every edge gets its p-curve on the surface
  // (the 3D curve projected), so the face is valid without guessing.
  std::vector<TopoDS_Wire> wires;
  size_t pole_at = 0, knot_at = 0;
  size_t current = size_t(-1);
  // Each loop is chained edge to edge through shared vertices in the order given: a loop on a
  // closed surface passes the same seam point more than once, which a search by position
  // (BRepBuilderAPI_MakeWire) joins to the wrong edge.
  std::vector<Handle(Geom_BSplineCurve)> ring_curves;
  std::vector<bool> ring_reversed;
  std::vector<Handle(Geom2d_Curve)> ring_pcurves;
  auto close_wire = [&]() {
   const size_t m = ring_curves.size();
   if (current == size_t(-1) || m == 0) return;
   // A curve's start and end along the loop.
   const auto along = [&](size_t i, bool end) {
    const Handle(Geom_BSplineCurve)& c = ring_curves[i];
    return c->Value(end != bool(ring_reversed[i]) ? c->LastParameter() : c->FirstParameter());
   };
   // Joint k: where curve k - 1 ends and curve k starts (joint 0 closes the loop).
   std::vector<TopoDS_Vertex> joints(m);
   for (size_t k = 0; k < m; ++k) {
    const gp_Pnt end = along((k + m - 1) % m, true), start = along(k, false);
    const double gap = end.Distance(start);
    if (gap > 1.0e-4) throw std::invalid_argument("trimmed face loop is not closed");
    builder.MakeVertex(joints[k], gp_Pnt((end.XYZ() + start.XYZ()) * 0.5), std::max(tol, gap));
   }
   TopoDS_Wire loop;
   builder.MakeWire(loop);
   for (size_t k = 0; k < m; ++k) {
    const Handle(Geom_BSplineCurve)& c = ring_curves[k];
    // In the curve's own direction a reversed edge runs from the loop's next joint back.
    const TopoDS_Vertex& from = ring_reversed[k] ? joints[(k + 1) % m] : joints[k];
    const TopoDS_Vertex& to = ring_reversed[k] ? joints[k] : joints[(k + 1) % m];
    TopoDS_Edge e;
    builder.MakeEdge(e, c, tol);
    builder.Add(e, from.Oriented(TopAbs_FORWARD));
    builder.Add(e, to.Oriented(TopAbs_REVERSED));
    builder.Range(e, c->FirstParameter(), c->LastParameter());
    builder.UpdateEdge(e, ring_pcurves[k], face, tol);
    if (ring_reversed[k]) e.Reverse();
    builder.Add(loop, e);
   }
   loop.Closed(Standard_True);
   wires.push_back(loop);
   ring_curves.clear();
   ring_reversed.clear();
   ring_pcurves.clear();
  };
  // A closed surface (a cylinder's side opened at its seam) meets itself at both ends of a
  // parameter: the projection puts a seam curve on one side only, so each p-curve is moved by
  // whole periods to start where the previous one in its loop ends.
  const bool u_closed = surface->IsUClosed(), v_closed = surface->IsVClosed();
  Standard_Real su0, su1, sv0, sv1;
  surface->Bounds(su0, su1, sv0, sv1);
  bool have_prev = false;
  gp_Pnt2d prev_end;
  for (size_t c = 0; c < curve_count; ++c) {
   const int degree = int(curves[4 * c]);
   const size_t n = curves[4 * c + 1];
   const size_t ring = curves[4 * c + 2];
   const bool reversed = curves[4 * c + 3] != 0;
   if (ring != current) { close_wire(); current = ring; have_prev = false; }
   TColgp_Array1OfPnt cp(1, int(n));
   TColStd_Array1OfReal cw(1, int(n));
   for (size_t i = 0; i < n; ++i) {
    const double* p = curve_poles + 3 * (pole_at + i);
    cp.SetValue(int(i) + 1, gp_Pnt(p[0], p[1], p[2]));
    cw.SetValue(int(i) + 1, curve_weights[pole_at + i]);
   }
   std::vector<double> ck;
   std::vector<int> cm;
   split_knots(curve_knots + knot_at, n + size_t(degree) + 1, ck, cm);
   TColStd_Array1OfReal ka(1, int(ck.size()));
   TColStd_Array1OfInteger ma(1, int(cm.size()));
   for (int i = 0; i < int(ck.size()); ++i) { ka.SetValue(i + 1, ck[i]); ma.SetValue(i + 1, cm[i]); }
   Handle(Geom_BSplineCurve) curve = new Geom_BSplineCurve(cp, cw, ka, ma, degree, false);
   Handle(Geom2d_Curve) on_surface =
       GeomProjLib::Curve2d(curve, curve->FirstParameter(), curve->LastParameter(), surface);
   if (on_surface.IsNull()) {
    // The projection gives up on some curves that do lie on the surface (a gallery outline
    // or a letter wrapped on a ring, within a few microns): fit the p-curve through the
    // surface parameters of points along the curve, at the curve's own parameters.
    ShapeAnalysis_Surface sas(surface);
    const int samples = std::max(64, int(n) * 4);
    TColgp_Array1OfPnt2d uv(1, samples + 1);
    TColStd_Array1OfReal at(1, samples + 1);
    const double a = curve->FirstParameter(), b = curve->LastParameter();
    gp_Pnt2d prev;
    for (int i = 0; i <= samples; ++i) {
     const double t = a + (b - a) * double(i) / double(samples);
     const gp_Pnt p = curve->Value(t);
     const gp_Pnt2d q = i == 0 ? sas.ValueOfUV(p, 1.0e-7) : sas.NextValueOfUV(prev, p, 1.0e-7);
     if (sas.Gap() > 0.01) throw std::invalid_argument("a trim curve does not lie on the surface");
     uv.SetValue(i + 1, q);
     at.SetValue(i + 1, t);
     prev = q;
    }
    Geom2dAPI_PointsToBSpline fit(uv, at, 3, 8, GeomAbs_C2, 1.0e-7);
    if (!fit.IsDone() || fit.Curve().IsNull()) throw std::invalid_argument("a trim curve does not lie on the surface");
    on_surface = fit.Curve();
   }
   {
    const double a = on_surface->FirstParameter(), b = on_surface->LastParameter();
    const gp_Pnt2d start = on_surface->Value(reversed ? b : a), end = on_surface->Value(reversed ? a : b);
    gp_Vec2d shift(0.0, 0.0);
    const auto period_shift = [](double from, double to, double span) {
     return std::abs(to - from) > 0.5 * span ? std::round((to - from) / span) * span : 0.0;
    };
    if (have_prev && u_closed) shift.SetX(period_shift(start.X(), prev_end.X(), su1 - su0));
    if (have_prev && v_closed) shift.SetY(period_shift(start.Y(), prev_end.Y(), sv1 - sv0));
    if (shift.Magnitude() > 0.0) on_surface = Handle(Geom2d_Curve)::DownCast(on_surface->Translated(shift));
    prev_end = end.Translated(shift);
    have_prev = true;
   }
   ring_curves.push_back(curve);
   ring_reversed.push_back(reversed);
   ring_pcurves.push_back(on_surface);
   pole_at += n;
   knot_at += n + size_t(degree) + 1;
  }
  close_wire();
  // Orient each wire on the surface: alone on a face, the outer boundary must leave the
  // point at infinity outside; a hole must hold it inside (OCCT's material-on-the-left rule).
  for (size_t i = 0; i < wires.size(); ++i) {
   TopoDS_Face probe = TopoDS::Face(bare.Face().EmptyCopied());
   builder.Add(probe, wires[i]);
   BRepLib::SameParameter(probe, tol, Standard_True);
   const TopAbs_State infinity = BRepTopAdaptor_FClass2d(probe, tol).PerformInfinitePoint();
   const bool outer = i == 0;
   if ((outer && infinity == TopAbs_IN) || (!outer && infinity == TopAbs_OUT)) wires[i].Reverse();
   builder.Add(face, wires[i]);
  }
  {
   LamynusProf p("trimmed face same parameter");
   BRepLib::SameParameter(face, tol, Standard_True);
  }
  const TopoDS_Face result = face;
  {
   LamynusProf p("trimmed face check");
   if (!BRepCheck_Analyzer(result).IsValid()) {
    throw std::runtime_error(std::string("invalid trimmed face: ") + check_report(result));
   }
  }
  // Checked just above: the snapshot does not check it again.
  return lamynus_emit_brep_snapshot(result, deflection, max_points, max_nodes, max_bytes, sink, context,
                                message, capacity, 0.3, nullptr, nullptr, false, false, nullptr, 0, true);
 } catch (const Standard_Failure& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 2;
 } catch (const std::exception& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 1;
 } catch (...) {
  if (message && capacity > 0) std::snprintf(message, capacity, "Unknown trimmed face failure");
  return 2;
 }
}
extern "C" int lamynus_occt_loft(const double* points, size_t count, const size_t* sections,
                             size_t section_count, int solid, int ruled, double deflection,
                             size_t max_points, size_t max_nodes, size_t max_bytes,
                             LamynusBrepSink sink, void* context, char* message, int capacity) {
 try {
  if (section_count < 2) throw std::invalid_argument("loft needs at least two sections");
  if (!sections) throw std::invalid_argument("loft section table");
  BRepOffsetAPI_ThruSections loft(solid != 0, ruled != 0, 1.0e-6);
  loft.CheckCompatibility(false);
  for (size_t i = 0; i < section_count; ++i) {
   const size_t offset = sections[2 * i];
   const size_t length = sections[2 * i + 1];
   if (offset + length > count) throw std::invalid_argument("loft section range");
   loft.AddWire(make_wire(points + 3 * offset, length));
  }
  loft.Build();
  if (!loft.IsDone()) throw std::runtime_error("loft build failed");
  return lamynus_emit_brep_snapshot(checked(loft.Shape(), "invalid loft"), deflection, max_points,
                                max_nodes, max_bytes, sink, context, message, capacity);
 } catch (const Standard_Failure& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 2;
 } catch (const std::exception& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 1;
 } catch (...) {
  if (message && capacity > 0) std::snprintf(message, capacity, "Unknown loft failure");
  return 2;
 }
}

extern "C" int lamynus_occt_pipe_shell(const double* spine, size_t spine_count, const double* aux,
                                  size_t aux_count, const double* points, size_t count,
                                  const size_t* sections, size_t section_count, int solid,
                                  int aux_mode, double deflection, size_t max_points,
                                  size_t max_nodes, size_t max_bytes, LamynusBrepSink sink,
                                  void* context, char* message, int capacity) {
 try {
  if (section_count < 1) throw std::invalid_argument("pipe shell needs at least one section");
  if (!sections) throw std::invalid_argument("pipe shell section table");
  BRepOffsetAPI_MakePipeShell pipe(make_open_wire(spine, spine_count));
  pipe.SetMode(false);
  if (aux_mode != 0 && aux && aux_count >= 2) {
   pipe.SetMode(make_open_wire(aux, aux_count), false, BRepFill_NoContact);
  }
  for (size_t i = 0; i < section_count; ++i) {
   const size_t offset = sections[2 * i];
   const size_t length = sections[2 * i + 1];
   if (offset + length > count) throw std::invalid_argument("pipe shell section range");
   pipe.Add(make_open_wire(points + 3 * offset, length), false, false);
  }
  pipe.Build();
  if (!pipe.IsReady()) throw std::runtime_error("pipe shell build failed");
  if (solid != 0 && !pipe.MakeSolid()) throw std::runtime_error("pipe shell solid failed");
  return lamynus_emit_brep_snapshot(checked(pipe.Shape(), "invalid pipe shell"), deflection,
                                max_points, max_nodes, max_bytes, sink, context, message,
                                capacity);
 } catch (const Standard_Failure& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 2;
 } catch (const std::exception& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 1;
 } catch (...) {
  if (message && capacity > 0) std::snprintf(message, capacity, "Unknown pipe shell failure");
  return 2;
 }
}

extern "C" int lamynus_occt_four_rail_sweep(
    const double* rails, size_t rail_count, const size_t* rail_table,
    const double* sections, size_t section_count, const size_t* section_table,
    const size_t* section_ranges, int solid, double tolerance, double deflection,
    size_t max_points, size_t max_nodes, size_t max_bytes, LamynusBrepSink sink, void* context,
    char* message, int capacity) {
 try {
  if (!rail_table || !section_table || !section_ranges)
   throw std::invalid_argument("four rail table");
  if (!std::isfinite(tolerance) || tolerance <= 0)
   throw std::invalid_argument("four rail tolerance");
  std::vector<TopoDS_Shape> patches;
  patches.reserve(4);
  for (size_t q = 0; q < 4; ++q) {
   const size_t rail_offset = rail_table[2 * q];
   const size_t rail_length = rail_table[2 * q + 1];
   const size_t next = (q + 1) % 4;
   const size_t next_offset = rail_table[2 * next];
   const size_t next_length = rail_table[2 * next + 1];
   if (rail_offset + rail_length > rail_count || next_offset + next_length > rail_count)
    throw std::invalid_argument("four rail range");
   BRepOffsetAPI_MakePipeShell pipe(make_open_wire(rails + 3 * rail_offset, rail_length));
   pipe.SetMode(false);
   pipe.SetMode(make_open_wire(rails + 3 * next_offset, next_length), false,
                BRepFill_NoContact);
   const size_t first = section_ranges[2 * q];
   const size_t count = section_ranges[2 * q + 1];
   for (size_t s = 0; s < count; ++s) {
    const size_t index = first + s;
    const size_t offset = section_table[2 * index];
    const size_t length = section_table[2 * index + 1];
    if (offset + length > section_count) throw std::invalid_argument("four rail section");
    pipe.Add(make_open_wire(sections + 3 * offset, length), false, false);
   }
   pipe.Build();
   if (!pipe.IsReady()) throw std::runtime_error("four rail patch failed");
   patches.push_back(pipe.Shape());
  }
  BRepBuilderAPI_Sewing sewing(tolerance);
  for (const auto& patch : patches) sewing.Add(patch);
  sewing.Perform();
  TopoDS_Shape sewed = sewing.SewedShape();
  if (sewed.IsNull()) throw std::runtime_error("four rail sewing failed");
  if (solid != 0) {
   // A sewn open shell stays open; the command reports a polysurface, not a solid.
   throw std::runtime_error("four rail solid is not supported");
  }
  return lamynus_emit_brep_snapshot(sewed, deflection, max_points, max_nodes, max_bytes, sink,
                                context, message, capacity);
 } catch (const Standard_Failure& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 2;
 } catch (const std::exception& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 1;
 } catch (...) {
  if (message && capacity > 0) std::snprintf(message, capacity, "Unknown four rail failure");
  return 2;
 }
}

extern "C" int lamynus_occt_surface(const double* points, size_t count, const size_t* curves,
                                size_t curve_count, double tolerance, double* deviation,
                                double deflection, size_t max_points, size_t max_nodes,
                                size_t max_bytes, LamynusBrepSink sink, void* context, char* message,
                                int capacity) {
 try {
  if (curve_count < 2 || curve_count > 4)
   throw std::invalid_argument("surface filling needs two to four boundary curves");
  if (!curves || !deviation) throw std::invalid_argument("surface filling table");
  if (!std::isfinite(tolerance) || tolerance <= 0)
   throw std::invalid_argument("surface filling tolerance");
  BRepOffsetAPI_MakeFilling filling(3, 15, 2, false, tolerance, tolerance, 0.01, 0.1, 8, 9);
  for (size_t i = 0; i < curve_count; ++i) {
   const size_t offset = curves[2 * i];
   const size_t length = curves[2 * i + 1];
   if (length < 2 || offset + length > count) throw std::invalid_argument("surface curve range");
   for (size_t j = 1; j < length; ++j) {
    const double* a = points + 3 * (offset + j - 1);
    const double* b = points + 3 * (offset + j);
    require_finite(a, 3, "surface curve point");
    require_finite(b, 3, "surface curve point");
    BRepBuilderAPI_MakeEdge edge(gp_Pnt(a[0], a[1], a[2]), gp_Pnt(b[0], b[1], b[2]));
    if (!edge.IsDone()) throw std::runtime_error("surface boundary edge");
    if (filling.Add(edge.Edge(), GeomAbs_C0, true) <= 0)
     throw std::runtime_error("surface boundary refused");
   }
  }
  filling.Build();
  if (!filling.IsDone()) throw std::runtime_error("surface filling failed");
  *deviation = filling.G0Error();
  return lamynus_emit_brep_snapshot(checked(filling.Shape(), "invalid filled surface"), deflection,
                                max_points, max_nodes, max_bytes, sink, context, message, capacity);
 } catch (const Standard_Failure& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 2;
 } catch (const std::exception& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 1;
 } catch (...) {
  if (message && capacity > 0) std::snprintf(message, capacity, "Unknown surface failure");
  return 2;
 }
}

// A pipe/tube uses exact circular sections (Geom_Circle), so the measured volume of a straight
// pipe is pi r^2 h and not a polygon approximation. The stations (origin, tangent, in-plane x) are
// computed in Rust with rotation-minimizing frames; this adapter only builds the circles and lofts
// them.
extern "C" int lamynus_occt_tube(const double* stations, size_t station_count, double radius,
                             int solid, double deflection, size_t max_points, size_t max_nodes,
                             size_t max_bytes, LamynusBrepSink sink, void* context, char* message,
                             int capacity) {
 try {
  if (!stations || station_count < 2) throw std::invalid_argument("tube needs two stations");
  require_positive(radius, "tube radius");
  BRepOffsetAPI_ThruSections tube(solid != 0, false, 1.0e-6);
  tube.CheckCompatibility(false);
  for (size_t i = 0; i < station_count; ++i) {
   const double* s = stations + 9 * i;
   require_finite(s, 9, "tube station");
   const gp_Pnt origin(s[0], s[1], s[2]);
   const gp_Dir tangent(s[3], s[4], s[5]);
   const gp_Dir x_axis(s[6], s[7], s[8]);
   const gp_Ax2 axes(origin, tangent, x_axis);
   Handle(Geom_Circle) circle = new Geom_Circle(axes, radius);
   BRepBuilderAPI_MakeEdge edge(circle);
   if (!edge.IsDone()) throw std::runtime_error("tube section edge");
   BRepBuilderAPI_MakeWire wire(edge.Edge());
   if (!wire.IsDone()) throw std::runtime_error("tube section wire");
   tube.AddWire(wire.Wire());
  }
  tube.Build();
  if (!tube.IsDone()) throw std::runtime_error("tube build failed");
  return lamynus_emit_brep_snapshot(checked(tube.Shape(), "invalid tube"), deflection, max_points,
                                max_nodes, max_bytes, sink, context, message, capacity);
 } catch (const Standard_Failure& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 2;
 } catch (const std::exception& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 1;
 } catch (...) {
  if (message && capacity > 0) std::snprintf(message, capacity, "Unknown tube failure");
  return 2;
 }
}

// The per-station radii and frames are validated and owned by Rust. This bridge
// builds exact circular sections and delegates lofting to OCCT.
extern "C" int lamynus_occt_tube_radii(const double* stations, const double* radii,
                                   size_t station_count, int solid, int ruled, double deflection,
                                   size_t max_points, size_t max_nodes, size_t max_bytes,
                                   LamynusBrepSink sink, void* context, char* message, int capacity) {
 try {
  if (!stations || !radii || station_count < 2) throw std::invalid_argument("tube needs two stations");
  BRepOffsetAPI_ThruSections tube(solid != 0, ruled != 0, 1.0e-6);
  tube.CheckCompatibility(false);
  for (size_t i = 0; i < station_count; ++i) {
   const double* s = stations + 9 * i;
   require_finite(s, 9, "tube station");
   require_positive(radii[i], "tube radius");
   const gp_Ax2 axes(gp_Pnt(s[0], s[1], s[2]), gp_Dir(s[3], s[4], s[5]), gp_Dir(s[6], s[7], s[8]));
   Handle(Geom_Circle) circle = new Geom_Circle(axes, radii[i]);
   BRepBuilderAPI_MakeEdge edge(circle);
   if (!edge.IsDone()) throw std::runtime_error("tube section edge");
   BRepBuilderAPI_MakeWire wire(edge.Edge());
   if (!wire.IsDone()) throw std::runtime_error("tube section wire");
   tube.AddWire(wire.Wire());
  }
  tube.Build();
  if (!tube.IsDone()) throw std::runtime_error("tube build failed");
  return lamynus_emit_brep_snapshot(checked(tube.Shape(), "invalid tube"), deflection, max_points,
                                max_nodes, max_bytes, sink, context, message, capacity);
 } catch (const Standard_Failure& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 2;
 } catch (const std::exception& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 1;
 } catch (...) {
  if (message && capacity > 0) std::snprintf(message, capacity, "Unknown tube failure");
  return 2;
 }
}

// OCCT adapter for an oriented hemispherical solid used to cap an existing body.
extern "C" int lamynus_occt_hemisphere(const double* frame, double radius, int forward,
                                    double deflection, size_t max_points, size_t max_nodes,
                                    size_t max_bytes, LamynusBrepSink sink, void* context,
                                    char* message, int capacity) {
 try {
  require_finite(frame, 6, "hemisphere frame");
  require_positive(radius, "hemisphere radius");
  const gp_Pnt center(frame[0], frame[1], frame[2]);
  const gp_Vec direction(frame[3], frame[4], frame[5]);
  if (direction.Magnitude() <= 1.0e-12) throw std::invalid_argument("hemisphere direction");
  const gp_Ax2 axis(center, gp_Dir(direction));
  const double half_pi = std::acos(-1.0) / 2.0;
  BRepPrimAPI_MakeSphere sphere(axis, radius, forward ? 0.0 : -half_pi, forward ? half_pi : 0.0);
  return lamynus_emit_brep_snapshot(checked(sphere.Shape(), "invalid hemisphere"), deflection,
                                max_points, max_nodes, max_bytes, sink, context, message, capacity);
 } catch (const Standard_Failure& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what()); return 2;
 } catch (const std::exception& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what()); return 1;
 } catch (...) {
  if (message && capacity > 0) std::snprintf(message, capacity, "Unknown hemisphere failure"); return 2;
 }
}

// OCCT adapter for a straight conical body with two exact hemispherical caps.
extern "C" int lamynus_occt_round_pipe(const double* endpoints, double r0, double r1,
                                    double deflection, size_t max_points, size_t max_nodes,
                                    size_t max_bytes, LamynusBrepSink sink, void* context,
                                    char* message, int capacity) {
 try {
  require_finite(endpoints, 6, "round pipe endpoints");
  require_positive(r0, "round pipe start radius");
  require_positive(r1, "round pipe end radius");
  const gp_Pnt start(endpoints[0], endpoints[1], endpoints[2]);
  const gp_Pnt end(endpoints[3], endpoints[4], endpoints[5]);
  const gp_Vec direction(start, end);
  const double length = direction.Magnitude();
  if (length <= 1.0e-6) throw std::invalid_argument("round pipe rail length");
  const gp_Dir axis(direction);
  const gp_Ax2 a0(start, axis), a1(end, axis);
  const double half_pi = std::acos(-1.0) / 2.0;
  const TopoDS_Shape body = r0 == r1 ? BRepPrimAPI_MakeCylinder(a0, r0, length).Shape()
                                    : BRepPrimAPI_MakeCone(a0, r0, r1, length).Shape();
  BRepPrimAPI_MakeSphere first(a0, r0, -half_pi, 0.0);
  BRepPrimAPI_MakeSphere last(a1, r1, 0.0, half_pi);
  BRepAlgoAPI_Fuse start_join(body, first.Shape());
  start_join.Build();
  if (!start_join.IsDone()) throw std::runtime_error("round pipe start cap union failed");
  BRepAlgoAPI_Fuse end_join(start_join.Shape(), last.Shape());
  end_join.Build();
  if (!end_join.IsDone()) throw std::runtime_error("round pipe end cap union failed");
  return lamynus_emit_brep_snapshot(checked(end_join.Shape(), "invalid round pipe"), deflection,
                                max_points, max_nodes, max_bytes, sink, context, message, capacity);
 } catch (const Standard_Failure& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 2;
 } catch (const std::exception& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 1;
 } catch (...) {
  if (message && capacity > 0) std::snprintf(message, capacity, "Unknown round pipe failure");
  return 2;
 }
}

// Circular sweep on an open polyline with mitered (right-corner) transitions.
extern "C" int lamynus_occt_pipe_miter(const double* path, size_t count, double radius,
                                    int solid, double deflection, size_t max_points,
                                    size_t max_nodes, size_t max_bytes, LamynusBrepSink sink,
                                    void* context, char* message, int capacity) {
 try {
  require_finite(path, count * 3, "pipe path");
  require_positive(radius, "pipe radius");
  if (count < 2) throw std::invalid_argument("pipe path needs two points");
  const gp_Pnt start(path[0], path[1], path[2]);
  const gp_Pnt next(path[3], path[4], path[5]);
  const gp_Ax2 axes(start, gp_Dir(gp_Vec(start, next)));
  Handle(Geom_Circle) circle = new Geom_Circle(axes, radius);
  BRepBuilderAPI_MakeEdge edge(circle);
  if (!edge.IsDone()) throw std::runtime_error("pipe profile edge failed");
  BRepBuilderAPI_MakeWire section(edge.Edge());
  if (!section.IsDone()) throw std::runtime_error("pipe profile wire failed");
  BRepOffsetAPI_MakePipeShell pipe(make_open_wire(path, count));
  pipe.SetMode(false);
  pipe.SetTransitionMode(BRepBuilderAPI_RightCorner);
  pipe.Add(section.Wire(), false, false);
  pipe.Build();
  if (!pipe.IsDone()) throw std::runtime_error("pipe sweep failed");
  if (solid != 0 && !pipe.MakeSolid()) throw std::runtime_error("pipe cap failed");
  return lamynus_emit_brep_snapshot(checked(pipe.Shape(), "invalid pipe sweep"), deflection,
                                max_points, max_nodes, max_bytes, sink, context, message, capacity);
 } catch (const Standard_Failure& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 2;
 } catch (const std::exception& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 1;
 } catch (...) {
  if (message && capacity > 0) std::snprintf(message, capacity, "Unknown pipe sweep failure");
  return 2;
 }
}

// Ring builder family (`LAMYNUS-L2-04-03`, `LAMYNUS-L3-04-03-007`): sew planar quads into one
// closed solid. Rust has already validated the sections and their winding; this adapter
// refuses anything that does not sew into exactly one closed shell with a positive volume,
// so the OCCT body and the mesh body describe the same ring.
using LamynusCancelCheck = int (*)(void*);
class LamynusSewProgress final : public Message_ProgressIndicator {
public:
 LamynusSewProgress(LamynusCancelCheck check, void* context) : check_(check), context_(context) {}
 bool canceled() const { return check_ && check_(context_) != 0; }
protected:
 bool UserBreak() override { return canceled(); }
 void Show(const Message_ProgressScope&, const bool) override {}
private:
 LamynusCancelCheck check_;
 void* context_;
};

extern "C" int lamynus_occt_sew_solid(const double* points, size_t point_count, const int32_t* quads,
                                  size_t quad_count, double tolerance, double deflection,
                                  size_t max_points, size_t max_nodes, size_t max_bytes,
                                  LamynusBrepSink sink, void* context, LamynusCancelCheck cancel, void* cancel_context,
                                  double* volume_mm3, char* message, int capacity) {
 try {
  if (!volume_mm3) throw std::invalid_argument("sew solid volume output");
  if (!points || point_count < 4) throw std::invalid_argument("sew solid needs four points");
  if (!quads || quad_count < 4) throw std::invalid_argument("sew solid needs four faces");
  require_finite(points, point_count * 3, "sew solid point");
  require_positive(tolerance, "sew tolerance");
  BRepBuilderAPI_Sewing sewing(tolerance);
  occ::handle<LamynusSewProgress> progress = new LamynusSewProgress(cancel, cancel_context);
  // A modulated section leaves a side quad slightly non-planar (the outer radius changes
  // between the two stations), and a planar face cannot be built from it. Splitting every
  // quad into two triangles keeps every face exactly planar while the surface, the volume
  // and the closed boundary stay those of the sampled sections.
  for (size_t q = 0; q < quad_count; ++q) {
   if (progress->canceled()) throw std::runtime_error("sew solid canceled");
   const int32_t* corner = quads + 4 * q;
   for (int half = 0; half < 2; ++half) {
    const int triangle[3] = {corner[0], corner[1 + half], corner[2 + half]};
    BRepBuilderAPI_MakePolygon polygon;
    for (int k = 0; k < 3; ++k) {
     if (triangle[k] < 0) throw std::invalid_argument("sew solid face index");
     const size_t vertex = static_cast<size_t>(triangle[k]);
     if (vertex >= point_count) throw std::invalid_argument("sew solid face index");
     const double* p = points + 3 * vertex;
     polygon.Add(gp_Pnt(p[0], p[1], p[2]));
    }
    polygon.Close();
    if (!polygon.IsDone()) throw std::runtime_error("sew solid face wire");
    BRepBuilderAPI_MakeFace face(polygon.Wire(), true);
    if (!face.IsDone()) throw std::runtime_error("sew solid face");
    sewing.Add(face.Face());
   }
  }
  sewing.Perform(progress->Start());
  if (progress->canceled()) throw std::runtime_error("sew solid canceled");
  const TopoDS_Shape sewn = sewing.SewedShape();
  if (sewn.IsNull()) throw std::runtime_error("sew solid produced no shape");
  size_t shells = 0;
  for (TopExp_Explorer explorer(sewn, TopAbs_SHELL); explorer.More(); explorer.Next()) ++shells;
  if (shells != 1) throw std::runtime_error("sew solid is not one shell");
  ShapeAnalysis_Shell shell_check;
  shell_check.LoadShells(sewn);
  if (shell_check.HasFreeEdges()) throw std::runtime_error("sew solid has free edges");
  TopoDS_Shell shell;
  for (TopExp_Explorer explorer(sewn, TopAbs_SHELL); explorer.More(); explorer.Next()) {
   shell = TopoDS::Shell(explorer.Current());
  }
  BRepBuilderAPI_MakeSolid solid(shell);
  if (!solid.IsDone()) throw std::runtime_error("sew solid failed");
  const TopoDS_Shape body = checked(solid.Solid(), "sew solid is not a valid solid");
  if (progress->canceled()) throw std::runtime_error("sew solid canceled");
  GProp_GProps properties;
  BRepGProp::VolumeProperties(body, properties);
  if (!std::isfinite(properties.Mass()) || !(properties.Mass() > 0.0)) throw std::runtime_error("sew solid volume");
  *volume_mm3 = properties.Mass();
  if (progress->canceled()) throw std::runtime_error("sew solid canceled");
  return lamynus_emit_brep_snapshot(body, deflection, max_points, max_nodes, max_bytes, sink, context,
                                message, capacity);
 } catch (const Standard_Failure& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 2;
 } catch (const std::exception& e) {
  if (message && capacity > 0) std::snprintf(message, capacity, "%s", e.what());
  return 1;
 } catch (...) {
  if (message && capacity > 0) std::snprintf(message, capacity, "Unknown sew solid failure");
  return 2;
 }
}

extern "C" int lamynus_occt_primitive(int kind, const double* params, size_t count, double deflection,
 size_t max_points, size_t max_nodes, size_t max_bytes, LamynusBrepSink sink, void* context, char* message, int capacity) {
 return lamynus_occt_primitive_profile(kind, params, count, deflection, 0.3, max_points, max_nodes, max_bytes, sink, context, message, capacity);
}
