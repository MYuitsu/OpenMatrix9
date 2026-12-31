//! Curve from 2 Views (`Crv2View`, LAMYNUS-CURVE-013) and the Matrix builder variant
//! `Curve 2 Views with History` (`Crv2ViewHistory`, LAMYNUS-CURVE-014).
//!
//! The preselected, non-viewport adapter keeps the legacy Enter step. Use
//! the same source bindings and projection evaluator as associative replay.

use lamynus_core::geometry::Geometry;
use lamynus_core::request::{Selection, SourceBinding};

use super::{Controller, Error};

pub const CRV2VIEW: &str = "LAMYNUS-CURVE-013";
/// `Curve 2 Views with History` — the builder row of the same two-view construction.
pub const CRV2VIEW_HISTORY: &str = "LAMYNUS-CURVE-014";

#[derive(Debug, Clone)]
pub struct Crv2ViewPending {
    pub inputs: Vec<SourceBinding>,
    /// Whether the commit must record the two view curves as a history recipe.
    pub history: bool,
}

impl Crv2ViewPending {
    pub fn prompt(&self) -> &'static str {
        if self.history {
            "Enter to build the curve from two views with history"
        } else {
            "Enter to build the curve from two views"
        }
    }
}

impl Controller {
    pub fn dispatch_crv2view(&mut self, history: bool) -> Result<(), Error> {
        let ordered = self.selected_ordered();
        if ordered.len() != 2 {
            return Err(Error::Invalid("two curve selection"));
        }
        let mut inputs = Vec::with_capacity(2);
        for id in ordered {
            let source = self.document().stamp(id)?;
            if !matches!(self.document().entities[&id].geometry, Geometry::Curve(_)) {
                return Err(Error::Invalid("curve selection"));
            }
            inputs.push(SourceBinding {
                role: "view".into(),
                source,
                selection: Selection::Whole,
            });
        }
        self.crv2view_pending = Some(Crv2ViewPending {
            inputs,
            history,
        });
        Ok(())
    }

    pub fn submit_crv2view_text(&mut self, text: &str) -> Option<Result<(), Error>> {
        let pending = self.crv2view_pending.take()?;
        let option = text.trim().to_ascii_lowercase();
        if option == "cancel" || option == "esc" {
            return Some(Ok(()));
        }
        if !text.trim().is_empty() {
            self.crv2view_pending = Some(pending);
            return Some(Err(Error::Invalid("Crv2View accepts Enter or Cancel")));
        }
        Some(self.finish_two_views(pending))
    }

    fn finish_two_views(&mut self, pending: Crv2ViewPending) -> Result<(), Error> {
        let [a, b] = pending.inputs.as_slice() else {
            return Err(Error::Invalid("projection inputs"));
        };
        let doc = self.document();
        for input in [a, b] {
            if doc.stamp(input.source.object)? != input.source {
                return Err(Error::Stale("projection sources changed"));
            }
        }
        let mut shapes = super::two_view_history::shapes(
            [&doc.entities[&a.source.object], &doc.entities[&b.source.object]],
            &Default::default(),
            self.coordinator.limits(),
        )?;
        if shapes.len() != 1 {
            return Err(Error::Invalid("expected one projected curve"));
        }
        let geometry = shapes.pop().unwrap();
        if !pending.history {
            return self.commit_geometry(CRV2VIEW, "Crv2View", geometry);
        }
        let name = super::two_view_history::COMMAND;
        let entity = lamynus_core::model::Entity::new(name, geometry, doc.current_layer);
        self.commit_entity_with_history(CRV2VIEW_HISTORY, name, entity, name, pending.inputs)
    }

    /// Options exposed while the two-view session waits for its commit. Both rows accept
    /// Enter (commit) and Cancel (write nothing); the history row adds no parameter of its
    /// own, it records the same construction.
    pub fn crv2view_option_tokens(&self) -> Vec<(&'static str, &'static str)> {
        if self.crv2view_pending.is_some() {
            vec![("Cancel", "Cancel")]
        } else {
            Vec::new()
        }
    }
}
