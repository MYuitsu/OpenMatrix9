//! Host-owned creation of a joined curve and its associative recipe.
use lamynus_core::{
    Error, Result,
    geometry::Geometry,
    model::Entity,
    request::{Options, Selection, SourceBinding, Value},
    units::LengthMm,
};

use super::Controller;

impl Controller {
    pub(super) fn begin_join_history(&mut self) -> Result<()> {
        if self.selected_ordered().len() >= 2 {
            self.create_join_history()
        } else {
            self.start_interactive_session("gvJoinHistory", "Join History", "lamynus".into(), false, false)
        }
    }
    /// Menu and command aliases use this atomic source-preserving path, even with an add-on loaded.
    pub fn create_join_history(&mut self) -> Result<()> {
        if self.is_running() {
            return Err(Error::Busy);
        }
        let ids = self.selected_ordered();
        let tolerance = self.document().effective_tolerance()?.absolute_mm;
        let mut inputs = Vec::new();
        let mut entities = Vec::new();
        for id in ids {
            let entity = self
                .document()
                .entities
                .get(&id)
                .ok_or(Error::Missing("join source"))?;
            inputs.push(SourceBinding {
                role: "curve".into(),
                source: self.document().stamp(id)?,
                selection: Selection::Whole,
            });
            entities.push(entity);
        }
        let curve =
            lamynus_core::top11::join_curve_entities(&entities, tolerance, self.coordinator.limits())?;
        let entity = Entity::new(
            "JoinHistory",
            Geometry::Curve(curve),
            self.document().current_layer,
        );
        let mut parameters = Options::new();
        parameters.insert(
            "tolerance_mm".into(),
            Value::length(LengthMm::try_new(tolerance)?),
        );
        self.commit_entity_with_history_inner(
            "gvJoinHistory",
            "JoinHistory",
            entity,
            lamynus_core::producers::JOIN_HISTORY_COMMAND,
            inputs,
            None,
            parameters,
            true,
        )
    }
}
