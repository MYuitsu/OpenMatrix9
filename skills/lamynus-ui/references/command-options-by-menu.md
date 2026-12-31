# Options by menu — Matrix reference and verified Lamynus state

Use this file when a command in one of the twelve menus is changed. It is the per-command locator for the per-L3 Matrix reference texts (`Lamynus_Milestones/**/L3-*/reference/text`, book 1/2/addendum). Read it together with [command-option-visibility.md](command-option-visibility.md), which holds the stage rules, the workflow and the conflict policy.

The manual pages are two-column, so an automatic transcript can interleave the neighbouring command (the reference text for Circle p138, for example, starts with Rectangle's Rounded section). Rows below are therefore marked as:

- **verified** — option set and stage rules were read and exercised in Lamynus (tests in `docs/validation/2026-11-02-command-option-visibility.md` and `docs/validation/2026-11-02-matrix-command-prompts.md`);
- **auto** — words were extracted automatically from the reference text and MUST be re-read in the page before a provider change;
- **pending** — no reference section was matched automatically; search the L3 refs for the quoted command name.

The Lamynus start column lists the tokens the command publishes at its first prompt in a headless run; `-` means the command needs a selection or argument before it starts.

## Art (0 commands)

The Art menu icons exist in `menu_catalog::ART`, but this build maps no command-line
command for them (`assets/features.json` has no `command` for `LAMYNUS-ART-*` except
`SaveScreenAreaAsHeightfield`, which is listed under Render/Tools). Treat Art as
icon/menu-only until a command mapping exists.

## Builder (5 commands)

- `gvEternity` — pending. [ref p117, L3-001 - Eternity Band Builder] Lamynus start: -.
- `gvSignet` — pending. [ref p117, L3-001 - Eternity Band Builder] Lamynus start: -.
- `ClaySignetRing` — pending. [ref p24, L3-001 - Clayoo Ring Builder] Lamynus start: -.
- `gvBuilderRaisedBand` — pending. [ref p123, L3-003 - Raised Band Builder] Lamynus start: -.
- `gvNatBuiler` — pending. [ref p131, L3-004 - Nautilus Builder] Lamynus start: -.

## Curve (55 commands)

- `Polyline` — **verified**: PersistentClose, Mode=Line/Arc, Helpers; Close after 3 points; Length only in Line mode; Direction/Center only in Arc mode. [Matrix p122-123] Stage: start: PersistentClose/Mode/Helpers; after the first point: Length/Undo; after 3 points: Close; Arc mode swaps Length for Direction/Center. Lamynus start: PersistentClose, Mode, Helpers.
- `Line` — **verified**: BothSides; a bare number at the end prompt is the length. [Matrix p123-125] Stage: BothSides before the first point; after it the end point is picked or a length is typed (`Length=` stays a typed alias). Matrix also lists Normal/Angled/Vertical/FourPoint/Bisector/Perpendicular/Tangent/Extension (not implemented). Lamynus start: BothSides.
- `InterpCrv` — auto: PersistentClose, Degree, Start Tangent, Uniform, Chord, End Tangent, SqrtChrd, Close, Vertical, Sharp, Undo, Center. [ref p135, L3-001 - Line Polyline Point Creation] Lamynus start: Degree, Cancel.
- `Rectangle` — **verified**: 3Point, Vertical, Center; Length after the first corner; square by Shift. [Matrix p127] Stage: modes before the first corner; `Length`/`Undo` after it; holding Shift while picking the corner makes it square (no Square option; typed `Square` stays a hidden alias). Matrix `Rounded` (Arc/Conic) remains open. Lamynus start: Vertical, 3Point, Center, Cancel.
- `Circle` — **verified**: Deformable, Vertical, 2Point, 3Point, Tangent, AroundCurve, FitPoints; after the center: Radius, Orientation, Diameter, Circumference, Area. [Matrix p128-130] Stage: seven mode words at the center prompt; after the center the other measures + Orientation; 3Point+Radius and Tangent FromFirstPoint still open. Lamynus start: Deformable, Vertical, 2Point, 3Point, Tangent, AroundCurve, FitPoints.
- `Ellipse` — **verified**: Deformable, PointCount, Vertical, Corner, Diameter, FromFoci, MarkFoci, AroundCurve. [Matrix p130-131] Stage: modes only before the first input; current mode is the prompt; Approx is a typed alias only. Lamynus start: Corner, Diameter, Vertical, FromFoci, AroundCurve, Deformable, Cancel.
- `Arc` — **verified**: 3Point, Center, StartPoint; Center adds Radius/Diameter. [Matrix p132-134] Stage: modes only before the first point; Radius/Diameter only in Center mode; Matrix: center-based default with StartPoint/Tangent/Extension (pending). Lamynus start: Center, StartPoint, Cancel.
- `Arc_StartPoint` — pending. [ref p144, L3-002 - Circle Arc Ellipse Polygon Creation] Lamynus start: 3Point, Center, Cancel.
- `Rebuild` — auto: Direction, ThroughPoint, PointCount, Blend Amount, Start Blend, End Blend, Ring Rail, Calculate, Point Count, Degree, Preview. [ref p144, L3-002 - Circle Arc Ellipse Polygon Creation] Lamynus start: -.
- `FitCrv` — auto: DeleteInput, Perpendicular, Degree, OutputLayer, Current, Input, Angle Tolerance, AtAngle. [ref p146, L3-008 - Rebuild Refit And Knot Operations] Lamynus start: -.
- `Blend` — pending. [ref p146, L3-007 - Blend Arcblend And Match Curve Continuity] Lamynus start: -.
- `BlendCrv` — pending. [ref p149, L3-007 - Blend Arcblend And Match Curve Continuity] Lamynus start: -.
- `Crv2View` — auto: Full=True/False, Direction. [ref p149, L3-007 - Blend Arcblend And Match Curve Continuity] Lamynus start: -.
- `Pull` — pending. [ref p151, L3-009 - Project Pullback And Curve Intersections] Lamynus start: -.
- `Project` — auto: Loose, DeleteInput, OutputLayer, Input, Current. [ref p151, L3-009 - Project Pullback And Curve Intersections] Lamynus start: -.
- `Intersect` — auto: Distance, Chamfer, Sharp, ThroughPoint, Round, Tolerance, BothSides, Smooth, InCPlane, None, Right Click Command, Flat, Flip, Number. [ref p152, L3-007 - Geom Intersection Query Adapter] Lamynus start: -.
- `Offset` — pending. [ref p152, L3-007 - Geom Intersection Query Adapter] Lamynus start: -.
- `OffsetCrvOnSrf` — pending. Lamynus start: -.
- `ExtractIsocurve` — pending. [ref p154, L3-006 - Surface Edge And Isocurve Semantics] Lamynus start: -.
- `Fillet` — auto: Direction, Toggle, ExtractAll, Radius, No, Join, Yes, Trim. [ref p156, L3-006 - Offset Fillet Chamfer Curves] Lamynus start: NextRadius, ShowRadius, Undo, Cancel.
- `FilletCorners` — auto: Distances, Join, Trim, ExtendArcsBy, Arcs, Line. [ref p156, L3-006 - Offset Fillet Chamfer Curves] Lamynus start: -.
- `Chamfer` — pending. [ref p156, L3-006 - Offset Fillet Chamfer Curves] Lamynus start: -.
- `CreateUVCrv` — pending. [ref p157, L3-006 - Offset Fillet Chamfer Curves] Lamynus start: -.
- `ApplyCrv` — auto: Closed, Degree. [ref p158, L3-026 - Curve · Through Points - menu binding] Lamynus start: -.
- `CurveThroughPt` — pending. [ref p157, L3-006 - Offset Fillet Chamfer Curves] Lamynus start: -.
- `Extend` — auto: Type=Natural, Type=Arc, Uniform, Center, Chord, SqrtChrd. [ref p158, L3-026 - Curve · Through Points - menu binding] Lamynus start: -.
- `Polygon` — auto: NumSides, Inscribed, Type=Smooth, ExtensionLength, Undo, Circumscribed, Vertical, AroundCurve, Edge. [ref p160, L3-002 - Circle Arc Ellipse Polygon Creation] Lamynus start: Sides, Circumscribed, Inscribed, Cancel.
- `Spiral` — auto: Flat, ReverseTwist, NumPointsPerTurn, Vertical, AroundCurve. [ref p160, L3-002 - Circle Arc Ellipse Polygon Creation] Lamynus start: StartRadius, EndRadius, Turns, Height, Axis, Cancel.
- `Helix` — auto: Vertical. [ref p161, L3-029 - Curve · Spiral - menu binding] Lamynus start: Radius, Height, Turns, Axis, Cancel.
- `Point` — pending. [ref p162, L3-001 - Point And Polyline Semantic Types] Lamynus start: none.
- `CrvStart` — pending. [ref p162, L3-001 - Point And Polyline Semantic Types] Lamynus start: -.
- `CrvEnd` — pending. [ref p162, L3-001 - Point And Polyline Semantic Types] Lamynus start: -.
- `CrvSeam` — auto: PersistentClose, Close, Sharp, Undo, Flip, Automatic, Natural. [ref p162, L3-001 - Point And Polyline Semantic Types] Lamynus start: -.
- `ContinueinterpCrv` — auto: None, Length, Used, Split, CombineRegions, MarkEnds, GroupOutput. [ref p163, L3-003 - Interpolated And Controlpoint NURBS Curve] Lamynus start: -.
- `Divide` — pending. [ref p163, L3-003 - Interpolated And Controlpoint NURBS Curve] Lamynus start: -.
- `CurveBoolean` — pending. [ref p164, L3-011 - Curve Seams Directions And Divisions] Lamynus start: -.
- `TweenCurves` — pending. [ref p164, L3-011 - Curve Seams Directions And Divisions] Lamynus start: -.
- `DupEdge` — auto: Number, MatchMethod, None, Refit, OutputLayer, Current, Input, SamplePoints. [ref p165, L3-010 - Duplicate Edge Border Isocurve] Lamynus start: -.
- `DupBorder` — pending. [ref p165, L3-010 - Duplicate Edge Border Isocurve] Lamynus start: -.
- `Curve` — pending. [ref p166, L3-003 - Interpolated And Controlpoint NURBS Curve] Lamynus start: Degree, Undo, Cancel.
- `ContinueCurve` — auto: Angle, PersistentClose, Close, Sharp. [ref p166, L3-003 - Interpolated And Controlpoint NURBS Curve] Lamynus start: -.
- `gvExtractIsocurve` — pending. [ref p167, L3-003 - Interpolated And Controlpoint NURBS Curve] Lamynus start: -.
- `CSec` — pending. [ref p167, L3-003 - Interpolated And Controlpoint NURBS Curve] Lamynus start: -.
- `Sketch` — auto: Closed=No, Closed=Yes, Closed. [ref p168, L3-012 - Sketch On Surface Mesh And Two Views] Lamynus start: -.
- `Sketch O` — pending. [ref p168, L3-012 - Sketch On Surface Mesh And Two Views] Lamynus start: -.
- `Sketch N` — pending. [ref p169, L3-012 - Sketch On Surface Mesh And Two Views] Lamynus start: -.
- `gvPolylineOnSurface` — auto: Undo. [ref p169, L3-012 - Sketch On Surface Mesh And Two Views] Lamynus start: -.
- `InterpCrvOnSrf` — auto: Closed=No, Closed=Yes. [ref p169, L3-012 - Sketch On Surface Mesh And Two Views] Lamynus start: -.
- `Convert` — auto: Input, Arcs, Lines. [ref p170, L3-050 - Curve · Curve to Lines - menu binding] Lamynus start: -.
- `Section` — pending. [ref p170, L3-050 - Curve · Curve to Lines - menu binding] Lamynus start: -.
- `Match` — auto: AssignLayersBy, CurrentLayer, InputObject, JoinCurves, ByPolysurface, ByContourPlane, None, GroupObjectsByContourPlane, SurfaceEdge, No, Yes, ExtendSection, Position, Tangency, Curvature, Perpendicular to Edge, Average Curves, Join, Merge. [ref p172, L3-007 - Blend Arcblend And Match Curve Continuity] Lamynus start: -.
- `ExtractWire` — auto: OutputLayer, Current, Input, GroupOutput, Distance, SetBasePoint, Copy=Yes/No, Flip, FixEnds, No, Yes. [ref p173, L3-054 - Curve · Extract Wire Frame - menu binding] Lamynus start: -.
- `Offset Normal` — pending. [ref p174, L3-006 - Offset Fillet Chamfer Curves] Lamynus start: -.
- `ArcBlend` — pending. [ref p174, L3-006 - Offset Fillet Chamfer Curves] Lamynus start: -.
- `IntersectTwoSets` — auto: AlternateSolution, RadiusDifference, Trim, Join. [ref p175, L3-009 - Project Pullback And Curve Intersections] Lamynus start: -.

## Cutters (6 commands)

- `gvChannelBuilder` — pending. [ref p280, L3-003 - Gem Cutter Library Profiles] Lamynus start: -.
- `gvMicroProngCutter` — auto: Surface to Attach, Mirror. [ref p282, L3-001 - Channel Builder Cutter] Lamynus start: -.
- `gvBrightCutChannel` — pending. [ref p285, L3-003 - Bright Cut Channel Builder] Lamynus start: -.
- `gvBrightCutter` — pending. [ref p285, L3-003 - Bright Cut Channel Builder] Lamynus start: -.
- `gvBezelCutter` — pending. [ref p288, L3-004 - Bezel Cutter Builder] Lamynus start: -.
- `gvCutRingRail` — pending. [ref p290, L3-001 - Cut To Finger Rail] Lamynus start: -.

## Gems (17 commands)

- `gvLoader` — pending. [ref p177, L2-04-09 - 01-febe-gem-asset-shapes-and-loader] Lamynus start: none.
- `gvGemOnCrv` — auto: Gem Tops, SelectGem, Sphere, Object, ShowProngs, Browser. [ref p177, L2-04-09 - 01-febe-gem-asset-shapes-and-loader] Lamynus start: -.
- `gvGemOnCrvAdvanced` — pending. [ref p181, L3-001 - Gem On Curve Basic] Lamynus start: -.
- `gvGemCountOnCrv` — pending. [ref p187, L3-002 - Gem On Curve Advanced] Lamynus start: -.
- `gvGemListOnCrv` — pending. [ref p191, L3-003 - Gem Count On Curve] Lamynus start: -.
- `gvGemOnCrvMulti` — pending. [ref p197, L3-005 - Gem On Curve Multi] Lamynus start: -.
- `gvGemGemGuides` — pending. [ref p200, L3-008 - Gem Facet Outline Girdle Reference API] Lamynus start: -.
- `gvOrientGems` — pending. [ref p209, L3-007 - Gem On Surface] Lamynus start: -.
- `gvEmerald` — pending. [ref p212, L3-004 - Gem Custom Shape From Profile] Lamynus start: none.
- `gvBaguette` — pending. [ref p214, L3-005 - Gem Emerald And Baguette Builders] Lamynus start: none.
- `gvTaperBagChannel` — pending. [ref p217, L3-005 - Gem Emerald And Baguette Builders] Lamynus start: -.
- `gvGemMap` — pending. [ref p225, L3-007 - Gem Map Viewport Overlay] Lamynus start: -.
- `gvGemFollow` — pending. [ref p234, L3-008 - Gem Follow Underlying Curve] Lamynus start: -.
- `gvGemControl` — pending. [ref p234, L3-008 - Gem Follow Underlying Curve] Lamynus start: -.
- `gvMatchAttributes` — pending. Lamynus start: -.
- `gvGemSplop` — pending. Lamynus start: -.
- `gvGemPositioner` — pending. Lamynus start: -.

## Render (16 commands)

- `Spotlight` — pending. Lamynus start: -.
- `PointLight` — pending. Lamynus start: -.
- `DirectionalLight` — pending. Lamynus start: -.
- `SetSpotLightToView` — pending. Lamynus start: -.
- `RectangularLight` — pending. Lamynus start: -.
- `LinerLight` — pending. Lamynus start: -.
- `SetRenderPlugin` — pending. Lamynus start: -.
- `EMap` — pending. Lamynus start: -.
- `ApplyEdgeSoftening` — pending. Lamynus start: -.
- `gvAnimationBuilderAdvanced` — pending. Lamynus start: -.
- `gvRenderEditor` — pending. Lamynus start: -.
- `gvBatchRender` — pending. Lamynus start: -.
- `gvFourViewCapture` — auto: Size, Format, Viewport, Save To, Render, Width and Height, View, from the four named viewports, Save Channel On/Off, Run time, Completing the Capture, Schedule. [ref p337, L3-004 - Four Viewport Capture And Layout] Lamynus start: -.
- `gvAlphaErase` — pending. Lamynus start: -.
- `SaveRenderWindowAs` — pending. Lamynus start: -.
- `ApplyDisplacement` — auto: RemoveAll, On, Texture, Import From File, New, Edit, Black point, Duplicate, White point, Mapping channel, Initial quality, Max faces, Fairing, Advanced settings, Mesh memory limit (MB), Refine steps, Refine sensitivity. [ref p340, L3-003 - Render Editor Crop Watermark And Alpha] Lamynus start: -.

## Setting (12 commands)

- `gvHeadBuilder` — pending. [ref p249, L2-04-14 - 01-febe-head-and-bezel-brep-settings] Lamynus start: -.
- `gvBezelBuilder` — pending. Lamynus start: -.
- `ClayBezel` — pending. [ref p20, L3-001 - Clayoo Pipe From Curves] Lamynus start: -.
- `gvPullToRail` — pending. [ref p255, L3-006 - Scallop Bezel Builder] Lamynus start: -.
- `gvBezelCutter` — pending. [ref p288, L3-004 - Bezel Cutter Builder] Lamynus start: -.
- `gvProngAdder` — pending. [ref p260, L3-001 - Prong Builder Gem Line] Lamynus start: -.
- `gvProngEditor` — pending. [ref p260, L3-001 - Prong Builder Gem Line] Lamynus start: -.
- `gvProngOnSurface` — pending. [ref p261, L3-002 - Prong Editor Selected] Lamynus start: -.
- `gvOrientOnSurface` — pending. [ref p263, L3-003 - Prong On Surface] Lamynus start: -.
- `gvMetalPiece` — auto: Tweak Corners, Start Position, Distance, Corner Angle, End Position. [ref p268, L3-004 - Metal Piece From Gems] Lamynus start: -.
- `gvBeadOnCrv` — auto: Mirror, Object Type, RoundGem, SelectGem, Sphere, Object, Browser, GemLineDir(Ydir/Xdir), SnaptoCorners, Side Offset, ShowProngs, End Offset. [ref p270, L3-006 - Bead On Curve Milgrain] Lamynus start: -.
- `gvChannelBorder` — auto: Spacing/End/Offset, Tweak Corners, Corner Angle, Type, Line, Arc, Smooth. [ref p271, L3-005 - Channel Border Curve] Lamynus start: -.

## Solid (28 commands)

- `BooleanUnion` — auto: DeleteInput. [ref p223, L3-001 - B-Rep Boolean Union] Lamynus start: DeleteInput, Undo, Cancel.
- `BooleanDifference` — pending. Lamynus start: DeleteInput, Undo, Cancel.
- `BooleanIntersection` — pending. Lamynus start: DeleteInput, Undo, Cancel.
- `Boolean2Objects` — pending. [ref p224, L3-005 - Planar Cap And Close Solid] Lamynus start: Union, Difference, ReverseDifference, Intersection, InversionIntersection, Next, DeleteInput, Undo, Cancel.
- `Cap` — pending. [ref p224, L3-005 - Planar Cap And Close Solid] Lamynus start: Undo, Cancel.
- `ExtractSrf` — pending. [ref p225, L3-006 - Fillet And Chamfer B-Rep] Lamynus start: Copy, OutputLayer, Undo, Cancel.
- `FilletEdge` — auto: Copy=Yes/No, AngleTolerance, Undo, Next, ShowRadius, All, NextRadius, PreviousEdgeSelection, AutoChain Yes/No, FromCurve, FromTwoPoints, AddHandle, ChainContinuity, Direction, CopyHandle, GapTolerance, TrimAndJoin. [ref p227, L3-006 - Fillet And Chamfer B-Rep] Lamynus start: NextRadius, ShowRadius, Undo, Cancel.
- `TextObject` — pending. [ref p227, L3-006 - Fillet And Chamfer B-Rep] Lamynus start: none.
- `ExtrudeCrv` — auto: ToPoint, AlongCurve, Draft Angle, Direction, Corners=Sharp/ Round/ Smooth, FlipAngle, BothSides, Solid, DeleteInput, ToBoundary, SplitAtTangents, SubCurve= Yes/No, AutoChain Yes/No. [ref p229, L3-002 - Curve To Solid Extrusion] Lamynus start: none.
- `Pipe` — auto: Multiple. [ref p231, L3-002 - Curve To Solid Extrusion] Lamynus start: ShapeBlending=Global, ShapeBlending=Local, Cap, Diameter, Thick, Multiple, ChainEdges, Undo, Cancel.
- `Box` — **verified**: Diagonal, 3Point, Vertical, Center; Cube after a Diagonal corner. [Matrix p222-223] Stage: Cube only after the diagonal first corner. Lamynus start: Diagonal, 3Point, Vertical, Center.
- `Sphere` — **verified**: 2Point, 3Point, 4Point, Vertical, AroundCurve, FitPoints, Tangent; 3Point adds Radius after two points. [Matrix p223] Stage: current mode is the prompt; constraint stages keep Point/Undo/Cancel; Matrix does not document Vertical/Center as options. Lamynus start: 2Point, 3Point, 4Point, Vertical, AroundCurve, FitPoints, Tangent, Cancel.
- `Ellipsoid` — auto: Right-Click Command. [ref p233, L3-001 - Analytic Solid Primitive Factories] Lamynus start: Diameter, Corner, AroundCurve, FromFoci, Undo, Cancel.
- `Torus` — auto: Corner, Diameter, Vertical, From Foci, MarkFoci (From Foci Option), Around Curve, Radius, Tangent, None, Point, AroundCurve, Solid Yes/ No, FitPoints. [ref p234, L3-001 - Analytic Solid Primitive Factories] Lamynus start: 2Point, 3Point, Vertical, AroundCurve, Undo, Cancel.
- `Cylinder` — pending. [ref p235, L3-001 - Analytic Solid Primitive Factories] Lamynus start: Tangent, FitPoints, AroundCurve, 3Point, 2Point, Solid, Diameter, Undo, Cancel.
- `Tube` — pending. [ref p236, L3-001 - Analytic Solid Primitive Factories] Lamynus start: Tangent, AroundCurve, FitPoints, 3Point, 2Point, BothSides, Diameter, Undo, Cancel.
- `Pyramid` — pending. [ref p237, L3-001 - Analytic Solid Primitive Factories] Lamynus start: Circumscribed, Star, Edge, AroundCurve, NumSides, Solid, Undo, Cancel.
- `Cone` — pending. [ref p238, L3-001 - Analytic Solid Primitive Factories] Lamynus start: Tangent, FitPoints, AroundCurve, 3Point, 2Point, Solid, Diameter, Undo, Cancel.
- `TCone` — pending. [ref p238, L3-001 - Analytic Solid Primitive Factories] Lamynus start: Tangent, AroundCurve, FitPoints, 2Point, 3Point, Solid, Diameter, Undo, Cancel.
- `Boss` — pending. [ref p239, L3-001 - Analytic Solid Primitive Factories] Lamynus start: Undo, Cancel.
- `Rib` — pending. Lamynus start: -.
- `Slab` — pending. Lamynus start: -.
- `MakeHole` — pending. Lamynus start: -.
- `ArrayHole` — pending. Lamynus start: -.
- `ArrayHolePolar` — pending. Lamynus start: -.
- `MoveHole` — pending. Lamynus start: -.
- `Shell` — auto: Direction Constraint=None (default), Direction Constraint=Normal, Thickness, ToBoundary. [ref p246, L3-007 - Offset Face And Thicken] Lamynus start: Thickness, Undo, Cancel.
- `SolidPtOn` — pending. [ref p23, L3-018 - Transform · Symmetry - menu binding] Lamynus start: -.

## SubD (44 commands)

- `tsSubdivideFaceSimple` — pending. Lamynus start: -.
- `ClaySplitSides` — pending. [ref p14, L3-001 - Clayoo Divide And Split Sides] Lamynus start: -.
- `ClayInset` — pending. [ref p14, L3-001 - Clayoo Divide And Split Sides] Lamynus start: -.
- `ClayKnife` — pending. [ref p15, L3-002 - Clayoo Inset And Knife] Lamynus start: -.
- `ClayOffset` — pending. [ref p17, L3-003 - Clayoo Extrude And Offset] Lamynus start: -.
- `tsExtrude` — pending. [ref p53, L3-002 - T-Splines Select Vertex Edge Face Object Mode] Lamynus start: -.
- `tsBridge` — pending. [ref p57, L3-005 - T-Spline Bridge Append Fill And Extrude] Lamynus start: -.
- `ClayAppend` — pending. [ref p18, L3-004 - Clayoo Bridge And Append Face] Lamynus start: -.
- `tsPipe` — auto: CurveSplitting, Hint, Segments, AddHandle, RemoveHandle, Radius (Circle) Handle, SetMultiple, Rotation Handle, ClearMultiple, Radius, Diamond, Preview, OutputType = Smooth/ Box, AlwaysIncludeAutojoint, Joints, CurrJointSet, DefromJoints=Yes/No, ExportJointSet, Square, ImportJointSet, AddJointSet, Open, Spikes, Bendy, DeleteJointSet, Difference between tsPipe and Pipe. [ref p61, L3-006 - T-Spline Skin Loft Pipe] Lamynus start: -.
- `ClayBezel` — pending. [ref p20, L3-001 - Clayoo Pipe From Curves] Lamynus start: -.
- `ClaySignetRing` — pending. [ref p24, L3-001 - Clayoo Ring Builder] Lamynus start: -.
- `tsCrease` — pending. [ref p62, L3-004 - T-Spline Subdivide And Unweld Weld] Lamynus start: -.
- `tsFlip` — pending. [ref p89, L2-09-01 - 01-febe-tsplines-legacy-hud-command] Lamynus start: -.
- `ClayProjectToPlane` — pending. Lamynus start: -.
- `ClayCollapse` — pending. [ref p28, L3-006 - Clayoo Collapse And Merge] Lamynus start: -.
- `tsMatch` — pending. [ref p83, L2-09-01 - 01-febe-tsplines-legacy-hud-command] Lamynus start: -.
- `tsUnweld` — pending. [ref p64, L3-004 - T-Spline Subdivide And Unweld Weld] Lamynus start: -.
- `tsSymmetry` — auto: Segments, Weld, Tolerance. [ref p46, L3-005 - T-Splines X Y Symmetry Toggles] Lamynus start: -.
- `ClayBox` — pending. [ref p32, L3-001 - Clayoo Box And Plane Generators] Lamynus start: -.
- `tsSphere` — pending. [ref p66, L3-001 - T-Spline Box Sphere Cylinder Cone Torus] Lamynus start: -.
- `tsCylinder` — pending. [ref p71, L3-001 - T-Spline Box Sphere Cylinder Cone Torus] Lamynus start: -.
- `tsCone` — pending. [ref p71, L3-001 - T-Spline Box Sphere Cylinder Cone Torus] Lamynus start: -.
- `tsTorus` — pending. Lamynus start: -.
- `tsPlane` — auto: YFaces, Axial Symmetry=Yes/No, XSymmetry=Yes/No, YSymmetry=Yes/No, Vertical. [ref p74, L3-002 - T-Spline Plane And Tube From Curves] Lamynus start: -.
- `ClaySweep1` — pending. [ref p38, L3-001 - Clayoo Box And Plane Generators] Lamynus start: -.
- `ClaySweep2` — pending. [ref p39, L3-002 - Clayoo Sweep One Rail] Lamynus start: -.
- `tsLoft` — pending. Lamynus start: -.
- `ClayWrap` — pending. [ref p41, L3-004 - Clayoo Loft And Revolve] Lamynus start: -.
- `ClayRevolve` — pending. [ref p44, L3-004 - Clayoo Loft And Revolve] Lamynus start: -.
- `gvtsTubeFromCrvs` — pending. [ref p74, L3-002 - T-Spline Plane And Tube From Curves] Lamynus start: -.
- `tsFillHole` — auto: Insertion Type = Exact/ Simple, the surface shape. Simple, RetopoSnap=(Yes/No), RetopoOffset. [ref p61, L3-006 - T-Spline Skin Loft Pipe] Lamynus start: -.
- `ClayShell` — pending. [ref p47, L3-005 - Clayoo Fill And Shell] Lamynus start: -.
- `gvtsExtractWireframe` — pending. Lamynus start: -.
- `ClaytoNurbs` — pending. [ref p50, L3-002 - Clayoo SubD To NURBS Surfaces] Lamynus start: -.
- `tsSelSet` — auto: ShowTPoints Yes/No, ShowLPoints Yes/No. [ref p84, L2-09-01 - 01-febe-tsplines-legacy-hud-command] Lamynus start: -.
- `ClayRing` — pending. [ref p24, L3-001 - Clayoo Ring Builder] Lamynus start: -.
- `ClaySelectUV` — pending. [ref p51, L3-001 - Clayoo Ring Edge Loop And UV Select] Lamynus start: -.
- `ClaySelectAll` — pending. [ref p52, L3-001 - Clayoo Ring Edge Loop And UV Select] Lamynus start: -.
- `ClaySelectNone` — pending. [ref p52, L3-001 - Clayoo Ring Edge Loop And UV Select] Lamynus start: -.
- `ClayPaintSelection` — pending. [ref p53, L3-003 - Clayoo Paint Selection] Lamynus start: -.
- `ClayInvert` — pending. [ref p54, L3-002 - Clayoo Select All None Invert] Lamynus start: -.
- `ClaySelectNakedEdges` — pending. [ref p55, L3-005 - Clayoo Crease And Naked Edge Filters] Lamynus start: -.
- `ClaySelectCoplanar` — pending. [ref p56, L3-005 - Clayoo Subdivision Level Preview] Lamynus start: -.
- `gvUserLibraryCustom` — pending. [ref p56, L3-005 - Clayoo Subdivision Level Preview] Lamynus start: -.

## Surface (30 commands)

- `Sweep2` — auto: Chain Edges, Point, Do Not Simplify (default), Position (G0), Preserve First/ Last Shape, Tangency (G1), Maintain Height, Curvature (G2), Preview. [ref p186, L3-007 - Sweep Single And Double Rail] Lamynus start: -.
- `gvProfileSweep` — auto: Closed=Yes (default), Closed=No, Flip=Yes/No, Maintain Height=Yes/No. [ref p188, L3-001 - Sweep1 Sweep2 And Profile Sweep Workflows] Lamynus start: -.
- `PlanarSrf` — pending. [ref p197, L3-003 - Open Closed And Planar Curve Rules] Lamynus start: -.
- `Plane` — pending. [ref p199, L3-005 - Planar Boundary Surface Generator] Lamynus start: none.
- `Rebuild` — auto: Direction, ThroughPoint, PointCount, Blend Amount, Start Blend, End Blend, Ring Rail, Calculate, Point Count, Degree, Preview. [ref p144, L3-002 - Circle Arc Ellipse Polygon Creation] Lamynus start: -.
- `BlendSrf` — pending. [ref p189, L3-006 - Surface Rebuild Refit And Softedit] Lamynus start: -.
- `VariableBlendSrf` — pending. [ref p192, L3-007 - Surface Match Blend And Join Continuity] Lamynus start: -.
- `ShrinkTrimmedSrf` — pending. [ref p196, L3-005 - Trimmed Vs Underlying Surface Model] Lamynus start: -.
- `Patch` — pending. [ref p196, L3-005 - Trimmed Vs Underlying Surface Model] Lamynus start: -.
- `EdgeSrf` — pending. [ref p198, L3-005 - Planar Boundary Surface Generator] Lamynus start: -.
- `Untrim` — auto: KeepTrimObjects Yes/No, BothSides, Corners Round, Corners Smooth, Solid Yes/No, DeleteInput Yes/No, DeleteInput, ToBoundary, FlipAngle, SplitAtTangents, SetBasePoint, Direction, DraftAngle, Corners Sharp (Default), SubCurve. [ref p199, L3-005 - Trimmed Vs Underlying Surface Model] Lamynus start: -.
- `Revolve` — pending. [ref p201, L3-003 - Revolve Railrevolve And Extrude Workflows] Lamynus start: -.
- `RailRevolve` — auto: ScaleHeight, SplitAtTangents. [ref p203, L3-003 - Revolve Profile And Rail Revolve] Lamynus start: -.
- `gvfourSweep` — pending. [ref p212, L3-001 - Sweep1 Sweep2 And Profile Sweep Workflows] Lamynus start: -.
- `TweenSurfaces` — auto: LinkHandles, UnlinkHandles, NumberOfSurfaces, AddHandle, MatchMethod, SideTangency, None, Refit, SamplePoints, SampleNumber, Smooth, Tolerance. [ref p209, L3-026 - Surface · Tween Surfaces - menu binding] Lamynus start: -.
- `FilletSrf` — auto: Radius, Extend, Trim=Yes/No, Split, Radius/Distance Options, FromCurve, FromTwoPoints. [ref p204, L3-006 - Fillet And Chamfer B-Rep] Lamynus start: -.
- `VariableFilletSrf` — pending. Lamynus start: -.
- `ChamferSrf` — auto: Distances, Extend, Trim = Yes/No/Split, Radius/Distance Options. [ref p206, L3-006 - Fillet And Chamfer B-Rep] Lamynus start: -.
- `VariableChamferSrf` — auto: RemoveHandle, Distance, SetAll, Corner = Round/ Sharp, Solid = Yes/ No, TrimAndJoin, Loose = Yes/ No, Preview Yes/No, Tolerance, Both Sides. [ref p206, L3-006 - Fillet And Chamfer B-Rep] Lamynus start: -.
- `OffsetSrf` — pending. [ref p207, L3-007 - Offset Face And Thicken] Lamynus start: -.
- `VariableOffsetSrf` — pending. [ref p207, L3-007 - Offset Face And Thicken] Lamynus start: -.
- `Drape` — pending. Lamynus start: -.
- `Heightfield` — pending. [ref p213, L3-001 - Sweep1 Sweep2 And Profile Sweep Workflows] Lamynus start: File, Height, Size, Cancel.
- `ExtendSrf` — auto: Smooth, Line. [ref p214, L3-005 - Trim Split Untrim And Shrink Surface] Lamynus start: -.
- `Smash` — pending. Lamynus start: -.
- `SoftEditSrf` — auto: SrfNormal, UTangnet, VTangent. [ref p217, L3-006 - Surface Rebuild Refit And Softedit] Lamynus start: -.
- `CutPlane` — pending. Lamynus start: none.
- `SrfSeam` — pending. [ref p217, L3-006 - Surface Rebuild Refit And Softedit] Lamynus start: -.
- `SetSurfaceTangent` — pending. [ref p218, L3-007 - Surface Match Blend And Join Continuity] Lamynus start: -.
- `RefitSrf` — pending. Lamynus start: -.

## Tools (14 commands)

- `gvRingRail` — pending. [ref p88, L3-005 - Top11 Ringrail Entrypoint] Lamynus start: none.
- `gvProfilePlacer` — pending. [ref p139, L2-04-02 - 05-febe-ring-rail-profile-and-resize-tools] Lamynus start: -.
- `gvOutsideRingRail` — pending. [ref p140, L3-002 - Outside Ring Rail Generator] Lamynus start: -.
- `gvProfile` — pending. [ref p161, L3-006 - Profile Edit Merge And Endcap] Lamynus start: -.
- `gvSmartTarget` — pending. [ref p146, L3-001 - Smart Target Place And Add] Lamynus start: -.
- `gvSmartTargetAdd` — pending. Lamynus start: -.
- `gvSmartBlend` — pending. [ref p147, L3-001 - Smart Target Place And Add] Lamynus start: -.
- `gvSmartMSR` — pending. [ref p45, L3-004 - Smart MSR Control Handles] Lamynus start: -.
- `gvJoinHistory` — pending. [ref p149, L3-005 - Edit Existing Builder By History] Lamynus start: -.
- `gvImageTrace` — pending. [ref p149, L3-005 - Edit Existing Builder By History] Lamynus start: -.
- `gvMeshRepair` — pending. [ref p151, L3-005 - Mesh Repair Before After Report] Lamynus start: -.
- `gvMergeProfiles` — auto: Amount, Flip. [ref p162, L3-006 - Profile Edit Merge And Endcap] Lamynus start: -.
- `gvProfileEndCap` — pending. [ref p162, L3-006 - Profile Edit Merge And Endcap] Lamynus start: -.
- `gvInset` — auto: Angle, Length, ModelUnits, Delete, Reduce, Select, Undo, Weld=Yes/No, WeldAngle, SplitDisjointMeshes=Yes/No. [ref p167, L3-009 - Object On Curve Tool] Lamynus start: -.

## Transform (38 commands)

- `Scale` — pending. [ref p11, L3-006 - OCCT Transform Matrix Service] Lamynus start: -.
- `Scale2D` — auto: Copy=Yes/No. [ref p11, L3-006 - OCCT Transform Matrix Service] Lamynus start: -.
- `Scale1D` — auto: Copy=Yes/No, WorldCoordinates=Yes/No. [ref p12, L3-003 - Nonuniform Scaling And Units] Lamynus start: -.
- `ScaleNU` — pending. Lamynus start: -.
- `Orient` — auto: Copy=Yes/No, Scale=NO, Scale=1D, Scale=3D. [ref p13, L3-007 - Orientation Two Three Point Solver] Lamynus start: -.
- `Orient3Pt` — auto: Example 2, Copy=Yes/No. [ref p13, L3-007 - Orientation Two Three Point Solver] Lamynus start: -.
- `Rotate3D` — auto: Right Click Command, Copy=Yes/No. [ref p14, L3-001 - Translation Rotation Scaling Matrices] Lamynus start: -.
- `Bend` — pending. [ref p14, L3-001 - Translation Rotation Scaling Matrices] Lamynus start: -.
- `Array Polar` — auto: Rigid Yes/ No, deformed as they are transformed. No, Right Click Command, LimitToSpine Yes/ No, region is bent. No, Angle, Symmetric Yes/ No, around the center. No, Example, PreserveStructure=Yes, PreserveStructure=No, Preview=Yes, Preview=No, StepAngle, Rotate, ZOffset. [ref p16, L3-004 - Polar And Linear Instance Pattern] Lamynus start: -.
- `ProjectToCplane` — pending. Lamynus start: -.
- `gvSmartFlow` — auto: Clear, BoundingBoxAddX, BoundingBoxAddY, Tolerance, Around=Yes/No, Around=Yes on the left, the Destination surface. Around=No Right. [ref p16, L3-004 - Polar And Linear Instance Pattern] Lamynus start: -.
- `GvSmartFlowRigid` — pending. [ref p18, L3-011 - Transform · Smart Flow - menu binding] Lamynus start: -.
- `gvSmartFlowBreak` — pending. Lamynus start: -.
- `gvSmartFlowPullDownCurves` — pending. [ref p20, L3-006 - Surface UV Normal Placement Frames] Lamynus start: -.
- `OrientOnSrf` — pending. [ref p19, L3-006 - Surface UV Normal Placement Frames] Lamynus start: -.
- `OrientOnCrv` — auto: OnSurface, Copy=Yes/No, Flip, IgnoreTrims= Yes/No, XFlip/YFlip, Rotate, Perpendicular. [ref p22, L3-005 - Curve Sampled Placement Frames] Lamynus start: -.
- `Symmetry` — auto: None, Position, Smooth. [ref p22, L3-005 - Curve Sampled Placement Frames] Lamynus start: -.
- `SolidPtOn` — pending. [ref p23, L3-018 - Transform · Symmetry - menu binding] Lamynus start: -.
- `CageEdit` — auto: Basepoint, Distance Between Items, XDegree/YDegree/ZDegree. [ref p26, L3-020 - Transform · Cage Edit - menu binding] Lamynus start: -.
- `ArrayCrv` — auto: Number, Roadlike, Yes, No. [ref p27, L3-005 - Curve Sampled Placement Frames] Lamynus start: -.
- `ArrayLinear` — auto: Divide, Multiple. [ref p27, L3-004 - Polar And Linear Instance Pattern] Lamynus start: -.
- `ArraySrf` — pending. [ref p27, L3-004 - Polar And Linear Instance Pattern] Lamynus start: -.
- `ArrayCrvOnSrf` — pending. [ref p28, L3-004 - Polar And Linear Instance Pattern] Lamynus start: -.
- `Array` — pending. [ref p28, L3-004 - Polar And Linear Instance Pattern] Lamynus start: -.
- `Flow` — auto: Copy=Yes/No, Yes, No, Plane. [ref p30, L3-027 - Transform · Flow Along Curve - menu binding] Lamynus start: -.
- `Splop` — pending. [ref p30, L3-027 - Transform · Flow Along Curve - menu binding] Lamynus start: -.
- `SetPt` — auto: Set X/Set Y/Set Z, Copy=Yes/No, Align to World/Align to C-Plane. [ref p31, L3-005 - Align And Setpoints] Lamynus start: -.
- `ScaleByPlane` — pending. [ref p32, L3-031 - Transform · Scale By Plane - menu binding] Lamynus start: -.
- `Stretch` — auto: Bisector, BothSides, Perpendicular, Normal, Perpendicular Options, Angled, Tangent, Tangent Options, Extension, Vertical, FourPoint, Copy=Yes/No, Rigid=Yes/No, deformed as they are transformed. No, Length. [ref p32, L3-031 - Transform · Scale By Plane - menu binding] Lamynus start: -.
- `Taper` — pending. [ref p34, L3-032 - Transform · Stretch - menu binding] Lamynus start: -.
- `Shear` — auto: Copy=Yes/No, Rigid=Yes/No, deformed as they are transformed. No, Flat=Yes/No, are deformed. No. [ref p35, L3-033 - Transform · Taper - menu binding] Lamynus start: -.
- `Twist` — pending. [ref p36, L3-034 - Transform · Shear - menu binding] Lamynus start: -.
- `Maelstrom` — pending. [ref p36, L3-034 - Transform · Shear - menu binding] Lamynus start: -.
- `gvMakeDownFacing` — auto: U/V/N, Copy=Yes/No, CPlane, Scale, View, Along Tangent. [ref p37, L3-036 - Transform · Maelstrom - menu binding] Lamynus start: -.
- `RemapCPlane` — pending. [ref p37, L3-036 - Transform · Maelstrom - menu binding] Lamynus start: -.
- `MoveUVN` — pending. [ref p38, L3-038 - Transform · Remap to C-Plane - menu binding] Lamynus start: -.
- `SoftMove` — auto: Vertical, Copy=Yes/No, LinkAll. [ref p38, L3-038 - Transform · Remap to C-Plane - menu binding] Lamynus start: -.
- `Cage` — auto: BoundingBox, CoordinateSystem, CPlane, World, Diagonal, Cage points. [ref p39, L3-040 - Transform · Soft Move - menu binding] Lamynus start: -.
