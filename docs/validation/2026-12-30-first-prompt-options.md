# Tùy chọn ở bước mở lệnh

Ngày 30/12/2026. Đọc cùng [kiểm tra chuột và DPI](2026-12-30-windows-mouse-dpi.md) và [kết quả hình học theo từng vị trí](2026-12-30-command-routes.md).

Thống kê 289 ô theo trang và số thứ tự trong trang, tính từ 1. Hai cột cuối ghi tên lựa chọn nội bộ ở bước mở với bản vẽ trống. Phần chữ trong lời nhắc theo thứ tự hiển thị. Phần nút phía trên CMD theo thứ tự tên trong chương trình để tiện tìm cả các tên trường của Builder. Dấu “—” nghĩa là không có mục thuộc cột tương ứng trong bước này. Tùy chọn trong bảng riêng, danh sách xổ xuống, sau khi chọn đối tượng hoặc đặt điểm tiếp theo phải kiểm theo ngữ cảnh. Mỗi lần kiểm mở một phiên mới. Xem kết quả theo từng loại nút và điều kiện đầu vào trong báo cáo.

## Curve

| Trang / ô | Mã lệnh | Trong lời nhắc | Nút phía trên CMD |
|---|---|---|---|
| 1 / 1 | `CurvePolylinePolyline` | PersistentClose | — |
| 1 / 2 | `CurveLineSingleLine` | BothSides, Normal, Angled, Vertical, FourPoint, Bisector, Perpendicular, Tangent, Extension | — |
| 1 / 3 | `CurveFreeFormInterpolatePoints` | Degree, Knots, PersistentClose, StartTangent | — |
| 1 / 4 | `CurveRectangleCornertoCorner` | 3Point, Vertical, Center, Rounded | — |
| 1 / 5 | `CurveCircleCenterRadius` | Deformable, Vertical, 2Point, 3Point, Tangent, AroundCurve, FitPoints | — |
| 1 / 6 | `CurveEllipseFromCenter` | Deformable, Vertical, Corner, Diameter, FromFoci, AroundCurve | — |
| 1 / 7 | `CurveArcCenterStartAngle` | Deformable, StartPoint, Tangent, Extension | — |
| 1 / 8 | `CurveArcStartEndDirection` | Deformable, Center, Tangent, Extension | — |
| 1 / 9 | `OthersCurveRebuild` | PointCount, Degree, DeleteInput, CurrentLayer, PreserveTangents, Preview, SelectMasterCurve | — |
| 1 / 10 | `CurveCurveEditToolsRefitToTolerance` | DeleteInput, OutputLayer, Degree, FittingTolerance | — |
| 1 / 11 | `CurveBlendCurvesBlendCurves` | Continuity1, Continuity2, AtAngle, Perpendicular | — |
| 1 / 12 | `CurveBlendCurvesBlendCrv` | Edges, Point | — |
| 1 / 13 | `CurveCurveFrom2Views` | Direction | — |
| 1 / 14 | `BuilderCrv2ViewHistory` | Full | — |
| 1 / 15 | `CurveCurveFromObjectsPullback` | Loose, DeleteInput | — |
| 1 / 16 | `CurveCurveFromObjectsProject` | Loose, DeleteInput | — |
| 1 / 17 | `CurveCurveFromObjectsIntersection` | — | — |
| 1 / 18 | `CurveOffsetCurve` | Distance, Corner, ThroughPoint, Tolerance, BothSides, InCPlane, Cap | — |
| 1 / 19 | `CurveOffsetOffsetCrvOnSrf` | ThroughPoint | — |
| 1 / 20 | `CurveCurveFromObjectsExtractIsocurve` | — | — |
| 2 / 1 | `CurveFilletCurves` | Radius, Join, Trim, ExtendArcsBy | — |
| 2 / 2 | `CurveFilletCorners` | — | — |
| 2 / 3 | `CurveChamferCurves` | Distances, Join, Trim, ExtendArcsBy | — |
| 2 / 4 | `CurveCurveFromObjectsCreateUVCurves` | — | — |
| 2 / 5 | `CurveCurveFromObjectsApplyUVCurves` | — | — |
| 2 / 6 | `CurveFreeFormThroughPoints` | Degree, CurveType, Knots | — |
| 2 / 7 | `CurveExtendCurveExtendCurve` | Type | — |
| 2 / 8 | `CurvePolygonCenterRadius` | NumSides, Mode, Edge, Star, Vertical, AroundCurve | — |
| 2 / 9 | `CurveSpiral` | Flat, Vertical, AroundCurve | — |
| 2 / 10 | `CurveHelix` | Vertical, AroundCurve | — |
| 2 / 11 | `CurvePointObjectSinglePoint` | Multiple | — |
| 2 / 12 | `CurvePointObjectMarkCurveStart` | — | — |
| 2 / 13 | `CurvePointObjectMarkCurveEnd` | — | — |
| 2 / 14 | `CurveCurveEditToolsAdjustClosedCurveSeam` | — | — |
| 2 / 15 | `CurveFreeFormContinueInterpCurve` | — | — |
| 2 / 16 | `OthersCurveDivideCurve` | — | — |
| 2 / 17 | `CurveCurveEditToolsCurveBoolean` | — | — |
| 2 / 18 | `CurveTweenCurves` | Number, MatchMethod, SampleNumber, Flip | — |
| 2 / 19 | `CurveCurveFromObjectsDuplicateEdge` | — | — |
| 2 / 20 | `CurveCurveFromObjectsDuplicateBorder` | — | — |
| 3 / 1 | `CurveFreeFormControlPoints` | Degree, PersistentClose | — |
| 3 / 2 | `CurveFreeFormContinueCurve` | — | — |
| 3 / 3 | `CurveGVExtractIsocurve` | — | — |
| 3 / 4 | `CurveCrossSectionProfiles` | — | — |
| 3 / 5 | `CurveFreeFormSketch` | Closed, Planar, OnSurface, OnMesh | — |
| 3 / 6 | `CurveFreeFormSketchonSurface` | — | — |
| 3 / 7 | `CurveFreeFormSketchonPolygonMesh` | — | — |
| 3 / 8 | `BuilderPolylineOnSurface` | — | — |
| 3 / 9 | `CurveFreeFormInterpolateonSurface` | — | — |
| 3 / 10 | `CurveConvertCurveToLines` | Output, DeleteInput, Angle, Tolerance, MinimumLength, MaximumLength | — |
| 3 / 11 | `CurveCurveFromObjectsSection` | — | — |
| 3 / 12 | `CurveCurveEditToolsMatch` | Continuity, PreserveOtherEnd, AverageCurves, Join, Merge | — |
| 3 / 13 | `CurveCurveFromObjectsSilhouette` | — | — |
| 3 / 14 | `CurveCurveFromObjectsExtractWireframe` | — | — |
| 3 / 15 | `CurveCurveEditToolsSoftEdit` | Distance, Copy, FixEnds | — |
| 3 / 16 | `CurveOffsetOffsetCrvNormalToSurface` | — | — |
| 3 / 17 | `CurveBlendCurvesArcBlend` | AlternateSolution, RadiusDifference, Join | — |
| 3 / 18 | `CurveCurveFromObjectsIntersectTwoSets` | — | — |
| 3 / 19 | `CurveMeanCurve` | AdjustCurveDirections | — |

## Surface

| Trang / ô | Mã lệnh | Trong lời nhắc | Nút phía trên CMD |
|---|---|---|---|
| 1 / 1 | `SurfaceSweepSweep1Rail` | — | — |
| 1 / 2 | `SurfaceSweepSweep2Rails` | — | — |
| 1 / 3 | `SurfaceSweepProfileSweep` | — | — |
| 1 / 4 | `SurfacePlanarCurves` | — | — |
| 1 / 5 | `SurfacePlaneCornertoCorner` | Deformable, 3Point, Vertical, Center | — |
| 1 / 6 | `OthersSurfaceRebuild` | — | — |
| 1 / 7 | `SurfaceBlendSurface` | — | — |
| 1 / 8 | `SurfaceVariableFilletBlendChamferVariableBlendSurfaces` | Radius | — |
| 1 / 9 | `SurfaceLoft` | — | — |
| 1 / 10 | `SurfaceCurveNetwork` | — | — |
| 1 / 11 | `SurfaceSurfaceEditToolsShrinkTrimmedSurface` | — | — |
| 1 / 12 | `SurfacePatch` | — | — |
| 1 / 13 | `SurfaceEdgeCurves` | — | — |
| 1 / 14 | `SurfaceSurfaceEditToolsUntrim` | KeepTrimObjects | — |
| 1 / 15 | `SurfaceGVDExtrudeAll` | BothSides, Solid, DeleteInput | — |
| 1 / 16 | `SurfaceRevolve` | StartAngle, FullCircle, Deformable, PointCount, SplitAtTangents, DeleteInput | — |
| 1 / 17 | `SurfaceRailRevolve` | ScaleHeight | — |
| 1 / 18 | `BuilderFourProfileSweep` | — | — |
| 1 / 19 | `SurfaceSweepSweepMultiRail` | — | — |
| 1 / 20 | `SurfaceTweenSurfaces` | NumberOfSurfaces, MatchMethod, SampleNumber | — |
| 2 / 1 | `SurfaceFilletSurfaces` | Radius, Extend, Trim, Split | — |
| 2 / 2 | `SurfaceVariableFilletBlendChamferVariableFilletSurfaces` | Radius | — |
| 2 / 3 | `SurfaceChamferSurfaces` | Distances, Extend, Trim, Split | — |
| 2 / 4 | `SurfaceVariableFilletBlendChamferVariableChamferSurfaces` | Distance | — |
| 2 / 5 | `SurfaceOffsetSurface` | FlipAll, Loose, Tolerance, BothSides, DeleteInput, Distance | — |
| 2 / 6 | `SurfaceVariableOffsetSurface` | — | — |
| 2 / 7 | `SurfaceSurfaceEditToolsMerge` | Smooth, Tolerance, RoundnessFactor | — |
| 2 / 8 | `SurfaceSurfaceEditToolsMatch` | — | — |
| 2 / 9 | `SurfaceDrape` | — | — |
| 2 / 10 | `SurfaceHeightfieldfromImage` | — | — |
| 2 / 11 | `SurfaceSurfaceEditToolsSplitatIsocurve` | — | — |
| 2 / 12 | `SurfaceExtendSurface` | Type | — |
| 2 / 13 | `SurfaceExtrudeCurveNormalToSurface` | Direction | — |
| 2 / 14 | `SurfaceUnrollDevelopableSrf` | — | — |
| 2 / 15 | `SurfaceSmash` | — | — |
| 2 / 16 | `SurfaceSurfaceEditToolsSoftEdit` | DirConstraint, UDistance, VDistance, FixEdges, Copy | — |
| 2 / 17 | `SurfacePlaneCuttingPlane` | — | — |
| 2 / 18 | `SurfaceSurfaceEditToolsAdjustClosedSurfaceSeam` | Direction | — |
| 2 / 19 | `SurfaceSurfaceEditToolsSetSurfaceTangent` | — | — |
| 2 / 20 | `SurfaceSurfaceEditToolsRefittoTolerance` | — | — |

## Solid

| Trang / ô | Mã lệnh | Trong lời nhắc | Nút phía trên CMD |
|---|---|---|---|
| 1 / 1 | `SolidUnion` | DeleteInput, Undo, Cancel | — |
| 1 / 2 | `SolidDifference` | DeleteInput, Undo, Cancel | — |
| 1 / 3 | `SolidIntersection` | DeleteInput, Undo, Cancel | — |
| 1 / 4 | `SolidBooleanTwoObjects` | Union, Difference, ReverseDifference, Intersection, InversionIntersection, Next, DeleteInput, Undo, Cancel | — |
| 1 / 5 | `SolidCapPlanarHoles` | Undo, Cancel | — |
| 1 / 6 | `SolidExtractSurface` | Copy, OutputLayer, Undo, Cancel | — |
| 1 / 7 | `SolidFilletEdgeFilletEdge` | NextRadius, ShowRadius, Undo, Cancel | — |
| 1 / 8 | `SolidText` | — | text_bold, text_create, text_depth, text_fillet, text_font, text_font_other, text_height, text_italic, text_small_caps, text_small_caps_size, text_spacing, text_string |
| 1 / 9 | `SolidExtrudePlanarCurveStraight` | — | — |
| 1 / 10 | `SolidGVDAllExtrude` | — | — |
| 1 / 11 | `SolidPipe` | ShapeBlending=Global, ShapeBlending=Local, Cap, Diameter, Thick, Multiple, ChainEdges, Undo, Cancel | — |
| 1 / 12 | `SolidBoxCornertoCornerHeight` | Diagonal, 3Point, Vertical, Center | — |
| 1 / 13 | `SolidSphereCenterRadius` | 2Point, 3Point, 4Point, Vertical, AroundCurve, FitPoints, Tangent, Cancel | — |
| 1 / 14 | `SolidEllipsoidFromCenter` | Diameter, Corner, AroundCurve, FromFoci, Undo, Cancel | — |
| 1 / 15 | `SolidTorus` | 2Point, 3Point, Vertical, AroundCurve, Undo, Cancel | — |
| 1 / 16 | `SolidCylinder` | Tangent, FitPoints, AroundCurve, 3Point, 2Point, Solid, Diameter, Undo, Cancel | — |
| 1 / 17 | `SolidTube` | Tangent, AroundCurve, FitPoints, 3Point, 2Point, BothSides, Diameter, Undo, Cancel | — |
| 1 / 18 | `SolidPyramid` | Circumscribed, Star, Edge, AroundCurve, NumSides, Solid, Undo, Cancel | — |
| 1 / 19 | `SolidCone` | Tangent, FitPoints, AroundCurve, 3Point, 2Point, Solid, Diameter, Undo, Cancel | — |
| 1 / 20 | `SolidTruncatedCone` | Tangent, AroundCurve, FitPoints, 2Point, 3Point, Solid, Diameter, Undo, Cancel | — |
| 2 / 1 | `SolidBoss` | Undo, Cancel | — |
| 2 / 2 | `SolidRib` | — | Distance, DraftAngle, Mode, Offset |
| 2 / 3 | `SolidSlab` | — | BothSides, Distance, ThroughPoint |
| 2 / 4 | `SolidSolidEditToolsHolesMakeHole` | — | BothSides, DeleteInput, Direction |
| 2 / 5 | `SolidSolidEditToolsHolesArrayHole` | — | Rectangular, UseASpacing |
| 2 / 6 | `SolidSolidEditToolsHolesArrayHolePolar` | — | — |
| 2 / 7 | `SolidSolidEditToolsHolesMoveHole` | — | Copy |
| 2 / 8 | `SolidSolidEditToolsFacesMoveFace` | — | DeleteBoundary, DirectionConstraint |
| 2 / 9 | `SolidShell` | Thickness, Undo, Cancel | — |
| 2 / 10 | `SolidPtOn` | — | — |
| 2 / 11 | `SolidBooleanSplit` | DeleteInput, Undo, Cancel | — |
| 2 / 12 | `SolidCreateSolid` | DeleteInput, Undo, Cancel | — |
| 2 / 13 | `SolidGVDMultiPipe` | ShapeBlending=Global, ShapeBlending=Local, Cap, Diameter, Thick, Multiple, ChainEdges, Undo, Cancel | — |
| 2 / 14 | `SolidBoxDiagonal` | Diagonal, 3Point, Vertical, Center | — |
| 2 / 15 | `SolidBox3PointsHeight` | Diagonal, 3Point, Vertical, Center | — |
| 2 / 16 | `SolidBoxVerticalBase` | Diagonal, 3Point, Vertical, Center | — |
| 2 / 17 | `SolidBoxCenterofBaseCornerHeight` | Diagonal, 3Point, Vertical, Center | — |
| 2 / 18 | `SolidSphere2Points` | Center, 3Point, 4Point, Vertical, AroundCurve, FitPoints, Tangent, Cancel | — |
| 2 / 19 | `SolidSphere3Points` | Center, 2Point, 4Point, Vertical, AroundCurve, FitPoints, Tangent, Cancel | — |
| 2 / 20 | `SolidSphere4Points` | Center, 2Point, 3Point, Vertical, AroundCurve, FitPoints, Tangent, Cancel | — |
| 3 / 1 | `SolidSphereAroundCurve` | Center, 2Point, 3Point, 4Point, Vertical, FitPoints, Tangent, Cancel | — |
| 3 / 2 | `SolidSphereTangenttoCurves` | Point, Undo, Cancel | — |
| 3 / 3 | `SolidSphereFitSpheretoPoints` | Center, 2Point, 3Point, 4Point, Vertical, AroundCurve, Tangent, Cancel | — |

## Transform

| Trang / ô | Mã lệnh | Trong lời nhắc | Nút phía trên CMD |
|---|---|---|---|
| 1 / 1 | `TransformScaleScale3D` | — | Copy |
| 1 / 2 | `TransformScaleScale2D` | — | Copy |
| 1 / 3 | `TransformScaleScale1D` | — | Copy |
| 1 / 4 | `TransformScaleNonUniformScale` | — | Copy |
| 1 / 5 | `TransformOrient2Points` | — | Copy, Scale |
| 1 / 6 | `TransformOrient3Points` | — | Copy, Scale |
| 1 / 7 | `TransformRotate3D` | — | Copy |
| 1 / 8 | `TransformBend` | — | Symmetric |
| 1 / 9 | `TransformArrayPolar` | — | Origin |
| 1 / 10 | `TransformProjecttoCPlane` | — | — |
| 1 / 11 | `gvSmartFlow` | — | Stretch |
| 1 / 12 | `gvSmartFlowRigid` | — | Stretch |
| 1 / 13 | `gvSmartFlowBreak` | — | — |
| 1 / 14 | `gvSmartFlowPullDownCurves` | — | — |
| 1 / 15 | `TransformSmartPattern` | — | Orient |
| 1 / 16 | `TransformOrientOnSurface` | — | — |
| 1 / 17 | `TransformOrientPerpendiculartoCurve` | — | — |
| 1 / 18 | `TransformSymmetry` | — | Axis |
| 1 / 19 | `TransformSolidPtOn` | — | — |
| 1 / 20 | `TransformCageEditingCageEdit` | — | — |
| 2 / 1 | `TransformArrayAlongCurve` | — | Orient |
| 2 / 2 | `TransformArrayArrayLinear` | — | — |
| 2 / 3 | `TransformArrayAlongSurface` | — | — |
| 2 / 4 | `TransformArrayAlongCurveonSurface` | — | — |
| 2 / 5 | `TransformArrayRectangular` | — | — |
| 2 / 6 | `TransformFlowAlongCurve` | — | Rigid, Stretch |
| 2 / 7 | `TransformFlowAlongSurface` | — | — |
| 2 / 8 | `TransformSplop` | — | — |
| 2 / 9 | `TransformSetPoints` | — | X, Y, Z |
| 2 / 10 | `TransformScaleScaleByPlane` | — | Copy |
| 2 / 11 | `TransformStretch` | — | — |
| 2 / 12 | `TransformTaper` | — | Flat, Infinite |
| 2 / 13 | `TransformShear` | — | Copy |
| 2 / 14 | `TransformTwist` | — | — |
| 2 / 15 | `TransformMaelstrom` | — | — |
| 2 / 16 | `BuilderMakeDownFacing` | — | — |
| 2 / 17 | `TransformOrientRemaptoCPlane` | — | Copy |
| 2 / 18 | `TransformMoveUVN` | — | Copy |
| 2 / 19 | `TransformSoftMove` | — | — |
| 2 / 20 | `TransformCageEditingCreateCage` | — | — |

## Builder

| Trang / ô | Mã lệnh | Trong lời nhắc | Nút phía trên CMD |
|---|---|---|---|
| 1 / 1 | `BuilderEternity` | — | et_band, et_channel, et_channel_depth, et_culet_to_finger, et_cut, et_edge_profile, et_extra_height, et_material, et_ring_size, et_size_system, et_sizes, et_spacing, et_width |
| 1 / 2 | `BuilderSignet` | — | sg_bottom_cut_angle, sg_bottom_length_scale, sg_bottom_thickness, sg_bottom_width, sg_bottom_width_scale, sg_cut_bottom, sg_edge_profile, sg_mode, sg_ring_size, sg_shank_thickness, sg_size_system, sg_top_length, sg_top_profile, sg_top_thickness, sg_top_width |
| 1 / 3 | `TSClaySignetRing` | — | cls_bottom_thickness, cls_bottom_width, cls_corner_depth, cls_corner_width, cls_diameter, cls_middle_thickness, cls_middle_width, cls_seal_depth, cls_seal_width, cls_shoulder_thickness, cls_shoulder_width, cls_size, cls_top_thickness, cls_top_width |
| 1 / 4 | `TSClayRing` | — | clr_bottom_height, clr_bottom_width, clr_diameter, clr_inner_segments, clr_left_segments, clr_middle_height, clr_middle_width, clr_outer_segments, clr_right_segments, clr_segments, clr_size, clr_top_height, clr_top_width |
| 1 / 5 | `TextOnCurve` | — | toc_align, toc_angle, toc_bold, toc_both_sides, toc_end_frac, toc_extrusion, toc_facing, toc_font, toc_font_other, toc_height, toc_italic, toc_mirror_x, toc_mirror_y, toc_orientation, toc_spacing, toc_start_frac, toc_text |
| 1 / 6 | `BuilderRaised` | — | rb_bold, rb_center_text, rb_edge_offset, rb_font, rb_font_other, rb_height, rb_italic, rb_pick_surface, rb_raised_height, rb_ring_size, rb_shank_profile, rb_show_guide, rb_size_system, rb_text, rb_text_profile, rb_width |
| 1 / 7 | `BuilderAwardRingBuilder` | — | aw_bevel, aw_bevel_height, aw_inner_rail, aw_inner_x, aw_inner_y, aw_inner_z, aw_outer_rail, aw_x, aw_y, aw_z, aw_z_offset |
| 1 / 8 | `Builder_Rope` | — | rope_cap, rope_ring, rope_spacing, rope_strands, rope_twists, rope_wire |
| 1 / 9 | `BuilderJump` | — | jr_profile, jr_rail_height, jr_rail_profile, jr_rail_width, jr_shape, jr_width, jr_wire |
| 1 / 10 | `BuilderFreeFormKnot` | — | ffk_height, ffk_keep_curve, ffk_knot_height, ffk_nurbs, ffk_pass, ffk_show_split, ffk_spacing, ffk_width |
| 1 / 11 | `BuilderKnot` | — | knot_cap_height, knot_center, knot_columns, knot_corner_angle, knot_corner_scale, knot_cross_cap_height, knot_cross_height, knot_height, knot_nurbs, knot_pass, knot_rows, knot_size_x, knot_size_y, knot_width |
| 1 / 12 | `BuilderPatternBuilder` | — | pat_auto_split_triangles, pat_mirror, pat_pattern, pat_show_triangles, pat_size, pat_x_repeat, pat_x_scale, pat_y_repeat, pat_y_scale |
| 1 / 13 | `BuilderNautilusBuilder` | — | nau_amount, nau_chambers, nau_flip, nau_length, nau_mode, nau_radius, nau_rotation, nau_shrink, nau_spiral_curve |
| 1 / 14 | `BuilderMillWork` | — | mw_depth, mw_mode, mw_shape, mw_size, mw_spacing |
| 1 / 15 | `BuilderMillArea` | — | mla_fixture_x, mla_fixture_y, mla_mode |
| 1 / 16 | `BuilderMillWorkC` | — | mw_depth, mw_length, mw_mode, mw_size, mw_spacing |
| 1 / 17 | `BuilderBailCreator` | — | bl_depth, bl_height, bl_pinch, bl_profile, bl_style, bl_thickness, bl_top_width, bl_width |
| 1 / 18 | `BuilderGallery` | — | gl_direction, gl_hole_length, gl_hole_size, gl_margin, gl_pattern, gl_ring_size, gl_rotation, gl_size_system, gl_spacing, gl_stagger, gl_thickness |
| 1 / 19 | `BuilderBailCreator` | — | bl_depth, bl_height, bl_pinch, bl_profile, bl_style, bl_thickness, bl_top_width, bl_width |
| 1 / 20 | `BuilderGallery` | — | gl_direction, gl_hole_length, gl_hole_size, gl_margin, gl_pattern, gl_ring_size, gl_rotation, gl_size_system, gl_spacing, gl_stagger, gl_thickness |

## Tools

| Trang / ô | Mã lệnh | Trong lời nhắc | Nút phía trên CMD |
|---|---|---|---|
| 1 / 1 | `BuilderRingRail` | SizeSystem, RingSize, CenterX, CenterY, CenterZ, Shape | — |
| 1 / 2 | `BuilderProfilePlacer` | Mode, SizeSystem, RingSize, Shape, Count, TopWidth, TopHeight, SideWidth, SideHeight, BottomWidth, BottomHeight, Tilt, Twist, Roll, XOffset, YOffset, Orientation, AddedStations, ZOffset | — |
| 1 / 3 | `BuilderOutsideRingRail` | SizeSystem, RingSize, Shape, TopThickness, SideThickness, BottomThickness, Lock | — |
| 1 / 4 | `BuilderCustomRail` | Mirror, Rotate, RingSizeRef, RingWidthRef, SplitHalves, DeleteCurves | — |
| 1 / 5 | `BuilderFourProfile` | Shape, Position, RotateZ, RotateY, Count, CreateSweep, DeleteCurves, ExtraPositions | — |
| 1 / 6 | `BuilderMetalWeights` | — | — |
| 1 / 7 | `BuilderResize` | SizeSystem, RingSize, Sizes, Spacing, ProtectHead, Symmetrical, LeftAngle, TransitionAngle, KeepOriginal, ManualSize | — |
| 1 / 8 | `BuilderSurfacePullback` | Mode, DropDepth, BevelEdge, KeepOriginal | — |
| 1 / 9 | `gvSmartTarget` | Handle | — |
| 1 / 10 | `gvSmartTargetAdd` | Handle | — |
| 1 / 11 | `gvSmartTargetOnCrvEnd` | Handle | — |
| 1 / 12 | `gvSmartBlend` | Bulge | — |
| 1 / 13 | `gvSmartMSR` | — | — |
| 1 / 14 | `gvJoinHistory` | — | — |
| 1 / 15 | `BuilderImageTrace` | File, Width, Threshold, Smooth, Invert, Blur, Despeckle | — |
| 1 / 16 | `BuilderObjectChecker` | — | — |
| 1 / 17 | `BuilderMeshRepair` | Mode, Preset, SmoothIters, Simplify, Tolerance, DeleteInput | — |
| 1 / 18 | `Builder3dPrinting` | SupportType, AutoSupports, OverhangAngle, DensitySpacing, TipDiameter, Diameter, Length, Base, BaseShape, BaseThickness, MirrorX, MirrorY, AutoRepair, ManualPoints | — |
| 1 / 19 | `BuilderProfile` | Shape, Width, Height, Fit, Origin | — |
| 1 / 20 | `BuilderProfileMerge` | — | — |
| 2 / 1 | `BuilderProfileEndCap` | Amount, Flip | — |
| 2 / 2 | `BuilderCustomRailAdvanced` | Mirror, Rotate, RingSizeRef, RingWidthRef, DeleteCurves, SideBlend | — |
| 2 / 3 | `BuilderObjectOnCrv` | Mode, Count, EndScale, Rotation, Direction, GemTops, StartPosition, EndPosition, Roll, ZOffset, StartScale, Mirror, Flip | — |
| 2 / 4 | `BuilderSurfaceInset` | Length, Inset, Mode, Angle, Tolerance, Splits, Surface, Direction | — |
| 2 / 5 | `BuilderMeshReducer` | Percent, Delete | — |
| 2 / 6 | `BuilderMesh` | Lines, MaintainZ | — |
| 2 / 7 | `BuilderCurveTransformTool` | Hold, Bend, Angle, Scale, Mirror, Straighten, Blend | — |
| 2 / 8 | `BuilderCenterLine` | MeanOnly | — |
| 2 / 9 | `BuilderBooleanBuilder` | Mode, KeepCutters, OneByOne | — |

## Gems

| Trang / ô | Mã lệnh | Trong lời nhắc | Nút phía trên CMD |
|---|---|---|---|
| 1 / 1 | `BuilderGemLoader` | Shape, Cut, Size, Length, Width, Depth, Origin, Material, BRep, OnSurface, Enter, Cancel | — |
| 1 / 2 | `BuilderGemOnCrv` | Size, Spacing, Start, End, Count, CuletDir, ShowProngs, ProngMode, Enter, Cancel | — |
| 1 / 3 | `BuilderGemOnCrvAdvanced` | Size, Spacing, Start, End, Count, CuletDir, Mirror, Close, Reset, Enter, Cancel | — |
| 1 / 4 | `BuilderGemCountOnCrv` | Size, Spacing, Start, End, Count, CuletDir, Mirror, Close, Reset, Enter, Cancel | — |
| 1 / 5 | `BuilderGemListOnCrv` | Size, Spacing, Start, End, Count, CuletDir, Mirror, Close, Reset, Enter, Cancel | — |
| 1 / 6 | `BuilderGemOnCrvMulti` | Size, Spacing, Start, End, Count, CuletDir, Mirror, Close, Reset, Enter, Cancel | — |
| 1 / 7 | `BuilderGemProfile` | Width, Height, Add, Reset, Enter, Cancel | — |
| 1 / 8 | `BuilderGemGuides` | BezelProfile, ProngPoints, Culet, North, Reset, Enter, Cancel | — |
| 1 / 9 | `BuilderOrientToGem` | ScaleToGem, Apply, Cancel | — |
| 1 / 10 | `BuilderHalo` | Length, Width, Spacing, Count, FromCenter, Height, Angle, Metal, ProngsMeshed, BRep, Reset, Apply, Cancel | — |
| 1 / 11 | `BuilderGemOnSurface` | Size, Spacing, Angle, VerticalOffset, Flip, Reset, Enter, Cancel | — |
| 1 / 12 | `BuilderCustomGem` | Cut, Facets, CrownAngle, CrownHeight, PavilionDepth, Origin, Material, BRep, Enter, Cancel | — |
| 1 / 13 | `BuilderEmerald` | Length, Width, Depth, Girdle, Origin, Material, BRep, Reset, Enter, Cancel | — |
| 1 / 14 | `BuilderBaguette` | Length, Width, Depth, Girdle, Origin, Material, BRep, Reset, Enter, Cancel | — |
| 1 / 15 | `BuilderTaperBagChannel` | Length, Width, Spacing, Taper, Banking, Flip, BRep, Reset, Lengths, Aspect, Angles, ChangeStart, Apply, Cancel | — |
| 1 / 16 | `BuilderTaperBagBetweenTwoCurves` | Length, Width, Spacing, Taper, Banking, Flip, BRep, Reset, Apply, Cancel | — |
| 1 / 17 | `BuilderGemBetweenTwoCurves` | Length, Width, Spacing, Taper, Banking, Flip, BRep, Reset, Apply, Cancel | — |
| 1 / 18 | `BuilderClusterBuilderOld` | Length, Width, Count, XY, Z, Start, Bezels, AddGems, AddBezels, AddProngs, SelectStage, UndoStage, EdgeProfile, BezelHeightPercent, BezelDiameterPercent, GirdleDistance, Prongs, BRep, Reset, Apply, Cancel | — |
| 1 / 19 | `BuilderGemReporter` | Density, File, Apply, Cancel | — |
| 1 / 20 | `BuilderGemMap` | File, Apply, Cancel | — |
| 2 / 1 | `BuilderPaveDialog` | Pattern, Base, Min, Max, Spacing, Count, Flip, Reset, Apply, Cancel | — |
| 2 / 2 | `BuilderPaveBuilder` | Pattern, Base, Min, Max, Spacing, Count, Flip, Reset, Apply, Cancel | — |
| 2 / 3 | `BuilderPaveAzureBuilder` | Depth, Size, Through, Seat, Reset, Apply, Cancel | — |
| 2 / 4 | `BuilderPaveProngBuilder` | Height, Drop, Fillet, Taper, Shared, Unshared, Reset, Apply, Cancel | — |
| 2 / 5 | `BuilderGemSprings` | Spacing, Iterations, Strength, Resize, Reset, Apply, Cancel | — |
| 2 / 6 | `BuilderGemFollow` | NorthAxis, Z, Enter, Cancel | — |
| 2 / 7 | `BuilderGemControl` | Cut, Shape, Size, Material, Apply, Cancel | — |
| 2 / 8 | `OthersMatchAttributes` | Mask, Apply, Cancel | — |
| 2 / 9 | `OthersSaveStyle` | Name, Feature, Apply, Cancel | — |
| 2 / 10 | `OthersLoadStyle` | Name, File, Apply, Cancel | — |
| 2 / 11 | `BuilderGVDGemFlow` | Copy, Rigid, Stretch, Enter, Cancel | — |
| 2 / 12 | `BuilderGVDGemSplop` | Copy, Rigid, ReferenceRadius, TargetRadius, Enter, Cancel | — |
| 2 / 13 | `BuilderPaveSphere` | Radius, Size, Count, Removal, Reset, Apply, Cancel | — |
| 2 / 14 | `BuilderGemUpdate` | Apply, Cancel | — |
| 2 / 15 | `BuilderGemPositioner` | Move, Rotate, Scale, Duplicate, +, Enter, Cancel | — |

## Setting

| Trang / ô | Mã lệnh | Trong lời nhắc | Nút phía trên CMD |
|---|---|---|---|
| 1 / 1 | `BuilderHead` | — | head_angle, head_count, head_depth, head_height, head_prong, head_rail, head_rails, head_taper |
| 1 / 2 | `BuilderBezel` | — | bezel_angle, bezel_base_thickness, bezel_height, bezel_lip, bezel_placement, bezel_seat, bezel_thickness |
| 1 / 3 | `TSClayBezel` | — | sdb_angle, sdb_base, sdb_boolean, sdb_dome_height, sdb_height, sdb_lip, sdb_placement, sdb_scale, sdb_seat_angle, sdb_seat_length, sdb_top |
| 1 / 4 | `BuilderPullToRail` | — | ptr_gap, ptr_zone |
| 1 / 5 | `BuilderBezelCutter` | Count, Depth, Offset, Angle, Boolean, Preserve, Surface, Reset, Apply | — |
| 1 / 6 | `BuilderProngAdder` | Mode, Diameter, Height, Drop, Nudge, Fillet, Taper, Rotate, Ends, Spacing, Reset, Enter, Cancel | — |
| 1 / 7 | `BuilderProngEditor` | Diameter, Height, Drop, Nudge, Fillet, Taper, Rotate, Angle, AddProng, Reset, Enter, Cancel | — |
| 1 / 8 | `BuilderProngOnSurface` | Diameter, Height, Drop, Fillet, Taper, Rotate, Flip, UV, Keys, Reset, Enter, Cancel | — |
| 1 / 9 | `BuilderBeadOnSurface` | — | bos_angle, bos_copy, bos_curve, bos_flip, bos_mode, bos_size, bos_vertical_offset |
| 1 / 10 | `BuilderMetalPiece` | — | metal_depth, metal_floor, metal_gap, metal_height, metal_mode, metal_wall |
| 1 / 11 | `BuilderBeadOnCrv` | — | bead_end, bead_size, bead_spacing, bead_start, bead_zoffset |
| 1 / 12 | `BuilderChannelBorderCurve` | — | cbc_offset |

## Cutters

| Trang / ô | Mã lệnh | Trong lời nhắc | Nút phía trên CMD |
|---|---|---|---|
| 1 / 1 | `BuilderGemCutter` | — | cutter_z_offset, girdle_scale, girdle_width, lower_depth, lower_taper, seat_size, top_height |
| 1 / 2 | `BuilderGemCutterLibrary` | — | lib_scale_xy, lib_scale_z, lib_style |
| 1 / 3 | `BuilderChannelBuilder` | — | ch_bottom, ch_extension, ch_top, ch_width, ch_zoffset |
| 1 / 4 | `BuilderMicroProngCutter` | — | mp_depth, mp_height, mp_overlap, mp_width |
| 1 / 5 | `BuilderBrightCutChannel` | — | bcc_width, ch_bottom, ch_extension, ch_top, ch_zoffset |
| 1 / 6 | `BuilderBrightCutter` | — | bc_depth, bc_extension, bc_height, bc_offset, bc_width |
| 1 / 7 | `BuilderBezelCutter` | Count, Depth, Offset, Angle, Boolean, Preserve, Surface, Reset, Apply | — |
| 1 / 8 | `OthersCuttoFingerRail` | — | ftr_length |
| 1 / 9 | `BuilderPlaneandCubeCutters` | — | cube_mode, cube_x, cube_y, cube_z |
| 1 / 10 | `BuilderQuadFlip` | — | — |
| 1 / 11 | `BuilderBooleanBuilder` | Mode, KeepCutters, OneByOne | — |
