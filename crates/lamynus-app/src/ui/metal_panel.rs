// SPDX-License-Identifier: LGPL-2.1-or-later
//! Dedicated floating/dockable Metal Weights panel (`LAMYNUS-L2-04-19`).
use super::{MatrixApp, theme};
use crate::session::{
    measure::Measurement,
    metal::MetalReportKind,
};
use eframe::egui::{self, RichText};
use lamynus_core::metal_weight::{GRAMS_PER_CHI, grams_to_chi};

fn is_highlight_alloy(id: &str) -> bool {
    matches!(
        id,
        "gold_24k"
            | "gold_18k_yellow"
            | "gold_18k_white"
            | "gold_14k_yellow"
            | "gold_14k_white"
            | "platinum_950"
            | "sterling_silver"
    )
}

fn format_chi(grams: f64) -> String {
    let chi = grams_to_chi(grams).unwrap_or(grams / GRAMS_PER_CHI);
    format!("{chi:.3}")
}

fn format_catalog_tsv(catalog: &crate::session::metal::MetalCatalogReport) -> String {
    let mut lines = vec![String::from("Metal\tDensity(g/cm3)\tVolume(mm3)\tGrams(g)\tDWT\tChi(VN)\tUncertainty(g)")];
    for (name, breakdown) in &catalog.estimates {
        let density = breakdown.entries.first().map(|e| e.density_g_cm3).unwrap_or(0.0);
        let chi = grams_to_chi(breakdown.total_grams).unwrap_or(0.0);
        lines.push(format!(
            "{name}\t{density:.2}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}",
            breakdown.total_volume_mm3,
            breakdown.total_grams,
            breakdown.total_dwt,
            chi,
            breakdown.total_uncertainty_grams
        ));
    }
    lines.join("\n")
}

fn format_report_tsv(report: &crate::session::metal::MetalWeightReport) -> String {
    let chi = grams_to_chi(report.grams).unwrap_or(0.0);
    let mut lines = vec![format!(
        "Total\t{}\t{:.3} mm3\t{:.3} g\t{:.3} dwt\t{:.3} chi\t±{:.3} g",
        report.material_id, report.volume_mm3, report.grams, report.dwt, chi, report.uncertainty_grams
    )];
    if !report.parts.is_empty() {
        lines.push(String::from("Object\tMaterial\tVolume(mm3)\tGrams(g)\tDWT\tChi(VN)"));
        for part in &report.parts {
            let part_chi = grams_to_chi(part.grams).unwrap_or(0.0);
            lines.push(format!(
                "{}\t{}\t{:.3}\t{:.3}\t{:.3}\t{:.3}",
                part.label, part.material_id, part.volume_mm3, part.grams, part.dwt, part_chi
            ));
        }
    }
    lines.join("\n")
}

impl MatrixApp {
    pub(super) fn metal_weights_panel_ui(&mut self, ui: &mut egui::Ui) {
        let vi = self.controller.tr().lang() == lamynus_addons::i18n::Lang::Vi;
        let summary = self.controller.metal_selection_summary();

        // Selection summary & quick "Metal Only" filter for .3dm files with gems/curves.
        egui::Frame::new()
            .fill(theme::TOOL_FIELD)
            .stroke(egui::Stroke::new(1., theme::EDGE))
            .corner_radius(4)
            .inner_margin(6)
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let sel_text = if summary.total == 0 {
                        if vi {
                            "Chưa chọn vật thể — bấm \"Chỉ lấy kim loại\" hoặc chọn khối kín trong khung nhìn."
                                .to_owned()
                        } else {
                            "No selection — click \"Metal Only\" or pick closed solids in the viewport."
                                .to_owned()
                        }
                    } else if vi {
                        format!(
                            "Đang chọn: {} ({} B-Rep · {} 3DM · {} Mesh · {} Instance · {} Đá quý · {} Khác)",
                            summary.total,
                            summary.breps,
                            summary.native_breps,
                            summary.meshes,
                            summary.instances,
                            summary.gems,
                            summary.other
                        )
                    } else {
                        format!(
                            "Selected: {} ({} B-Rep · {} 3DM · {} Mesh · {} Instance · {} Gems · {} Other)",
                            summary.total,
                            summary.breps,
                            summary.native_breps,
                            summary.meshes,
                            summary.instances,
                            summary.gems,
                            summary.other
                        )
                    };
                    ui.label(RichText::new(sel_text).color(theme::MUTED));
                    let filter_label = if vi { "Chỉ lấy kim loại" } else { "Metal Only" };
                    let filter_hover = if vi {
                        "Lọc giữ lại các khối kim loại (bỏ qua đá quý & đường cong), hoặc chọn toàn bộ kim loại đang hiển thị nếu chưa chọn gì"
                    } else {
                        "Keep only metal solids (exclude gems & curves), or select all visible metal bodies when nothing is selected"
                    };
                    if ui.button(filter_label).on_hover_text(filter_hover).clicked() {
                        match self.controller.select_metal_candidates() {
                            Ok(count) => {
                                self.controller.set_last_metal_error(None);
                                self.status.info(&if vi {
                                    format!("Đã chọn {count} khối kim loại")
                                } else {
                                    format!("Selected {count} metal object(s)")
                                });
                            }
                            Err(error) => self.feedback(Err(error)),
                        }
                    }
                });
            });

        ui.add_space(4.);

        // Material mode & density filters.
        let materials: Vec<_> = self
            .controller
            .metal_registry()
            .iter()
            .map(|material| (material.id.clone(), material.name.clone()))
            .collect();
        let mut use_object_materials = self.controller.metal_panel_object_materials();
        if ui
            .checkbox(
                &mut use_object_materials,
                if vi { "Dùng vật liệu đối tượng" } else { "Use Object Materials" },
            )
            .changed()
        {
            self.controller
                .set_metal_panel_object_materials(use_object_materials);
        }

        if use_object_materials {
            ui.label(
                RichText::new(if self.metal_catalog_path.is_some() {
                    if vi {
                        "Gán khối lượng riêng cho từng vật liệu kết xuất (lưu cho tài liệu này)."
                    } else {
                        "Assign a density to each render material (saved for this document)."
                    }
                } else if vi {
                    "Gán khối lượng riêng cho từng vật liệu kết xuất (trong phiên này)."
                } else {
                    "Assign a density to each render material (this session)."
                })
                .color(theme::MUTED),
            );
            let render_materials: Vec<_> = self
                .controller
                .document()
                .exchange
                .materials
                .values()
                .map(|material| (material.id, material.name.clone()))
                .collect();
            if render_materials.is_empty() {
                ui.label(if vi {
                    "Chưa có vật liệu kết xuất trong tài liệu."
                } else {
                    "No render materials in this document."
                });
            }
            for (id, name) in render_materials {
                self.metal_binding_ui(ui, id, &name, &materials);
            }
        } else {
            let (mut reference, mut user) = self.controller.metal_panel_filters();
            ui.horizontal_wrapped(|ui| {
                let mut gv = false;
                ui.add_enabled(false, egui::Checkbox::new(&mut gv, "GV"))
                    .on_disabled_hover_text(if vi {
                        "Danh mục vật liệu Gemvision không khả dụng"
                    } else {
                        "Gemvision material catalog is not available"
                    });
                ui.checkbox(&mut reference, if vi { "Tham chiếu Lamynus" } else { "Lamynus reference" });
                ui.checkbox(&mut user, if vi { "Người dùng" } else { "User" });
                ui.add_space(6.);
                self.controller.set_metal_panel_filters(reference, user);
                let visible: Vec<_> = materials
                    .iter()
                    .filter(|(id, _)| {
                        if self.controller.metal_registry().is_reference(id) {
                            reference
                        } else {
                            user
                        }
                    })
                    .collect();
                let mut material = self.controller.metal_panel_material().map(str::to_owned);
                if material.as_ref().is_some_and(|id| {
                    !visible
                        .iter()
                        .any(|(candidate, _)| candidate.eq_ignore_ascii_case(id))
                }) {
                    material = None;
                    let _ = self.controller.set_metal_panel_material(None);
                }
                let all_materials = if vi {
                    "Tất cả vật liệu hiển thị"
                } else {
                    "All visible materials"
                };
                let selected = material
                    .as_ref()
                    .and_then(|id| {
                        visible
                            .iter()
                            .find(|(candidate, _)| candidate.eq_ignore_ascii_case(id))
                    })
                    .map(|(_, name)| name.as_str())
                    .unwrap_or(all_materials);
                egui::ComboBox::from_id_salt("metal-weight-material")
                    .selected_text(selected)
                    .width(210.)
                    .height(360.)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut material, None, all_materials);
                        for (id, name) in visible {
                            ui.selectable_value(&mut material, Some(id.clone()), name);
                        }
                    });
                if material.as_deref() != self.controller.metal_panel_material() {
                    let result = self.controller.set_metal_panel_material(material.as_deref());
                    self.feedback(result);
                }
            });
        }

        ui.add_space(4.);

        // Primary action bar.
        let mut calculate = false;
        let mut close = false;
        #[cfg(feature = "occt-brep")]
        let mut cancel_calculation = false;
        let calc_label = if vi { "Tính toán" } else { "Calculate" };
        let cancel_calc_label = if vi { "Huỷ tính" } else { "Cancel calculation" };
        let copy_label = if vi { "Sao chép" } else { "Copy" };
        let close_label = if vi { "Đóng" } else { "Close" };

        let show_catalog = match self.controller.last_metal_kind() {
            Some(MetalReportKind::Catalog) => self.controller.metal_catalog_report().is_some(),
            Some(MetalReportKind::Single) => false,
            None => self.controller.metal_catalog_report().is_some(),
        };
        let copy_payload = if show_catalog {
            self.controller
                .metal_catalog_report()
                .map(format_catalog_tsv)
        } else {
            self.controller.metal_report().map(format_report_tsv)
        };

        ui.horizontal_wrapped(|ui| {
            #[cfg(feature = "occt-brep")]
            {
                let enabled =
                    !self.controller.metal_worker_pending() && !self.controller.metal_worker_active();
                calculate = ui.add_enabled(enabled, theme::apply_button(calc_label)).clicked();
            }
            #[cfg(not(feature = "occt-brep"))]
            {
                calculate = ui.add(theme::apply_button(calc_label)).clicked();
            }
            #[cfg(feature = "occt-brep")]
            if self.controller.metal_worker_pending() {
                cancel_calculation = ui.button(cancel_calc_label).clicked();
            }
            if let Some(tsv) = &copy_payload
                && ui.button(copy_label).clicked()
            {
                ui.ctx().copy_text(tsv.clone());
                self.status.info(if vi {
                    "Đã sao chép bảng cân nặng"
                } else {
                    "Copied metal weights table"
                });
            }
            close = ui.button(close_label).clicked();

            #[cfg(feature = "occt-brep")]
            if self.controller.metal_worker_pending() {
                ui.spinner();
                ui.label(if vi { "Đang tính…" } else { "Calculating…" });
            } else if self.controller.metal_worker_active() {
                ui.label(if vi { "Đang huỷ…" } else { "Canceling…" });
            }
        });

        #[cfg(feature = "occt-brep")]
        if cancel_calculation {
            self.controller.cancel_metal_worker();
        }
        if calculate {
            let result = self.controller.calculate_metal_panel();
            self.feedback(result);
            ui.ctx().request_repaint();
        }
        if close {
            self.controller.close_metal_panel();
            return;
        }

        if let Some(err) = self.controller.last_metal_error() {
            ui.add_space(3.);
            ui.colored_label(theme::ERROR, err);
        }

        ui.separator();

        // Dedicated readable results section.
        if show_catalog {
            if let Some(catalog) = self.controller.metal_catalog_report().cloned() {
                let (vol_mm3, count) = catalog
                    .estimates
                    .first()
                    .map(|(_, b)| (b.total_volume_mm3, b.entries.len()))
                    .unwrap_or((0.0, 0));
                let vol_cm3 = vol_mm3 / 1000.0;
                egui::Frame::new()
                    .fill(theme::TOOL_FIELD)
                    .stroke(egui::Stroke::new(1., theme::EDGE))
                    .corner_radius(4)
                    .inner_margin(6)
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(if vi {
                                    format!("Tổng thể tích ({count} khối):")
                                } else {
                                    format!("Total Volume ({count} object(s)):")
                                })
                                .color(theme::MUTED),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "{} mm³  ({} cm³)",
                                    Measurement::format_value(vol_mm3),
                                    Measurement::format_value(vol_cm3)
                                ))
                                .strong()
                                .color(theme::TITLE),
                            );
                        });
                    });
                ui.add_space(4.);
                egui::ScrollArea::vertical()
                    .id_salt("metal-catalog-results")
                    .max_height(240.)
                    .show(ui, |ui| {
                        egui::Grid::new("metal-catalog-table")
                            .striped(true)
                            .num_columns(6)
                            .spacing([10., 4.])
                            .show(ui, |ui| {
                                ui.label(RichText::new(if vi { "Kim loại" } else { "Metal" }).strong().color(theme::TITLE));
                                ui.label(RichText::new("g/cm³").strong().color(theme::TITLE));
                                ui.label(RichText::new("Gram (g)").strong().color(theme::TITLE));
                                ui.label(RichText::new("DWT").strong().color(theme::TITLE));
                                ui.label(RichText::new(if vi { "Chỉ (VN)" } else { "Chỉ (3.75g)" }).strong().color(theme::TITLE));
                                ui.label(RichText::new("± g").strong().color(theme::TITLE));
                                ui.end_row();
                                for (name, breakdown) in &catalog.estimates {
                                    let mat_id = breakdown
                                        .entries
                                        .first()
                                        .map(|e| e.material_id.as_str())
                                        .unwrap_or("");
                                    let density = breakdown
                                        .entries
                                        .first()
                                        .map(|e| e.density_g_cm3)
                                        .unwrap_or(0.0);
                                    let hi = is_highlight_alloy(mat_id);
                                    let name_color = if hi { theme::INK } else { theme::MUTED };
                                    let display_name = if hi { format!("★ {name}") } else { name.clone() };
                                    ui.label(RichText::new(display_name).color(name_color));
                                    ui.label(format!("{density:.2}"));
                                    ui.label(
                                        RichText::new(format!("{:.3} g", breakdown.total_grams))
                                            .strong()
                                            .color(if hi { theme::ACCENT } else { theme::INK }),
                                    );
                                    ui.label(format!("{:.3}", breakdown.total_dwt));
                                    let chi = grams_to_chi(breakdown.total_grams).unwrap_or(0.0);
                                    ui.label(format_chi(breakdown.total_grams)).on_hover_text(
                                        format!("{:.2} phân (1 chỉ = 3.75 g)", chi * 10.0),
                                    );
                                    ui.label(
                                        RichText::new(format!("±{:.3}", breakdown.total_uncertainty_grams))
                                            .color(theme::MUTED),
                                    );
                                    ui.end_row();
                                }
                            });
                    });
            }
        } else if let Some(report) = self.controller.metal_report().cloned() {
            let chi = grams_to_chi(report.grams).unwrap_or(0.0);
            let vol_cm3 = report.volume_mm3 / 1000.0;
            egui::Frame::new()
                .fill(theme::TOOL_FIELD)
                .stroke(egui::Stroke::new(1., theme::EDGE))
                .corner_radius(4)
                .inner_margin(6)
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} ({} g/cm³)",
                                report.material_id,
                                Measurement::format_value(report.density_g_cm3)
                            ))
                            .strong()
                            .color(theme::TITLE),
                        );
                        ui.label(
                            RichText::new(format!(
                                "• {} mm³ ({} cm³)",
                                Measurement::format_value(report.volume_mm3),
                                Measurement::format_value(vol_cm3)
                            ))
                            .color(theme::MUTED),
                        );
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(format!("{} g", Measurement::format_value(report.grams)))
                                .strong()
                                .size(15.)
                                .color(theme::ACCENT),
                        );
                        ui.label(
                            RichText::new(format!("• {} dwt", Measurement::format_value(report.dwt)))
                                .strong()
                                .color(theme::INK),
                        );
                        ui.label(
                            RichText::new(format!("• {chi:.3} chỉ ({:.2} phân)", chi * 10.0))
                                .strong()
                                .color(theme::TITLE),
                        );
                        if report.uncertainty_grams > 0.0 {
                            ui.label(
                                RichText::new(format!(
                                    "• ±{} g",
                                    Measurement::format_value(report.uncertainty_grams)
                                ))
                                .color(theme::MUTED),
                            );
                        }
                    });
                });
            if !report.parts.is_empty() {
                ui.add_space(4.);
                egui::ScrollArea::vertical()
                    .id_salt("metal-parts-results")
                    .max_height(190.)
                    .show(ui, |ui| {
                        egui::Grid::new("metal-parts-table")
                            .striped(true)
                            .num_columns(6)
                            .spacing([8., 4.])
                            .show(ui, |ui| {
                                ui.label(RichText::new(if vi { "Đối tượng" } else { "Object" }).strong().color(theme::TITLE));
                                ui.label(RichText::new(if vi { "Vật liệu" } else { "Material" }).strong().color(theme::TITLE));
                                ui.label(RichText::new("mm³").strong().color(theme::TITLE));
                                ui.label(RichText::new("g").strong().color(theme::TITLE));
                                ui.label(RichText::new("dwt").strong().color(theme::TITLE));
                                ui.label(RichText::new("Chỉ").strong().color(theme::TITLE));
                                ui.end_row();
                                for part in &report.parts {
                                    ui.label(&part.label);
                                    ui.label(&part.material_id);
                                    ui.label(Measurement::format_value(part.volume_mm3));
                                    ui.label(RichText::new(format!("{:.3}", part.grams)).strong().color(theme::ACCENT));
                                    ui.label(format!("{:.3}", part.dwt));
                                    ui.label(format_chi(part.grams));
                                    ui.end_row();
                                }
                            });
                    });
            }
        } else {
            ui.label(
                RichText::new(if vi {
                    "Chọn khối B-Rep, 3DM hoặc Mesh kín rồi bấm Tính toán để xem bảng cân nặng theo từng loại vàng / bạc / platin."
                } else {
                    "Select closed B-Rep, 3DM, or Mesh solids and click Calculate to view weights across alloys."
                })
                .color(theme::MUTED),
            );
        }

        ui.separator();

        // Compact user material catalog editor (keeps all test memory IDs and exact labels).
        let mut add_user = false;
        let mut cancel_edit = false;
        let mut edit_user = None;
        let mut delete_user = None;
        let entries = self.user_metal_catalog.materials.clone();
        egui::CollapsingHeader::new(if vi {
            "Thêm vật liệu riêng"
        } else {
            "Add user material"
        })
        .show(ui, |ui| {
            for entry in &entries {
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("{} ({} · {:.2} g/cm³)", entry.name, entry.id, entry.density_g_cm3));
                    let edit = ui.small_button(if vi { "Sửa" } else { "Edit" });
                    let delete = ui.small_button(if vi { "Xoá" } else { "Delete" });
                    ui.ctx().memory_mut(|memory| {
                        memory
                            .data
                            .insert_temp(egui::Id::new(("metal-user-edit", &entry.id)), edit.rect);
                        memory
                            .data
                            .insert_temp(egui::Id::new(("metal-user-delete", &entry.id)), delete.rect);
                    });
                    if edit.clicked() {
                        edit_user = Some(entry.clone());
                    }
                    if delete.clicked() {
                        delete_user = Some(entry.id.clone());
                    }
                });
            }
            let mut id_rect = egui::Rect::NOTHING;
            let mut name_rect = egui::Rect::NOTHING;
            let mut density_rect = egui::Rect::NOTHING;
            let mut provenance_rect = egui::Rect::NOTHING;
            egui::Grid::new("metal-user-form")
                .num_columns(4)
                .spacing([6., 4.])
                .show(ui, |ui| {
                    ui.label("ID");
                    id_rect = ui
                        .add_enabled(
                            self.builder_ui.metal_editing.is_none(),
                            egui::TextEdit::singleline(&mut self.builder_ui.metal_user_id)
                                .desired_width(130.),
                        )
                        .rect;
                    ui.label(if vi { "Tên" } else { "Name" });
                    name_rect = ui
                        .add(
                            egui::TextEdit::singleline(&mut self.builder_ui.metal_user_name)
                                .desired_width(150.),
                        )
                        .rect;
                    ui.end_row();

                    ui.label(if vi { "Tỉ trọng (g/cm³)" } else { "Density (g/cm³)" });
                    density_rect = ui
                        .add(
                            egui::TextEdit::singleline(&mut self.builder_ui.metal_user_density)
                                .desired_width(130.),
                        )
                        .rect;
                    ui.label(if vi { "Sai số (%)" } else { "Uncertainty (%)" });
                    ui.add(
                        egui::TextEdit::singleline(&mut self.builder_ui.metal_user_uncertainty)
                            .desired_width(150.),
                    );
                    ui.end_row();

                    ui.label(if vi { "Nguồn" } else { "Density source" });
                    provenance_rect = ui
                        .add(
                            egui::TextEdit::singleline(&mut self.builder_ui.metal_user_provenance)
                                .desired_width(130.),
                        )
                        .rect;
                    if self.metal_catalog_path.is_none() {
                        ui.label(
                            RichText::new(if vi { "Chỉ lưu phiên này" } else { "Session only" })
                                .color(theme::MUTED),
                        );
                    } else {
                        ui.label("");
                    }
                    ui.label("");
                    ui.end_row();
                });
            for (key, rect) in [
                ("id", id_rect),
                ("name", name_rect),
                ("density", density_rect),
                ("provenance", provenance_rect),
            ] {
                ui.ctx().memory_mut(|memory| {
                    memory
                        .data
                        .insert_temp(egui::Id::new(("metal-user-field", key)), rect);
                });
            }
            ui.horizontal_wrapped(|ui| {
                add_user = ui
                    .button(if self.builder_ui.metal_editing.is_some() {
                        if vi { "Lưu thay đổi" } else { "Save changes" }
                    } else if vi {
                        "Lưu vật liệu"
                    } else {
                        "Save material"
                    })
                    .clicked();
                if self.builder_ui.metal_editing.is_some() {
                    cancel_edit = ui
                        .button(if vi { "Huỷ sửa" } else { "Cancel edit" })
                        .clicked();
                }
            });
        });

        if let Some(entry) = edit_user {
            self.builder_ui.metal_user_id = entry.id.clone();
            self.builder_ui.metal_user_name = entry.name;
            self.builder_ui.metal_user_density = entry.density_g_cm3.to_string();
            self.builder_ui.metal_user_provenance = entry.provenance;
            self.builder_ui.metal_user_uncertainty = entry.uncertainty_percent.to_string();
            self.builder_ui.metal_editing = Some(entry.id);
        }
        if let Some(id) = delete_user {
            let result = self.delete_user_metal(&id);
            if result.is_ok()
                && self.builder_ui.metal_editing.as_deref() == Some(id.as_str())
            {
                cancel_edit = true;
            }
            self.feedback(result);
        }
        if cancel_edit {
            self.builder_ui.metal_user_id.clear();
            self.builder_ui.metal_user_name.clear();
            self.builder_ui.metal_user_density.clear();
            self.builder_ui.metal_user_provenance.clear();
            self.builder_ui.metal_user_uncertainty.clear();
            self.builder_ui.metal_editing = None;
        }
        if add_user {
            let editing = self.builder_ui.metal_editing.is_some();
            let result = self
                .builder_ui
                .metal_user_density
                .parse::<f64>()
                .map_err(|_| lamynus_core::Error::Invalid("metal material density"))
                .and_then(|density| {
                    lamynus_core::metal_weight::MetalMaterial::new(
                        &self.builder_ui.metal_user_id,
                        &self.builder_ui.metal_user_name,
                        density,
                        lamynus_core::metal_weight::DensityUnit::GramsPerCubicCentimeter,
                        &self.builder_ui.metal_user_provenance,
                    )
                })
                .and_then(|material| {
                    let text = self.builder_ui.metal_user_uncertainty.trim();
                    let uncertainty = if text.is_empty() {
                        Ok(0.)
                    } else {
                        text.parse::<f64>()
                            .map_err(|_| lamynus_core::Error::Invalid("metal material uncertainty"))
                    }?;
                    material.with_uncertainty_percent(uncertainty)
                })
                .and_then(|material| {
                    if editing {
                        self.update_user_metal(material)
                    } else {
                        self.add_user_metal(material)
                    }
                });
            if result.is_ok() {
                self.builder_ui.metal_user_id.clear();
                self.builder_ui.metal_user_name.clear();
                self.builder_ui.metal_user_density.clear();
                self.builder_ui.metal_user_provenance.clear();
                self.builder_ui.metal_user_uncertainty.clear();
                self.builder_ui.metal_editing = None;
            }
            self.feedback(result);
        }
    }
}
