// SPDX-License-Identifier: LGPL-2.1-or-later
// Exercise the production illustration module independently of the app's
// optional native backend; the colour constants only supply the palette.
#[path = "../src/ui"]
mod ui {
    pub(crate) mod theme {
        use eframe::egui::Color32;
        pub const TITLE: Color32 = Color32::WHITE;
        pub const ACCENT: Color32 = Color32::YELLOW;
        pub const INK: Color32 = Color32::LIGHT_GRAY;
        pub const SELECTED: Color32 = Color32::DARK_GRAY;
        pub const TOOL_FIELD: Color32 = Color32::GRAY;
        pub const SNAP_ON: Color32 = Color32::BLUE;
        pub const BODY: Color32 = Color32::BLACK;
    }

    #[path = "gem/placement_art.rs"]
    mod placement_art;
}
