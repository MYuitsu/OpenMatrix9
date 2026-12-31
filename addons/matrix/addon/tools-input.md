# Tools: mouse and keyboard

Select objects with the left mouse button. Follow the current command prompt: some commands ask for separate source groups or placement points. Parameters that are currently available appear in the prompt with an underlined accelerator. These letters are Lamynus input shortcuts where the Matrix manual does not specify a key.

Click a parameter or press its accelerator when CMD is empty. Flags toggle once and choices cycle; numeric and text parameters open `Name=` for typing. Enter submits that value. Full assignments such as `Amount=2.5` use the same builder as the panel.

A right click inside a viewport submits the current CMD draft, or confirms the current step when empty. A right drag navigates and keeps the draft. Escape cancels the active command; entering `Cancel` uses the same cancellation path for active Tools commands and the Metal Weights panel. Editing preview values does not add document objects or Undo entries.

For Profile End Cap, type a positive length directly, or drag the white handle. Hold Shift while dragging for 0.10 mm increments. Flip reverses its direction. Enter creates the cap; Undo removes that result and keeps the profile.

For Smart Target on Curve End, click the open curve near the required end. That selecting click also identifies the end. With a preselected curve and no selecting hit, follow the placement prompt.

For Smart Target Add, pick a blend point or a handle, then click the new direction. For Smart Blend, click the desired end of each of two handles at different blend points. The second click creates the blend. Preselecting both handles lets you adjust Bulge and confirm with Enter. With Record History enabled, each picked side stays attached to its handle when the blend is rebuilt.

In Outside Ring Rail, drag the top, side or bottom handle in Through Finger. A bound inner rail supplies the size. Lock limits the influence of edits on the other half. Reset restores the default thicknesses.

With an editable Outside Rail selected, use F6 and Edit Outside to reopen its History. To place sections on a ring rail, select the rail and choose Add Profiles.

For Object on Curve, select one guide and use F6 → Object on Curve Sel. Select the source object. CPlane preserves the construction plane workflow. For a source at world zero, press F4 with an empty command line to aim local −Z toward world zero, or choose Down for world −Z. Flip reverses the direction. A station at world zero needs Down or a different interval. For a single upright Lamynus gem at the origin, GemTops places the table on the guide instead of the girdle. Drag pink handles along the tangent for Start and End, red for Z Offset, white for Roll and violet for Spacing in spacing mode. Enter creates all copies in one Undo step.

In Profile Placer, choose Free Place and move the red position handle away from the symmetry axis. Enable Mirror to link the two positions. MirrorRotate reverses X offset, tilt, twist and roll on the second profile. Click Break Mirror or type `BreakMirror` to keep the second profile in place as you edit the first one. Enter creates the profiles together. Escape discards the preview.

For Cylinder Supports, choose Cylinder Supports in the 3D Printing panel or type `gvRPSupportCylinder`. Hold Shift at the base click, then click the diameter and height; the panel's three-click checkbox provides the same stages. Without Shift, one base click places a cylinder with the remembered dimensions. Mouse-up/down sets signed world-Z height; Diameter and Height can also be entered in mm. Mirror X/Y are created in the same Undo step. Escape cancels the unfinished preview. Automatic printing supports keep their separate workflow.

For two-point supports, choose Medium Tapered or Large Tapered in 3D Printing, or type `gvRPSupportLine`. Pick the tip on the model and the foot. Adjust StartDiameter and EndDiameter in mm before placing each foot. AutoProject uses the top elevation of a selected horizontal Support base or BaseZ (initially 0 mm). Turn it off to enable SharedStartPoint. MirrorX and MirrorY together create four directions, keeping the shared tip fixed. Enter places the batch in one Undo step. Escape discards it.

## Editing and layout

- In Ring Resizer, select the metal and original rail. A single click replaces the target list. Ctrl+click adds or removes a size. VNM is inside diameter in mm. Changing systems converts all target sizes together. US uses the nearest supported quarter size. The selected rail supplies the actual starting diameter. Drag the two protection handles, or turn off Symmetrical to edit the sides independently. Click Resize or press Enter.
- For a newly placed profile with its original rails intact, select one section, open F6 and choose MSR. Drag its handles or edit its fields. Enter updates only that section. Escape keeps the original. A locked, moved or stale section may require a new placement.
- In Four Rail Profile, choose Set Plane (`L`) to reposition the active section. Click below and above the desired rails in Through Finger. On a folded rail, center the line on the intended branch. Add Profile (`A`) starts a copy. Move it or use Set Plane to position it. With the command line empty, `U` steps back and Enter commits the batch. To build a Sweep 4, select the attached profiles and keep the four rail curves in the document.
- In Object on Curve, select the guide and source first. Choose Direction=Object and select a separate point, curve or NURBS surface last. Blue handles adjust StartScale and EndScale. Spacing distributes copies over the interval with a minimum pitch. Fixed uses exact pitch. Gem Size uses the source's X extent. TaperSpacing varies the pitch with the scale. Flip reverses the pointing direction.
- In Curve Transform, Scale is a signed change from −100 to +100 percent. Zero preserves the distance between Hold and Bend. Mirror enables Reflect and Rotate.

## Blend Supports

Open 3D Printing and choose Blend Supports, or type `gvRPSupport`. Click a start point and one or more endpoints. With ChainSupports enabled each endpoint starts the next branch. Shared Start uses the first point for every branch. Large Shared Start also increases StartDiameter. Quad Mirror toggles MirrorX and MirrorY together.

Adjust ArmLength (0.25–3 mm), StartDiameter and EndDiameter before confirming. For BlendContinuity, choose Position for sharp corners, Continuity for a tangent transition or Tangency for a smoother transition. BlendTension (0.1–3) adjusts curved transitions. U removes the last point. Enter or right-click commits the group. Esc cancels the preview. Check the resulting mesh contacts and clearance before printing.

## Undo Boolean

After a Boolean Builder operation, reopen Boolean Builder and click Undo Boolean or press U with an empty command line. You can also type `UndoBoolean` at the idle prompt. The action is available only when the last Builder Boolean is the next edit on the Undo stack. Use the regular Undo command for other edits.
