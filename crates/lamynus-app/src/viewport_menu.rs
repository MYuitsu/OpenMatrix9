// SPDX-License-Identifier: LGPL-2.1-or-later
//! Matrix9 S6 vocabulary and scoped view actions, never renderer certification.
use lamynus_core::{
    Error, Result,
    identity::{DocumentId, SessionId},
    model::Document,
    transaction::OperationContext,
};
use lamynus_scene::workspace::{DisplayMode, ViewId, ViewState, Workspace};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayPreset {
    Wireframe,
    Shaded,
    Rendered,
    Ghosted,
    XRay,
    Technical,
    Artistic,
    Pen,
    ArtColor,
    ArtColorWires,
    Chalk,
    ClayooSculpt,
    FalseObject,
    DetectAll,
    DetectBackfaces,
    DetectNakedEdges,
    DetectUvNormals,
    Floorplan,
    GvBlend,
    GvTech,
    Ice,
    Legacy,
    Machine,
    MatrixBlue,
    MatrixWhite,
    Pastel,
    Plastic,
    Presentation,
    ShinyPlastic,
    SimpleShade,
    TechWhite,
    Vivid,
    WireRender,
    WorkingRender,
    WorkingShade,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    Maximize,
    Preset(DisplayPreset),
    PrintPreview,
    FlatShade,
    ShadeSelectedOnly,
    PanZoomRotate,
    SetView,
    SetCPlane(lamynus_scene::camera::CPlanePreset),
    SetCamera,
    ActiveViewport,
    ViewportLayout,
    BackgroundBitmap,
    GridOptions,
    Capture,
    CloseViewport,
    ClippingPlane,
    RefreshShade,
    DisplayOptions,
    ViewportProperties,
}
#[derive(Debug, Clone, Copy)]
pub struct MenuEntry {
    pub label: &'static str,
    pub action: Option<MenuAction>,
    pub submenu: bool,
}
const fn item(label: &'static str, action: MenuAction) -> MenuEntry {
    MenuEntry {
        label,
        action: Some(action),
        submenu: false,
    }
}
const fn submenu(label: &'static str, action: MenuAction) -> MenuEntry {
    MenuEntry {
        label,
        action: Some(action),
        submenu: true,
    }
}
const SEP: MenuEntry = MenuEntry {
    label: "",
    action: None,
    submenu: false,
};
use DisplayPreset as P;
use MenuAction as A;
pub const ENTRIES: &[MenuEntry] = &[
    item("Maximize", A::Maximize),
    SEP,
    item("Wireframe", A::Preset(P::Wireframe)),
    item("Shaded", A::Preset(P::Shaded)),
    item("Render View", A::Preset(P::Rendered)),
    item("Ghosted", A::Preset(P::Ghosted)),
    item("X-Ray", A::Preset(P::XRay)),
    item("Technical", A::Preset(P::Technical)),
    item("Artistic", A::Preset(P::Artistic)),
    item("Pen", A::Preset(P::Pen)),
    item("Art Color", A::Preset(P::ArtColor)),
    item("Art Color Wires", A::Preset(P::ArtColorWires)),
    item("Chalk", A::Preset(P::Chalk)),
    item("ClayooSculpt", A::Preset(P::ClayooSculpt)),
    item("False Object", A::Preset(P::FalseObject)),
    item("Detect All", A::Preset(P::DetectAll)),
    item("Detect Backfaces", A::Preset(P::DetectBackfaces)),
    item("Detect Naked Edges", A::Preset(P::DetectNakedEdges)),
    item("Detect UV Normals", A::Preset(P::DetectUvNormals)),
    item("Floorplan", A::Preset(P::Floorplan)),
    item("GVBlend", A::Preset(P::GvBlend)),
    item("GVTech", A::Preset(P::GvTech)),
    item("Ice", A::Preset(P::Ice)),
    item("Legacy", A::Preset(P::Legacy)),
    item("Machine", A::Preset(P::Machine)),
    item("Matrix Blue", A::Preset(P::MatrixBlue)),
    item("Matrix White", A::Preset(P::MatrixWhite)),
    item("Pastel", A::Preset(P::Pastel)),
    item("Plastic", A::Preset(P::Plastic)),
    item("Presentation", A::Preset(P::Presentation)),
    item("Shiny Plastic", A::Preset(P::ShinyPlastic)),
    item("Simple Shade", A::Preset(P::SimpleShade)),
    item("Tech White", A::Preset(P::TechWhite)),
    item("Vivid", A::Preset(P::Vivid)),
    item("Wire Render", A::Preset(P::WireRender)),
    item("Working Render", A::Preset(P::WorkingRender)),
    item("Working Shade", A::Preset(P::WorkingShade)),
    SEP,
    item("Print Preview", A::PrintPreview),
    item("Flat Shade", A::FlatShade),
    item("Shade Selected Objects Only", A::ShadeSelectedOnly),
    SEP,
    submenu("Pan, Zoom, and Rotate", A::PanZoomRotate),
    SEP,
    submenu("Set View", A::SetView),
    item(
        "Set CPlane: Top",
        A::SetCPlane(lamynus_scene::camera::CPlanePreset::Top),
    ),
    item(
        "Set CPlane: Front",
        A::SetCPlane(lamynus_scene::camera::CPlanePreset::Front),
    ),
    item(
        "Set CPlane: Right",
        A::SetCPlane(lamynus_scene::camera::CPlanePreset::Right),
    ),
    submenu("Set Camera", A::SetCamera),
    SEP,
    submenu("Active Viewport", A::ActiveViewport),
    submenu("Viewport Layout", A::ViewportLayout),
    SEP,
    submenu("Background Bitmap", A::BackgroundBitmap),
    item("Grid Options...", A::GridOptions),
    submenu("Capture", A::Capture),
    SEP,
    item("Close Viewport", A::CloseViewport),
    SEP,
    item("Clipping plane", A::ClippingPlane),
    item("Refresh Shade", A::RefreshShade),
    item("Display Options...", A::DisplayOptions),
    item("Viewport Properties...", A::ViewportProperties),
];
impl DisplayPreset {
    pub(crate) fn mode(self) -> Option<DisplayMode> {
        match self {
            Self::Wireframe => Some(DisplayMode::Wireframe),
            Self::Shaded => Some(DisplayMode::Shaded),
            Self::Ghosted => Some(DisplayMode::Ghosted),
            Self::XRay => Some(DisplayMode::XRay),
            Self::Plastic => Some(DisplayMode::Plastic),
            Self::Rendered => Some(DisplayMode::Rendered),
            Self::Artistic => Some(DisplayMode::Artistic),
            Self::Ice => Some(DisplayMode::Ice),
            Self::ShinyPlastic => Some(DisplayMode::ShinyPlastic),
            Self::FalseObject => Some(DisplayMode::FalseObject),
            _ => None,
        }
    }

    pub(crate) fn command(text: &str) -> Option<(&'static str, Self)> {
        const COMMANDS: &[(&str, DisplayPreset, &str)] = &[
            ("Wireframe", P::Wireframe, ""),
            ("Shaded", P::Shaded, ""),
            ("Ghosted", P::Ghosted, "Ghost"),
            ("XRay", P::XRay, "X-Ray"),
            ("Plastic", P::Plastic, ""),
            ("RenderView", P::Rendered, "Rendered"),
            ("Artistic", P::Artistic, "Aristic"),
            ("Ice", P::Ice, ""),
            ("ShinyPlastic", P::ShinyPlastic, ""),
            ("FalseObject", P::FalseObject, ""),
        ];
        COMMANDS.iter().find_map(|&(command, preset, alias)| {
            (text.eq_ignore_ascii_case(command) || (!alias.is_empty() && text.eq_ignore_ascii_case(alias)))
                .then_some((command, preset))
        })
    }
}

pub(crate) fn display_command(text: &str) -> bool {
    text == "ShowGrid" || DisplayPreset::command(text).is_some()
}

impl MenuAction {
    pub fn availability(self) -> Result<()> {
        match self {
            Self::Maximize | Self::SetCPlane(_) => Ok(()),
            Self::Preset(preset) if preset.mode().is_some() => Ok(()),
            Self::Preset(_) => Err(Error::Unsupported(
                "Display preset/backend not yet accepted",
            )),
            _ => Err(Error::Unsupported("Viewport operation not yet accepted")),
        }
    }
    pub fn is_checked(self, mode: DisplayMode) -> bool {
        matches!(self, Self::Preset(preset) if preset.mode() == Some(mode))
    }
}
#[derive(Debug, Clone)]
pub struct ViewMenuCapture {
    context: OperationContext,
    document: (DocumentId, SessionId, u64, u64),
    view: ViewState,
    maximized: Option<ViewId>,
    layout_revision: u64,
    layout_owner: SessionId,
    action_generation: u64,
}
impl ViewMenuCapture {
    pub(crate) fn new(
        context: OperationContext,
        d: &Document,
        view: &ViewState,
        workspace: &Workspace,
        action_generation: u64,
    ) -> Self {
        Self {
            context,
            document: (d.id, d.owner_session, d.epoch, d.session_generation),
            view: view.clone(),
            maximized: workspace.maximized,
            layout_revision: workspace.layout_revision(),
            layout_owner: workspace.layout_owner(),
            action_generation,
        }
    }
    pub fn target(&self) -> ViewId {
        self.view.id
    }
    pub(crate) fn validate(
        &self,
        context: OperationContext,
        d: &Document,
        workspace: &Workspace,
        action_generation: u64,
    ) -> Result<()> {
        if self.context != context
            || self.document != (d.id, d.owner_session, d.epoch, d.session_generation)
        {
            return Err(Error::Stale("viewport menu document owner/context"));
        }
        if self.action_generation != action_generation
            || workspace.views.get(&self.view.id) != Some(&self.view)
            || workspace.maximized != self.maximized
            || workspace.layout_revision() != self.layout_revision
            || workspace.layout_owner() != self.layout_owner
        {
            return Err(Error::Stale("viewport menu view instance/state"));
        }
        Ok(())
    }
}
