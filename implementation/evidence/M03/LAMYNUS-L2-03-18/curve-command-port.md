# Curve command port status

Ported command behaviors from the FreeCAD Qt Curve/Solid controllers into the LAMYNUS Rust session.

## Solid

- Box: all modes, options, wire preview, height drag, undo, tokens, right-click 3Point.
- Sphere: all modes, FitPoints selection, full tangent constraint matrix, previews, tokens, right-click 2Point.

## Curve

| Feature | Command | Test suite |
|---|---|---|
| LAMYNUS-CURVE-001 | Polyline | `polyline` |
| LAMYNUS-CURVE-002 | Line | `session` |
| LAMYNUS-CURVE-003 | InterpCrv | `interp` |
| LAMYNUS-CURVE-004 | Rectangle | `rect` |
| LAMYNUS-CURVE-005 | Circle | `circle` |
| LAMYNUS-CURVE-006 | Ellipse | `ellipse` |
| LAMYNUS-CURVE-007 | Arc | `arc` |
| LAMYNUS-CURVE-008 | Arc_StartPoint | `arc` |
| LAMYNUS-CURVE-009 | Rebuild | `rebuild` |
| LAMYNUS-CURVE-010 | FitCrv | `fit` |
| LAMYNUS-CURVE-011 | Blend | `blend` |
| LAMYNUS-CURVE-012 | BlendCrv | `blend` |
| LAMYNUS-CURVE-013 | Crv2View | `crv2view` |
| LAMYNUS-CURVE-015 | Pull | `pull` |
| LAMYNUS-CURVE-016 | Project | `project` |
| LAMYNUS-CURVE-017 | Intersect | `intersect` |
| LAMYNUS-CURVE-018 | Offset | `offset` |
| LAMYNUS-CURVE-019 | ExtractIsocurve | `isocurve` |
| LAMYNUS-CURVE-020 | OffsetCrvOnSrf | `offset_on_surface` |
| LAMYNUS-CURVE-021 | CurveFillet | `corner_ops` |
| LAMYNUS-CURVE-022 | CurveChamfer | `corner_ops` |
| LAMYNUS-CURVE-023 | FilletCorners | `fillet_corners` |
| LAMYNUS-CURVE-024 | ApplyCrv | `apply_crv` |
| LAMYNUS-CURVE-025 | CreateUVCrv | `uv_curves` |
| LAMYNUS-CURVE-026 | CurveThroughPt | `through_points` |
| LAMYNUS-CURVE-027 | Extend | `extend_curve` |
| LAMYNUS-CURVE-028 | Polygon | `polygon` |
| LAMYNUS-CURVE-029 | Spiral | `spiral` |
| LAMYNUS-CURVE-030 | Helix | `helix` |
| LAMYNUS-CURVE-031 | CrvSeam | `crv_seam` |
| LAMYNUS-CURVE-032 | CrvStart | `crv_ends` |
| LAMYNUS-CURVE-033 | CrvEnd | `crv_ends` |
| LAMYNUS-CURVE-035 | ContinueinterpCrv | `continue_interp` |
| LAMYNUS-CURVE-036 | Divide | `divide` |
| LAMYNUS-CURVE-037 | CurveBoolean | `curve_boolean` |
| LAMYNUS-CURVE-038 | TweenCurves | `tween_curves` |
| LAMYNUS-CURVE-039 | DupBorder | `dup_border` |
| LAMYNUS-CURVE-040 | DupEdge | `wireframe` |
| LAMYNUS-CURVE-041 | ContinueCurve | `continue_curve` |
| LAMYNUS-CURVE-042 | Curve | `control_curve` |
| LAMYNUS-CURVE-043 | CrossSectionProfiles | `cross_section` |
| LAMYNUS-CURVE-044 | AngleIsocurve | `angle_isocurve` |
| LAMYNUS-CURVE-045 | Sketch | `sketch` |
| LAMYNUS-CURVE-046 | SketchOnSrf | `sketch_on_surface` |
| LAMYNUS-CURVE-047 | InterpCrvOnSrf | `interp_on_surface` |
| LAMYNUS-CURVE-048 | PolylineOnSrf | `polyline_on_surface` |
| LAMYNUS-CURVE-049 | Mesh | `mesh_curve` |
| LAMYNUS-CURVE-050 | Convert | `to_lines` |
| LAMYNUS-CURVE-051 | Section | `section` |
| LAMYNUS-CURVE-052 | Match | `blend` |
| LAMYNUS-CURVE-053 | Silhouette | `silhouette` |
| LAMYNUS-CURVE-054 | ExtractWire | `wireframe` |
| LAMYNUS-CURVE-055 | CurveSoftEdit | `curve_soft_edit` |
| LAMYNUS-CURVE-056 | ArcBlend | `arc_blend` |
| LAMYNUS-CURVE-058 | IntersectTwoSets | `intersect_two_sets` |

## Surface

- `Revolve` (LAMYNUS-SURFACE-018): profile around the CPlane normal, full 360.
- `ExtrudeSurface` (LAMYNUS-SURFACE-002): curve extrusion with `Height=`.
- `DupBorder` also handles B-Rep boundary edges through `boundary_edges`/`duplicate_brep_edge`.
- `Heightfield` (LAMYNUS-SURFACE-031): image heightfield with `File=`, `Height=`, `Size=`.
- Depth fixes: Circle Size/Vertical/preview, Rectangle Center/3Point/Vertical/Length, Ellipse MarkFoci/Deformable/CPlane, Arc CPlane/preview, Offset/ArcBlend CPlane, Polygon tokens/preview, Helix/Spiral preview.
- Circle depth: `AroundCurve` (`OnCurve=`/path pick), `FitPoints` least-squares circle + preview, `Tangent` to two lines or line+point (+ preview), `Deformable`/`Approx`/`Degree=`/`PointCount=`, size prefixes.
- Ellipse depth: `AroundCurve` (`OnCurve=`/path pick + preview), `MarkFoci` in Center mode, `Deformable`/`Approx` toggle, radius tokens.
- Rectangle depth: numeric `Width=`/`Height=` in `3Point`/`Vertical` commits with the edge frame.
- Command options exposed as UI tokens for Divide/CrvSeam/Convert/Extend/Tween/Interp/Continue/Rebuild/Fit/Offset/Project/Blend/Pull/Intersect/Isocurve/CrossSection/FilletCorners/CornerOps/SoftEdit/ExtrudeSurface/Heightfield.
- Section/Silhouette marching: zero-crossing epsilon, saddle pairing, chain head/tail extension and merge.

## Verification

- app library: 177 passed
- solid: 67 passed, 1 ignored
- circle: 28 passed
- curve/surface command suites: all listed suites passing (see `lamynus-app-regression.log`)
- clippy `lamynus-app` and `lamynus-scene`: `-D warnings` clean

## Not ported yet

- Curve Boolean union handles two closed curves, disjoint pairs, and nested outer boundaries; difference/intersection and holes are not covered.
- Curve-and-surface Match that edits the source curve.
- DupBorder/DupEdge on BRep subobjects.
- Remaining surface command families outside the existing `surface_edit` owner.
- Circle tangent against circles/arcs (current Tangent solver reads line curves only).
- Arc `Tangent`/`AroundCurve`, Circle/Ellipse start/end tangent constraints.
- Section/Silhouette contour count in coarse grids can still produce multiple chains; not yet asserted as a single closed loop.
- Ellipse deformable preview still draws the analytic ring; Circle deformable preview now samples the rebuilt NURBS.
