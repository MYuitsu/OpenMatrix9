// SPDX-License-Identifier: LGPL-2.1-or-later
//! The builder of an add-on command (`builder = true` in its manifest).
//!
//! Starting such a command does not create anything. It opens a builder:
//!
//! - the command line shows the command and its options as `Size=1.5  Spacing=0.2 …`;
//!   typing `Size=2` (or clicking a token) changes a value;
//! - the BUILDERS panel below the Project Manager shows the command thumbnail and the same
//!   values as sliders and fields;
//! - the viewports show a live preview of the result for the selected curves. The preview
//!   is drawn over the scene and is never a document object;
//! - Enter (or Accept) creates the result in one transaction and remembers the values as the
//!   add-on's defaults for next time; Esc (or Cancel) closes the builder and changes nothing.
//!
//! The values live in the builder until it is accepted, so changing them never touches the
//! user's preferences file and there is no separate settings dialog to open.
use super::Controller;
use lamynus_addons::i18n::{Lang, Tr};
use lamynus_addons::settings::{Kind, SettingSpec, SettingValue};
use lamynus_core::{Error, Result};
use std::collections::BTreeMap;

/// The preview the viewports draw while a builder is open, in document units.
#[derive(Debug, Clone, Default)]
pub struct BuilderPreview {
    /// Feature edges of every previewed object (sharp or open edges only).
    pub edges: Vec<[[f64; 3]; 2]>,
    /// Shaded preview triangles (document units).
    pub triangles: Vec<[[f64; 3]; 3]>,
    /// Number of objects Enter would create.
    pub count: usize,
    /// What the add-on reported for these values (count, real gap, …).
    pub messages: Vec<String>,
    /// Why there is no preview (no curve selected, invalid value, add-on refusal).
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct AddonBuilder {
    /// Catalog code (`BuilderGemOnCrv`).
    pub code: String,
    /// Display label (`Gem On Crv`).
    pub label: String,
    /// The Matrix command name typed in CMD (`gvGemOnCrv`), when the catalog has one.
    pub typed: Option<String>,
    pub owner: String,
    pub addon_name: String,
    pub specs: Vec<SettingSpec>,
    pub values: BTreeMap<String, SettingValue>,
    /// Bumped on every value change; the preview is recomputed when it or the selection moves.
    pub revision: u64,
    pub(crate) award_step: u8,
    pub(super) award_source: Option<lamynus_core::identity::ObjectId>,
    pub(super) preview_started: bool,
    pub(crate) raised_update: Option<&'static str>,
    pub(crate) rail_diameter: Option<f64>,
    pub(crate) editing_profile: bool,
    pub(crate) circle_driven: bool,
    pub(super) profile_preview: Option<(String, String)>,
    preview_key: Option<(u64, u64, u64)>,
    pub preview: BuilderPreview,
    /// The panel of an interactive command: the session previews and Enter goes to it.
    pub interactive: bool,
    // Clayoo stores seat/dome lengths relative to a reference girdle with a 3 mm diagonal.
    clay_bezel_scale: Option<f64>,
    clay_length_entered: [bool; 2],
}

impl AddonBuilder {
    const CLAY_LENGTHS: [&'static str; 2] = ["sdb_seat_length", "sdb_dome_height"];

    fn note_raised_change(&mut self, key: &str) {
        if self.code == "BuilderRaised" {
            if matches!(key, "rb_text" | "rb_font" | "rb_font_other" | "rb_bold" | "rb_italic"
                | "rb_center_text" | "rb_edge_offset" | "rb_text_profile") {
                self.raised_update = Some("text");
            } else if self.raised_update.is_none() {
                self.raised_update = Some("ring");
            }
        }
    }

    fn remember_clay_input(&mut self, key: &str) {
        if self.clay_bezel_scale.is_none()
            && let Some(i) = Self::CLAY_LENGTHS.iter().position(|k| *k == key)
        {
            self.clay_length_entered[i] = true;
        }
    }

    pub(super) fn size_clay_bezel(&mut self, event: &mut lamynus_addon_abi::session::Event) {
        if self.clay_bezel_scale.is_some() || !self.values.contains_key("sdb_dome_height") {
            return;
        }
        let Some(gem) = event.selection.iter().find_map(|s|
            lamynus_addon_geom::gems::PlacedGem::from_selected(s, event.plane.normal())) else { return };
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        let outline = gem.gem.custom.clone().unwrap_or_else(|| gem.gem.outline(64));
        for p in outline {
            let p = gem.frame.point([p[0], p[1], 0.]);
            for i in 0..3 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
        let scale = lamynus_addon_abi::session::dist(lo, hi) / 3.;
        if scale.is_finite() && scale > 0. {
            self.clay_bezel_scale = Some(scale);
            // Explicit values entered before picking the stone are already in world mm.
            for (i, key) in Self::CLAY_LENGTHS.iter().copied().enumerate() {
                if !self.clay_length_entered[i]
                    && let Some(SettingValue::Float(v)) = self.values.get_mut(key)
                {
                    *v *= scale;
                    event.settings.insert(key.into(), serde_json::Value::from(*v));
                }
            }
        }
    }
    pub(super) fn converted_size<'a>(
        &'a self, key: &str, size_key: &str, value: &'a SettingValue,
    ) -> Result<(f64, &'a str, &'a str)> {
        let (Some(SettingValue::Str(previous)), Some(SettingValue::Float(size)), SettingValue::Str(next)) =
            (self.values.get(key), self.values.get(size_key), value) else { return Err(Error::Invalid("ring size settings")); };
        // The selected rail drives Resize even if a saved manual value belongs
        // to an older unit system. Never reinterpret that stale value as mm.
        let diameter = match (key, self.rail_diameter) {
            ("rs_size_system", Some(mm)) => mm,
            _ => lamynus_core::ring_size::rail_diameter_mm(previous, *size)?,
        };
        let size = lamynus_core::ring_size::rail_size_for_diameter(next, diameter)?;
        Ok((size, previous, next))
    }

    /// Apply the same constraints before either typed or panel input can change the preview.
    fn prepare_setting_change(&mut self, key: &str, value: &SettingValue) -> Result<()> {
        if self.code == "BuilderProfilePlacer" && key == "pp_count"
            && !matches!(value, SettingValue::Int(3 | 5))
        {
            return Err(Error::Invalid("Profile Placer Count (3 or 5)"));
        }
        self.adjust_ring_size(key, value)
    }

    /// Ring Rail and ring-builder adapters keep the physical size while switching input systems.
    fn adjust_ring_size(&mut self, key: &str, value: &SettingValue) -> Result<()> {
        self.adjust_clayoo_size(key, value);
        let size_key = match (self.code.as_str(), key) {
            ("BuilderRingRail", "rr_size_system") => "rr_ring_size",
            ("BuilderResize", "rs_size_system") => "rs_ring_size",
            ("TopIconRingRail", "t11_size_system") => "t11_ring_size",
            ("BuilderEternity", "et_size_system") => "et_ring_size",
            ("BuilderSignet", "sg_size_system") => "sg_ring_size",
            ("ClayooCreationSignetRing", "sds_size_system") => "sds_ring_size",
            ("ClayooCreationRing", "sdr_size_system") => "sdr_ring_size",
            ("BuilderRaised", "rb_size_system") => "rb_ring_size",
            ("Builder_Rope", "rope_size_system") => "rope_ring_size",
            _ => return Ok(()),
        };
        if self.values.get(key) == Some(value) { return Ok(()); }
        let (size, previous, next) = self.converted_size(key, size_key, value)?;
        if key == "rs_size_system" {
            // Convert the whole batch before changing any value. A bad entry must
            // leave the original system, source size and target list together.
            let Some(SettingValue::Str(raw)) = self.values.get("rs_sizes") else {
                return Err(Error::Missing("ring target sizes"));
            };
            let mut targets = Vec::new();
            for token in raw.split([',', ';', ' ']).filter(|s| !s.trim().is_empty()) {
                let old = token.trim().parse().map_err(|_| Error::Invalid("ring target size"))?;
                let mm = lamynus_core::ring_size::rail_diameter_mm(previous, old)?;
                let new = lamynus_core::ring_size::rail_size_for_diameter(next, mm)?;
                targets.push(((new * 1e6).round() / 1e6).to_string());
            }
            self.values.insert("rs_sizes".into(), SettingValue::Str(targets.join(", ")));
        }
        self.values.insert(size_key.into(), SettingValue::Float(size));
        Ok(())
    }
    /// Clayoo Ring / Signet Ring panels: picking a US size writes its Diameter (size 7 =
    /// 17.35 mm, 0.8128 mm a size), typing a Diameter sets Sizes to the listed size with that
    /// diameter, else to "custom".
    fn adjust_clayoo_size(&mut self, key: &str, value: &SettingValue) {
        let Some(prefix) = key.strip_suffix("_size").or_else(|| key.strip_suffix("_diameter")) else { return };
        if !matches!(prefix, "clr" | "cls") || !self.code.starts_with("TSClay") {
            return;
        }
        let us = |size: f64| 17.35 + (size - 7.0) * 0.8128;
        match value {
            SettingValue::Str(size) if key.ends_with("_size") => {
                if let Ok(s) = size.parse::<f64>() {
                    self.values.insert(format!("{prefix}_diameter"), SettingValue::Float((us(s) * 1e3).round() / 1e3));
                }
            }
            SettingValue::Float(_) | SettingValue::Int(_) if key.ends_with("_diameter") => {
                let d = match value { SettingValue::Int(i) => *i as f64, SettingValue::Float(f) => *f, _ => return };
                let size_key = format!("{prefix}_size");
                let listed = self.specs.iter().find(|s| s.key == size_key).and_then(|spec| match &spec.kind {
                    Kind::Enum { choices } => choices
                        .iter()
                        .find(|c| c.parse::<f64>().is_ok_and(|s| (us(s) - d).abs() < 0.005))
                        .cloned(),
                    _ => None,
                });
                self.values.insert(size_key, SettingValue::Str(listed.unwrap_or_else(|| "custom".into())));
            }
            _ => {}
        }
    }
    /// The current value of a setting.
    pub fn value(&self, key: &str) -> Option<&SettingValue> {
        self.values.get(key)
    }
    /// Show only meaningful options in both the panel and CMD. Keep the values
    /// intact when switching modes so the user can switch back.
    pub(crate) fn visible_option(&self, spec: &SettingSpec) -> bool {
        if !crate::menu_catalog::BUILDER.contains(&self.code.as_str()) {
            return true;
        }
        let key = spec.key.as_str();
        let on = |k| matches!(self.value(k), Some(SettingValue::Bool(true)));
        if !spec.enabled(|k| self.value(k).cloned()) {
            return false;
        }
        match key {
            "pat_set1_ids" | "pat_set2_ids" | "knot_grid" | "ffk_cross_segs"
            | "ffk_loop_x_segs" | "ffk_loop_y_segs" | "jr_diameter" | "jr_ratio" => false,
            "et_ring_size" | "et_size_system" | "sg_ring_size" | "sg_size_system" => self.rail_diameter.is_none(),
            "nau_radius" | "nau_spiral_curve" => !self.circle_driven,
            "mla_fixture_x" | "mla_fixture_y" => matches!(self.value("mla_mode"), Some(SettingValue::Str(v)) if v == "fixture_outline"),
            "mla_angle" | "mla_cross" | "mla_depth" => !matches!(self.value("mla_mode"), Some(SettingValue::Str(v)) if v == "fixture_outline"),
            "rb_ring_size" | "rb_size_system" | "rb_height" | "rb_shank_profile" => !on("rb_pick_surface"),
            "rope_size_system" | "rope_ring_size" => on("rope_ring"),
            "toc_both_sides" => matches!(self.value("toc_extrusion"), Some(SettingValue::Float(x)) if *x > 0.),
            "aw_base_profile" => matches!(self.value("aw_top_mode"), Some(SettingValue::Str(v)) if v == "profile"),
            k if k.starts_with("aw_flute") => on("aw_bezel"),
            "aw_artwork_mode" | "aw_text_height" => true,
            "aw_text" | "aw_font" | "aw_font_other" | "aw_bold" | "aw_italic"
            | "aw_mirror_angle" | "aw_start_angle" | "aw_end_angle" => !on("aw_artwork_mode"),
            k if k.starts_with("aw_text_") => !on("aw_artwork_mode"),
            _ => true,
        }
    }

    pub(crate) fn award_page(key: &str) -> u8 {
        match key {
            "aw_outer_rail" | "aw_inner_rail" | "aw_x" | "aw_y" | "aw_z" | "aw_z_offset"
            | "aw_inner_x" | "aw_inner_y" | "aw_inner_z" | "aw_bevel" | "aw_bevel_height" => 0,
            "aw_top_mode" | "aw_base_profile" | "aw_bezel" | "aw_flutes" => 1,
            k if k.starts_with("aw_star_") || k.starts_with("aw_bezel_") || k.starts_with("aw_flute") => 1,
            _ => 2,
        }
    }

    pub(crate) fn on_page(&self, spec: &SettingSpec) -> bool {
        self.visible_option(spec)
            && (self.code != "BuilderAwardRingBuilder" || Self::award_page(&spec.key) == self.award_step)
    }

    pub(crate) fn mirrored_angle(&self, spec: &SettingSpec) -> bool {
        spec.key == "aw_start_angle" && self.value("aw_mirror_angle") == Some(&SettingValue::Bool(true))
    }

    /// Whether a setting applies with the current values (`enabled_when`).
    pub fn active(&self, spec: &SettingSpec) -> bool {
        spec.enabled(|k| {
            self.values.get(k).cloned().or_else(|| self.specs.iter().find(|s| s.key == k).map(|s| s.default.clone()))
        })
    }
    /// Settings of another tool of the same command (`enabled_when = "hub_tool=…"`): left out
    /// of the panel and the command line while that tool is not picked.
    pub fn hidden(&self, spec: &SettingSpec) -> bool {
        if self.code == "BuilderResize" && self.rail_diameter.is_some()
            && matches!(spec.key.as_str(), "rs_ring_size" | "rs_manual_source") {
            return true;
        }
        if self.code == "BuilderProfilePlacer" {
            if self.editing_profile && matches!(spec.key.as_str(), "pp_mode" | "pp_added_stations" | "pp_mirror"
                | "pp_count" | "pp_side_width" | "pp_side_height" | "pp_bottom_width" | "pp_bottom_height") {
                return true;
            }
            if self.rail_diameter.is_some() && matches!(spec.key.as_str(), "pp_size_system" | "pp_ring_size") {
                return true;
            }
            if spec.key == "pp_mirror_rotate" {
                return !matches!(self.value("pp_mode"), Some(SettingValue::Str(v)) if v == "free_place")
                    || self.value("pp_mirror") != Some(&SettingValue::Bool(true));
            }
        }
        if self.code == "BuilderOutsideRingRail" && self.rail_diameter.is_some()
            && matches!(spec.key.as_str(), "orr_size_system" | "orr_ring_size") {
            return true;
        }
        if self.code == "Builder3dPrinting" {
            let blend = matches!(self.value("pr_support_type"), Some(SettingValue::Str(value)) if value == "blend");
            if matches!(spec.key.as_str(), "pr_chain" | "pr_arm_length" | "pr_blend_tension" | "pr_blend_continuity") {
                return !blend || (spec.key == "pr_blend_tension" &&
                    matches!(self.value("pr_blend_continuity"), Some(SettingValue::Str(value)) if value == "position"));
            }
            if blend {
                return !matches!(spec.key.as_str(), "pr_support_type" | "pr_start_diameter" | "pr_end_diameter"
                    | "pr_mirror_x" | "pr_mirror_y");
            }
            if matches!(self.value("pr_support_type"), Some(SettingValue::Str(value)) if value == "tapered_line") {
                let project = self.value("pr_auto_project") != Some(&SettingValue::Bool(false));
                return match spec.key.as_str() {
                    "pr_support_type" | "pr_start_diameter" | "pr_end_diameter"
                    | "pr_auto_project" | "pr_mirror_x" | "pr_mirror_y" => false,
                    "pr_shared_start" => project,
                    "pr_base_z" => !project,
                    _ => true,
                };
            }
            if matches!(spec.key.as_str(), "pr_start_diameter" | "pr_end_diameter"
                | "pr_auto_project" | "pr_shared_start" | "pr_base_z") { return true; }
            let manual_cylinder = matches!(self.value("pr_support_type"), Some(SettingValue::Str(value)) if value == "cylinder")
                && self.value("pr_auto_supports") == Some(&SettingValue::Bool(false));
            if manual_cylinder {
                return !matches!(spec.key.as_str(), "pr_support_type" | "pr_auto_supports" | "pr_diameter"
                    | "pr_cylinder_height" | "pr_define_dimensions" | "pr_mirror_x" | "pr_mirror_y");
            }
            if matches!(spec.key.as_str(), "pr_cylinder_height" | "pr_define_dimensions") { return true; }
        }
        spec.enabled_when.as_ref().is_some_and(|(k, _)| k == "hub_tool") && !self.active(spec)
    }
    /// `Size=1.5`, `Layout=Dàn đều` … in declaration order.
    pub fn tokens(&self) -> Vec<(String, String)> {
        self.specs
            .iter()
            .filter(|spec| self.on_page(spec))
            .filter(|s| !self.hidden(s))
            .map(|s| {
                let v = self.values.get(&s.key).unwrap_or(&s.default);
                (
                    s.key.clone(),
                    format!("{}={}", s.option, display_value(s, v)),
                )
            })
            .collect()
    }
    /// Localized option tokens for command-line chips and layout sketch.
    pub fn tokens_tr(&self, tr: &Tr) -> Vec<(String, String)> {
        self.specs
            .iter()
            .filter(|spec| self.on_page(spec))
            .filter(|spec| !self.hidden(spec))
            // The thumbnail uses the first three tokens. Show Position in Free Place,
            // not the inactive Count left over from the ring set.
            .filter(|s| self.code != "BuilderProfilePlacer" || self.active(s))
            .map(|s| {
                let v = self.values.get(&s.key).unwrap_or(&s.default);
                let opt = if self.mirrored_angle(s) {
                    if tr.lang() == Lang::Vi { "Góc chữ đối xứng" } else { "TextAngleMirrored" }.to_owned()
                } else if tr.lang() == Lang::Vi {
                    let translated = tr.option(&s.option);
                    if translated != s.option {
                        translated
                    } else {
                        localize_field_label(tr, s)
                    }
                } else {
                    s.option.clone()
                };
                (
                    s.key.clone(),
                    format!("{opt}={}", display_value_tr(tr, s, v)),
                )
            })
            .collect()
    }
    /// The setting an option name refers to: its `option`, key or label, case-insensitive,
    /// or a unique prefix of an option name.
    pub fn find(&self, name: &str) -> Option<&SettingSpec> {
        let n = name.trim().to_lowercase();
        let alias = match (self.code.as_str(), n.as_str()) {
            ("BuilderEternity", "width" | "ringwidth") => Some("et_width"),
            ("BuilderAwardRingBuilder", "textanglemirrored") => Some("aw_start_angle"),
            ("BuilderJump", "wire" | "shapeprofiledepth") => Some("jr_wire"),
            ("BuilderJump", "width" | "shapeprofilewidth") => Some("jr_width"),
            ("TextOnCurve", "textheight") => Some("toc_height"),
            ("TextOnCurve", "textspacing") => Some("toc_spacing"),
            _ => None,
        };
        if let Some(key) = alias {
            return self.specs.iter().find(|s| s.key == key);
        }
        if n.is_empty() {
            return None;
        }
        if let Some(s) = self
            .specs
            .iter()
            .filter(|s| !self.hidden(s))
            .find(|s| s.option.to_lowercase() == n || s.key == n || s.label.to_lowercase() == n)
        {
            return Some(s);
        }
        let mut hits = self
            .specs
            .iter()
            .filter(|s| !self.hidden(s))
            .filter(|s| s.option.to_lowercase().starts_with(&n));
        match (hits.next(), hits.next()) {
            (Some(s), None) => Some(s),
            _ => None,
        }
    }
}

/// Whether `s` is Vietnamese text (accented Vietnamese characters or known ASCII Vietnamese
/// manifest labels), while preserving English loanwords (`Pavé`) and math/UI symbols.
pub fn is_vietnamese_text(s: &str) -> bool {
    let lower = s.trim().to_lowercase();
    if lower.is_empty() {
        return false;
    }
    let cleaned = lower.replace("pavé", "pave");
    let has_vi_char = cleaned.chars().any(|c| {
        matches!(
            c,
            'ă' | 'â'
                | 'đ'
                | 'ê'
                | 'ô'
                | 'ơ'
                | 'ư'
                | 'à'
                | 'á'
                | 'ã'
                | 'è'
                | 'é'
                | 'ì'
                | 'í'
                | 'ò'
                | 'ó'
                | 'õ'
                | 'ù'
                | 'ú'
                | 'ý'
                | '\u{1EA0}'..='\u{1EF9}'
        )
    });
    if has_vi_char {
        return true;
    }
    cleaned.contains("chu vi")
        || matches!(
            cleaned.as_str(),
            "dung sai"
                | "cao"
                | "cao y"
                | "cao z"
                | "cao trong z"
                | "cao bezel"
                | "cao profile"
                | "theo"
                | "theo cplane"
                | "theo cplane (f4)"
                | "bi"
                | "bi (sphere)"
                | "giao"
                | "khoen"
                | "ngon ngu"
                | "tieng viet"
        )
}

/// Format an option/command/choice identifier like `RingWidth` or `two_shape` into readable English.
pub fn humanize_ident(raw: &str) -> String {
    let mut tokens: Vec<String> = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = raw.chars().collect();
    for (i, &ch) in chars.iter().enumerate() {
        if !ch.is_ascii_alphanumeric() {
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
            continue;
        }
        let prev = i.checked_sub(1).and_then(|j| chars.get(j)).copied();
        let next = chars.get(i + 1).copied();
        let boundary = match prev {
            Some(p) if p.is_ascii_lowercase() && ch.is_ascii_uppercase() => true,
            Some(p) if p.is_ascii_alphabetic() && ch.is_ascii_digit() => true,
            Some(p) if p.is_ascii_digit() && ch.is_ascii_alphabetic() => true,
            Some(p)
                if p.is_ascii_uppercase()
                    && ch.is_ascii_uppercase()
                    && next.is_some_and(|n| n.is_ascii_lowercase()) =>
            {
                true
            }
            _ => false,
        };
        if boundary && !cur.is_empty() {
            tokens.push(std::mem::take(&mut cur));
        }
        cur.push(ch);
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }
    tokens
        .into_iter()
        .map(|tok| match tok.to_ascii_lowercase().as_str() {
            "id" => "ID".to_owned(),
            "us" => "US".to_owned(),
            "iso" => "ISO".to_owned(),
            "vnm" => "VNM".to_owned(),
            "uv" => "UV".to_owned(),
            "3d" => "3D".to_owned(),
            "cam" => "CAM".to_owned(),
            "msr" => "MSR".to_owned(),
            "subd" => "SubD".to_owned(),
            "cplane" => "CPlane".to_owned(),
            "mm" => "mm".to_owned(),
            _ => {
                let mut c = tok.chars();
                match c.next() {
                    Some(first) => {
                        let mut out = first.to_ascii_uppercase().to_string();
                        out.push_str(&c.as_str().to_ascii_lowercase());
                        out
                    }
                    None => String::new(),
                }
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Command title localized strictly to the active UI language (`Lang::Vi` or `Lang::En`).
pub fn localize_command_title(tr: &Tr, code: &str, label: &str) -> String {
    if tr.lang() == Lang::Vi {
        tr.command(code, label)
    } else if is_vietnamese_text(label) {
        let bare = code
            .strip_prefix("Builder_")
            .or_else(|| code.strip_prefix("Builder"))
            .or_else(|| code.strip_prefix("TopIcon"))
            .or_else(|| code.strip_prefix("gv"))
            .unwrap_or(code);
        humanize_ident(bare)
    } else {
        label.to_owned()
    }
}

/// Setting field label localized strictly to the active UI language (`Lang::Vi` or `Lang::En`).
pub fn localize_field_label(tr: &Tr, spec: &SettingSpec) -> String {
    // "Xoay" has no diacritic. Keep both axis labels and units explicit.
    if tr.lang() == Lang::En {
        match spec.key.as_str() {
            "frp_rotate_y" => return "Rotate Y (°)".into(),
            "frp_rotate_z" => return "Rotate Z (°)".into(),
            _ => {}
        }
    }
    if spec.key == "language" {
        return if tr.lang() == Lang::Vi {
            "Ngôn ngữ"
        } else {
            "Language"
        }
        .to_owned();
    }
    if tr.lang() == Lang::Vi {
        if is_vietnamese_text(&spec.label) {
            spec.label.clone()
        } else {
            let opt = tr.option(&spec.option);
            if opt != spec.option {
                opt
            } else {
                tr.text(&spec.label)
            }
        }
    } else if is_vietnamese_text(&spec.label) {
        humanize_ident(&spec.option)
    } else {
        spec.label.clone()
    }
}

/// Setting choice label localized strictly to the active UI language (`Lang::Vi` or `Lang::En`).
pub fn localize_choice_label(
    tr: &Tr,
    spec: &SettingSpec,
    index: usize,
    choice: &str,
) -> String {
    if spec.key == "language" {
        return match choice {
            "vi" => "Tiếng Việt".to_owned(),
            "en" => "English".to_owned(),
            _ => humanize_ident(choice),
        };
    }
    let raw = spec
        .choice_labels
        .get(index)
        .map(|s| s.as_str())
        .filter(|s| !s.is_empty());
    if tr.lang() == Lang::Vi {
        if let Some(r) = raw.filter(|r| is_vietnamese_text(r)) {
            return r.to_owned();
        }
        let val = tr.value(choice);
        if val != choice {
            return val;
        }
        let opt = tr.option(choice);
        if opt != choice {
            return opt;
        }
        if let Some(r) = raw {
            let rv = tr.value(r);
            if rv != r {
                return rv;
            }
            return tr.text(r);
        }
        tr.text(choice)
    } else if let Some(r) = raw.filter(|r| !is_vietnamese_text(r)) {
        r.to_owned()
    } else {
        match choice {
            "iso" => "ISO (mm)".to_owned(),
            "circumference_inches" => "Circumference (in)".to_owned(),
            "vnm" => "VNM (diameter mm)".to_owned(),
            "vnm_circumference" => "VNM (circumference mm)".to_owned(),
            "cplane" => "CPlane (F4)".to_owned(),
            "plane" => "CPlane".to_owned(),
            "bead" => "Bead".to_owned(),
            "sphere" => "Sphere".to_owned(),
            "intersection" => "Intersection".to_owned(),
            "jump_ring" => "Jump Ring".to_owned(),
            _ => humanize_ident(choice),
        }
    }
}

/// Setting tooltip/description localized strictly to the active UI language.
pub fn localize_description(tr: &Tr, spec: &SettingSpec) -> Option<String> {
    let desc = spec.description.as_deref()?;
    if tr.lang() == Lang::Vi {
        Some(tr.text(desc))
    } else if is_vietnamese_text(desc) {
        None
    } else {
        Some(desc.to_owned())
    }
}

/// Format a setting value strictly according to `tr.lang()`.
pub fn display_value_tr(tr: &Tr, spec: &SettingSpec, v: &SettingValue) -> String {
    match (&spec.kind, v) {
        (Kind::Enum { choices }, SettingValue::Str(s)) => choices
            .iter()
            .position(|c| c == s)
            .map(|i| localize_choice_label(tr, spec, i, s))
            .unwrap_or_else(|| {
                if tr.lang() == Lang::Vi {
                    tr.value(s)
                } else {
                    humanize_ident(s)
                }
            }),
        (Kind::Bool, SettingValue::Bool(b)) => {
            if *b {
                tr.value("Yes")
            } else {
                tr.value("No")
            }
        }
        _ => display_value(spec, v),
    }
}

/// A value as the user reads it: unit for lengths, label for enum choices.
pub fn display_value(spec: &SettingSpec, v: &SettingValue) -> String {
    match (&spec.kind, v) {
        (Kind::Enum { choices }, SettingValue::Str(s)) => choices
            .iter()
            .position(|c| c == s)
            .and_then(|i| spec.choice_labels.get(i).cloned())
            .unwrap_or_else(|| s.clone()),
        (Kind::Bool, SettingValue::Bool(b)) => if *b { "Yes" } else { "No" }.into(),
        (Kind::Float { .. }, SettingValue::Float(f)) => {
            let t = format!("{f:.3}");
            t.trim_end_matches('0').trim_end_matches('.').to_owned()
        }
        _ => v.display(),
    }
}

/// What one line of input meant while a builder is open.
enum BuilderInput<'a> {
    Accept,
    Set(&'a str, &'a str),
    /// A bare option name: toggles a flag, cycles a choice. A word that is not an option
    /// closes the builder and runs as a command.
    Step(&'a str),
}

fn classify(text: &str) -> BuilderInput<'_> {
    let t = text.trim();
    if t.is_empty() {
        return BuilderInput::Accept;
    }
    if let Some((name, value)) = t.split_once('=') {
        return BuilderInput::Set(name.trim(), value.trim());
    }
    BuilderInput::Step(t)
}

/// Feature edges of a triangle mesh: open edges and edges whose faces meet at more than
/// ~20°, so the preview reads as an outline rather than a wireframe of every triangle.
pub fn feature_edges(vertices: &[[f64; 3]], triangles: &[[u32; 3]]) -> Vec<[usize; 2]> {
    fn normal(v: &[[f64; 3]], t: &[u32; 3]) -> [f64; 3] {
        let (a, b, c) = (v[t[0] as usize], v[t[1] as usize], v[t[2] as usize]);
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let w = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let n = [
            u[1] * w[2] - u[2] * w[1],
            u[2] * w[0] - u[0] * w[2],
            u[0] * w[1] - u[1] * w[0],
        ];
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if l > 0.0 {
            [n[0] / l, n[1] / l, n[2] / l]
        } else {
            [0.0; 3]
        }
    }
    let cos_limit = 20f64.to_radians().cos();
    let mut faces: BTreeMap<(usize, usize), Vec<[f64; 3]>> = BTreeMap::new();
    for t in triangles {
        if t.iter().any(|&i| i as usize >= vertices.len()) {
            continue;
        }
        let n = normal(vertices, t);
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            faces.entry((a.min(b), a.max(b))).or_default().push(n);
        }
    }
    faces
        .into_iter()
        .filter(|(_, ns)| {
            ns.len() != 2 || {
                let (p, q) = (ns[0], ns[1]);
                p[0] * q[0] + p[1] * q[1] + p[2] * q[2] < cos_limit
            }
        })
        .map(|((a, b), _)| [a, b])
        .collect()
}

impl Controller {
    pub fn addon_builder(&self) -> Option<&AddonBuilder> {
        self.addon_builder.as_ref()
    }

    /// Open the builder of `code` with the add-on's remembered values.
    pub(super) fn start_addon_builder(&mut self, code: &str) -> Result<()> {
        let host = self
            .addons
            .clone()
            .ok_or(Error::Unsupported("add-on host"))?;
        let info = host
            .lock()
            .map_err(|_| Error::Io("add-on host poisoned".into()))?
            .command_info(code)
            .ok_or(Error::Unsupported("add-on command"))?;
        if self.addon_session.as_ref().is_none_or(|s| s.code != code) {
            self.cancel();
        } else {
            self.cancel_addon_builder();
        }
        self.addon_styles.start(code);
        self.addon_builder = Some(AddonBuilder {
            code: code.to_owned(),
            label: info.command.label.clone(),
            typed: self.addon_typed.get(code).cloned(),
            owner: info.owner,
            addon_name: info.addon_name,
            specs: info.settings.iter().map(|(s, _)| s.clone()).collect(),
            values: info.settings.into_iter().map(|(s, v)| (s.key, v)).collect(),
            revision: 0,
            award_step: 0,
            award_source: None,
            preview_started: false,
            raised_update: None,
            circle_driven: false,
            rail_diameter: None,
            editing_profile: false,
            profile_preview: None,
            preview_key: None,
            preview: BuilderPreview::default(),
            interactive: false,
            clay_bezel_scale: None,
            clay_length_entered: [false; 2],
        });
        // Old builds stored 4 as a valid integer but generated the same stations as 3.
        if code == "BuilderProfilePlacer"
            && let Some(SettingValue::Int(n @ 4)) = self.addon_builder.as_mut().unwrap().values.get_mut("pp_count")
        {
            *n = 3;
        }
        if code == "BuilderMillArea" && self.selection.is_empty() {
            self.set_builder_text("mla_mode", "fixture_outline")?;
        }
        // Object ids belong to this document and this invocation only.
        if code == "BuilderPatternBuilder" {
            for key in ["pat_set1_ids", "pat_set2_ids"] {
                self.addon_builder.as_mut().unwrap().values.insert(key.into(), SettingValue::Str(String::new()));
            }
        }
        self.events.emit(
            crate::command_events::EventKind::Started,
            code,
            "builder",
            None,
        );
        self.refresh_builder_preview();
        Ok(())
    }

    /// Change one builder value from typed text (`2`, `0,25 mm`, `fixed_gap`, a choice label).
    pub fn set_builder_text(&mut self, key: &str, raw: &str) -> Result<()> {
        let b = self
            .addon_builder
            .as_mut()
            .ok_or(Error::Missing("builder"))?;
        let spec = b
            .specs
            .iter()
            .find(|s| s.key == key)
            .ok_or(Error::Missing("builder option"))?;
        // A choice may be typed as its label ("Giữ khe") or by its value ("fixed_gap").
        let raw = match &spec.kind {
            Kind::Enum { choices } => spec
                .choice_labels
                .iter()
                .position(|l| l.eq_ignore_ascii_case(raw.trim()))
                .map(|i| choices[i].clone())
                .or_else(|| {
                    choices
                        .iter()
                        .find(|c| c.eq_ignore_ascii_case(raw.trim()))
                        .or_else(|| {
                            // The Profile Placer guide uses FreePlace, DoubleKnife and YAxis.
                            // Keep the stored enum keys unchanged and accept the panel's spaces.
                            if b.code != "BuilderProfilePlacer"
                                || !matches!(key, "pp_mode" | "pp_shape" | "pp_orient")
                            {
                                return None;
                            }
                            let token = raw.trim().replace(' ', "");
                            choices.iter().find(|c| c.contains('_')
                                && c.replace('_', "").eq_ignore_ascii_case(&token))
                        })
                        .cloned()
                })
                .unwrap_or_else(|| raw.to_owned()),
            _ => raw.to_owned(),
        };
        let value = spec
            .parse_user(&raw)
            .map_err(|e| Error::Io(format!("{}: {e}", spec.label)))?;
        b.prepare_setting_change(key, &value)?;
        b.remember_clay_input(key);
        b.note_raised_change(key);
        b.values.insert(key.to_owned(), value);
        b.revision += 1;
        Ok(())
    }

    /// Change one builder value from a widget (slider, checkbox, choice).
    pub fn set_builder_value(&mut self, key: &str, value: SettingValue) -> Result<()> {
        let b = self
            .addon_builder
            .as_mut()
            .ok_or(Error::Missing("builder"))?;
        let spec = b
            .specs
            .iter()
            .find(|s| s.key == key)
            .ok_or(Error::Missing("builder option"))?;
        // A font picked from the installed fonts (the panel lists them all, as Matrix does):
        // one outside the add-on's own list goes in its "other installed font" value.
        if let (Kind::Enum { choices }, SettingValue::Str(family)) = (&spec.kind, &value)
            && key.ends_with("_font")
        {
            let other = format!("{key}_other");
            if b.specs.iter().any(|s| s.key == other) {
                let (enum_value, other_value) = if choices.contains(family) {
                    (Some(value.clone()), String::new())
                } else {
                    (None, family.clone())
                };
                if b.values.get(&other) != Some(&SettingValue::Str(other_value.clone())) {
                    b.values.insert(other, SettingValue::Str(other_value));
                    b.revision += 1;
                }
                let Some(value) = enum_value else { return Ok(()) };
                if b.values.get(key) != Some(&value) {
                    b.values.insert(key.to_owned(), value);
                    b.revision += 1;
                }
                return Ok(());
            }
        }
        let value = spec
            .validate(&value)
            .map_err(|e| Error::Io(format!("{}: {e}", spec.label)))?;
        b.remember_clay_input(key);
        if b.values.get(key) != Some(&value) {
            b.prepare_setting_change(key, &value)?;
            b.note_raised_change(key);
            b.values.insert(key.to_owned(), value);
            b.revision += 1;
        }
        Ok(())
    }

    /// Toggle a flag or move a choice to the next one (a click on its command-line token).
    pub fn step_builder_value(&mut self, key: &str) -> Result<()> {
        let b = self
            .addon_builder
            .as_ref()
            .ok_or(Error::Missing("builder"))?;
        let spec = b
            .specs
            .iter()
            .find(|s| s.key == key)
            .ok_or(Error::Missing("builder option"))?;
        let next = match (&spec.kind, b.values.get(key)) {
            (Kind::Bool, Some(SettingValue::Bool(v))) => SettingValue::Bool(!v),
            (Kind::Enum { choices }, Some(SettingValue::Str(v))) => {
                let i = choices.iter().position(|c| c == v).unwrap_or(0);
                SettingValue::Str(choices[(i + 1) % choices.len()].clone())
            }
            _ => return Err(Error::Invalid("option needs a value")),
        };
        self.set_builder_value(key, next)
    }

    pub(crate) fn update_raised(&mut self, text: bool) -> Result<()> {
        let b = self.addon_builder.as_mut().ok_or(Error::Missing("builder"))?;
        if !text && b.raised_update == Some("text") {
            return Err(Error::Invalid("Update Text"));
        }
        b.raised_update = text.then_some("ring");
        b.revision += 1;
        self.refresh_builder_preview();
        Ok(())
    }

    pub(crate) fn start_ring_preview(&mut self) -> Result<()> {
        if let Some(b) = self.addon_builder.as_mut() {
            b.preview_started = true;
            self.session_step(lamynus_addon_abi::session::Input::Selection)?;
        }
        Ok(())
    }

    pub(crate) fn set_award_step(&mut self, step: u8) {
        if let Some(b) = self.addon_builder.as_ref()
            && b.award_step == 0 && step != 0
        {
            let source = self.selected_ordered().into_iter().find(|id| {
                self.document().entities.get(id).is_some_and(|entity|
                    matches!(entity.geometry, lamynus_core::geometry::Geometry::Mesh(_)))
            });
            if let Some(b) = self.addon_builder.as_mut() {
                b.award_source = source;
            }
        }
        if let Some(b) = self.addon_builder.as_mut() {
            if step == 0 && b.award_source.take().is_some() {
                b.revision += 1;
            }
            b.award_step = step.min(2);
        }
    }

    pub(crate) fn preview_profile(&mut self, profile: Option<(String, String)>) {
        if let Some(b) = self.addon_builder.as_mut()
            && b.profile_preview != profile
        {
            b.profile_preview = profile;
            b.revision += 1;
            self.refresh_builder_preview();
        }
    }

    /// Back to the values the add-on ships with.
    pub fn reset_builder_defaults(&mut self) {
        if self.addon_builder.as_ref().is_some_and(|b| b.code == "BuilderBooleanBuilder") {
            self.cancel_boolean_builder_worker();
            self.clear_selection();
            if let Some(s) = self.addon_session.as_mut() {
                s.reset_boolean_inputs();
            }
        }
        if let Some(b) = self.addon_builder.as_mut() {
            b.award_source = None;
            b.raised_update = None;
            b.award_step = 0;
            b.profile_preview = None;
            b.clay_length_entered = [false; 2];
            let edit_mirror = b.editing_profile.then(|| b.value("pp_mirror").cloned()).flatten();
            b.values = b
                .specs
                .iter()
                .map(|s| (s.key.clone(), s.default.clone()))
                .collect();
            if let Some(mirror) = edit_mirror {
                b.values.insert("pp_mode".into(), SettingValue::Str("free_place".into()));
                b.values.insert("pp_mirror".into(), mirror);
            }
            if let Some(scale) = b.clay_bezel_scale {
                for key in AddonBuilder::CLAY_LENGTHS {
                    if let Some(SettingValue::Float(v)) = b.values.get_mut(key) { *v *= scale; }
                }
            }
            b.revision += 1;
        }
        if self.addon_builder.as_ref().is_some_and(|b| b.code == "BuilderBooleanBuilder")
            && let Err(error) = self.session_step(lamynus_addon_abi::session::Input::Start) {
            self.addon_messages.push(error.to_string());
        }
    }

    /// Recompute the preview when the values, the selection or the document changed.
    /// Cheap when nothing changed; the UI calls it every frame while a builder is open.
    pub fn refresh_builder_preview(&mut self) {
        // An interactive builder shows what its session last answered. The session can answer
        // after the builder opened (a command started on a preselected stone previews at
        // once), so this is read every frame, not only when the key below changes.
        if let (Some(b), Some(s)) = (self.addon_builder.as_mut(), self.addon_session.as_ref())
            && b.interactive
        {
            b.editing_profile = s.profile_edit.is_some();
            b.rail_diameter = if b.code == "BuilderResize" {
                s.reply.state["rs_detected_diameter"].as_f64()
            } else {
                s.reply.state["ring_diameter"].as_f64()
            };
            b.circle_driven = s.reply.state["circle_driven"].as_bool().unwrap_or(false);
            let explicit_ready = s.reply.state.get("can_accept").and_then(serde_json::Value::as_bool);
            let raw_count = s.reply.preview.len() + s.reply.preview_transforms.len();
            b.preview.count = match explicit_ready {
                Some(false) => 0,
                Some(true) => raw_count.max(1),
                None => raw_count,
            };
            b.preview.messages = s.reply.messages.clone();
            b.preview.error = s.reply.error.clone();
        }
        let Some(b) = self.addon_builder.as_ref() else {
            return;
        };
        let key = (
            b.revision,
            self.selection_revision,
            self.document().context_revision,
        );
        if b.preview_key == Some(key) {
            return;
        }
        if b.interactive {
            // The session draws the preview; tell it the panel values changed.
            let changed = b.preview_key.is_some_and(|old| old.0 != key.0);
            if let Some(b) = self.addon_builder.as_mut() {
                b.preview_key = Some(key);
            }
            if changed {
                let _ = self.session_step(lamynus_addon_abi::session::Input::Selection);
            }
            if let (Some(b), Some(s)) = (self.addon_builder.as_mut(), self.addon_session.as_ref()) {
                let explicit_ready = s.reply.state.get("can_accept").and_then(serde_json::Value::as_bool);
                let raw_count = s.reply.preview.len() + s.reply.preview_transforms.len();
                b.preview.count = match explicit_ready {
                    Some(false) => 0,
                    Some(true) => raw_count.max(1),
                    None => raw_count,
                };
                b.preview.messages = s.reply.messages.clone();
                b.preview.error = s.reply.error.clone();
            }
            return;
        }
        let (code, values) = (b.code.clone(), b.values.clone());
        let to_mm = self.document().page_unit.factor();
        let preview = match self.addon_invocation(&code, &values) {
            Err(e) => BuilderPreview {
                error: Some(e.to_string()),
                ..Default::default()
            },
            Ok(out) => {
                let mut edges = Vec::new();
                let mut triangles = Vec::new();
                for m in &out.meshes {
                    for t in &m.triangles {
                        if triangles.len() >= 40_000 { break; }
                        let p = |i: u32| m.vertices.get(i as usize).map(|p| [p[0] / to_mm, p[1] / to_mm, p[2] / to_mm]);
                        if let (Some(a), Some(b), Some(c)) = (p(t[0]), p(t[1]), p(t[2])) {
                            triangles.push([a, b, c]);
                        }
                    }
                    for [a, c] in feature_edges(&m.vertices, &m.triangles) {
                        let (p, q) = (m.vertices[a], m.vertices[c]);
                        edges.push([
                            [p[0] / to_mm, p[1] / to_mm, p[2] / to_mm],
                            [q[0] / to_mm, q[1] / to_mm, q[2] / to_mm],
                        ]);
                    }
                }
                BuilderPreview {
                    edges,
                    triangles,
                    count: out.meshes.len(),
                    messages: out.messages,
                    error: None,
                }
            }
        };
        if let Some(b) = self.addon_builder.as_mut() {
            b.preview = preview;
            b.preview_key = Some(key);
        }
    }

    /// Enter / Accept: create the result with the builder's values, remember them, close.
    pub fn accept_addon_builder(&mut self) -> Result<()> {
        if self.boolean_builder_worker_preview() && self.addon_builder.as_ref().is_some_and(|b| b.code == "BuilderBooleanBuilder") {
            return self.promote_boolean_builder_preview();
        }
        let b = self
            .addon_builder
            .clone()
            .ok_or(Error::Missing("builder"))?;
        if b.interactive {
            self.session_step(lamynus_addon_abi::session::Input::Enter)?;
            // session_step stores ordinary defaults and leaves MSR edits local.
            return Ok(());
        }
        let created = self.run_addon_with(&b.code, &b.values, &b.label)?;
        if created == 0 {
            // Nothing to place (no curve, curve too short): the builder stays open so the
            // user can pick a curve or change a value; the reason is already reported.
            return Err(Error::Invalid("nothing to create"));
        }
        self.store_builder_values(&b);
        self.addon_builder = None;
        Ok(())
    }

    pub(super) fn store_builder_values(&mut self, b: &AddonBuilder) {
        let mut normalized;
        let values = if b.code == "BuilderMillArea" && matches!(b.value("mla_mode"), Some(SettingValue::Str(v)) if v == "fixture_outline") {
            normalized = b.values.clone();
            normalized.remove("mla_mode");
            &normalized
        } else if b.code == "BuilderPatternBuilder" {
            normalized = b.values.clone();
            for key in ["pat_set1_ids", "pat_set2_ids"] {
                normalized.insert(key.into(), SettingValue::Str(String::new()));
            }
            &normalized
        } else if let Some(scale) = b.clay_bezel_scale {
            normalized = b.values.clone();
            for key in AddonBuilder::CLAY_LENGTHS {
                if let Some(SettingValue::Float(v)) = normalized.get_mut(key) { *v /= scale; }
            }
            &normalized
        } else {
            &b.values
        };
        if let Some(host) = self.addons.clone()
            && let Ok(mut h) = host.lock()
            && let Err(e) = h.store_settings(&b.owner, values)
        {
            self.addon_messages
                .push(format!("Không lưu được thông số mặc định: {e}"));
        }
    }

    /// Esc / Cancel: close the builder; nothing is created or stored.
    pub fn cancel_addon_builder(&mut self) -> bool {
        if self.addon_builder.as_ref().is_some_and(|builder| matches!(builder.code.as_str(), "BuilderRingRail" | "TopIconRingRail")) { self.ring_rail_replace = None; }
        match self.addon_builder.take() {
            Some(b) => {
                self.events.emit(
                    crate::command_events::EventKind::Finished,
                    &b.code,
                    "cancelled",
                    Some(crate::command_events::EventOutcome::Cancelled),
                );
                true
            }
            None => false,
        }
    }

    /// A line typed while a builder is open. `Ok(true)` = consumed by the builder;
    /// `Ok(false)` = not an option, the builder closed and the caller runs the text.
    pub(super) fn submit_builder_text(&mut self, text: &str) -> Result<bool> {
        let Some(b) = self.addon_builder.as_ref() else {
            return Ok(false);
        };
        match classify(text) {
            BuilderInput::Accept => self.accept_addon_builder().map(|_| true),
            BuilderInput::Set(name, value) => {
                let key = b
                    .find(name)
                    .map(|s| s.key.clone())
                    .ok_or_else(|| {
                        let title = localize_command_title(&self.tr, &b.code, &b.label);
                        Error::Io(if self.tr.lang() == Lang::Vi {
                            format!("{title}: không có tuỳ chọn {name:?}")
                        } else {
                            format!("{title}: unknown option {name:?}")
                        })
                    })?;
                self.set_builder_text(&key, value).map(|_| true)
            }
            BuilderInput::Step(name) => match b.find(name).map(|s| (s.key.clone(), s.kind.clone()))
            {
                Some((key, Kind::Bool | Kind::Enum { .. })) => {
                    self.step_builder_value(&key).map(|_| true)
                }
                Some(_) => {
                    let title = localize_command_title(&self.tr, &b.code, &b.label);
                    let opt = b.find(name).map(|s| s.option.as_str()).unwrap_or(name);
                    Err(Error::Io(if self.tr.lang() == Lang::Vi {
                        format!("{title}: gõ {opt}=giá trị")
                    } else {
                        format!("{title}: type {opt}=value")
                    }))
                }
                None => {
                    self.cancel_addon_builder();
                    Ok(false)
                }
            },
        }
    }

    /// The command-line prompt while a builder is open.
    pub(super) fn addon_builder_prompt(&self) -> Option<String> {
        let b = self.addon_builder.as_ref()?;
        let curves = self
            .selection
            .iter()
            .filter_map(|id| self.document().entities.get(id))
            .filter(|e| matches!(e.geometry, lamynus_core::geometry::Geometry::Curve(_)))
            .count();
        let vi = self.tr.lang() == Lang::Vi;
        let title = localize_command_title(&self.tr, &b.code, &b.label);
        Some(if vi {
            if curves == 0 {
                format!("{title}: chọn đường cong (Esc huỷ): ")
            } else {
                format!(
                    "{title}: chỉnh thông số, Enter = đặt {} viên (Esc huỷ): ",
                    b.preview.count
                )
            }
        } else if curves == 0 {
            format!("{title}: select curve (Esc to cancel): ")
        } else {
            format!(
                "{title}: adjust options, Enter = apply ({}) (Esc to cancel): ",
                b.preview.count
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_lines_are_classified() {
        assert!(matches!(classify("  "), BuilderInput::Accept));
        assert!(matches!(classify("Size=2"), BuilderInput::Set("Size", "2")));
        assert!(matches!(
            classify("size = 0,5 mm"),
            BuilderInput::Set("size", "0,5 mm")
        ));
        assert!(matches!(classify("Layout"), BuilderInput::Step("Layout")));
    }

    #[test]
    fn a_closed_box_outline_has_its_twelve_edges() {
        let v = [
            [0., 0., 0.],
            [1., 0., 0.],
            [1., 1., 0.],
            [0., 1., 0.],
            [0., 0., 1.],
            [1., 0., 1.],
            [1., 1., 1.],
            [0., 1., 1.],
        ];
        let t = [
            [0, 2, 1],
            [0, 3, 2],
            [4, 5, 6],
            [4, 6, 7],
            [0, 1, 5],
            [0, 5, 4],
            [1, 2, 6],
            [1, 6, 5],
            [2, 3, 7],
            [2, 7, 6],
            [3, 0, 4],
            [3, 4, 7],
        ];
        // The face diagonals are flat (0°) and drop out; the 12 cube edges stay.
        assert_eq!(feature_edges(&v, &t).len(), 12);
    }
}
