// SPDX-License-Identifier: LGPL-2.1-or-later
//! Reopen a Profile Placer section and its optional reciprocal mirror. Rails are read-only.
use super::Controller;
use lamynus_addon_abi::session::{Event, Input, Reply};
use lamynus_core::{
    Error, Result,
    geometry::{Geometry, Transform},
    identity::{ObjectId, SourceStamp},
    model::{Extension, PLACED_PROFILE_SLOT},
    transaction::{Mutation, TransactionRequest},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Serialize, Deserialize)]
struct Profile {
    object: ObjectId,
    revision: u64,
    rails: Vec<(ObjectId, u64, u64)>,
    settings: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mirror: Option<Mirror>,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
pub(super) struct Mirror {
    pub other: ObjectId,
    pub rotate: bool,
}

#[derive(Clone, Debug)]
pub(super) struct Edit {
    pub target: SourceStamp,
    pub partner: Option<SourceStamp>,
    pub detached: Option<String>,
    pub rails: Vec<SourceStamp>,
}

impl Controller {
    fn read_profile(&self, id: ObjectId) -> Option<Profile> {
        let doc = self.document();
        let entity = doc.entities.get(&id)?;
        let saved = entity.extension(PLACED_PROFILE_SLOT)?;
        if saved.version != 1
            || saved.payload.len() > 8192
            || !matches!(entity.geometry, Geometry::Curve(_))
            || entity.placement != Transform::identity()
            || !doc.permissions_for_entity(entity, false).ok()?.editable
            || doc.history.owner(id).is_some()
        {
            return None;
        }
        let p: Profile = serde_json::from_str(&saved.payload).ok()?;
        if p.object != id || entity.geometry_revision != p.revision || p.rails.len() > 2 {
            return None;
        }
        for &(rail, generation, rev) in &p.rails {
            let r = doc.entities.get(&rail)?;
            if rail == id
                || r.generation != generation
                || r.geometry_revision != rev
                || !matches!(r.geometry, Geometry::Curve(_))
            {
                return None;
            }
        }
        Some(p)
    }

    fn profile_for_msr(&self) -> Option<Profile> {
        if self.selected().len() != 1 { return None; }
        let p = self.read_profile(*self.selected().first()?)?;
        if let Some(link) = p.mirror {
            if link.other == p.object { return None; }
            let peer = self.read_profile(link.other)?;
            let back = peer.mirror?;
            if back.other != p.object || back.rotate != link.rotate || p.rails != peer.rails {
                return None;
            }
        }
        Some(p)
    }

    pub(crate) fn can_edit_placed_profile(&self) -> bool {
        self.profile_for_msr().is_some() && self.is_available("BuilderProfilePlacer")
    }

    pub(super) fn begin_profile_msr(&mut self) -> Result<()> {
        let p = self
            .profile_for_msr()
            .ok_or(Error::Invalid("select an editable placed profile"))?;
        let edit = Edit {
            target: self.document().stamp(p.object)?,
            partner: p.mirror.map(|link| self.document().stamp(link.other)).transpose()?,
            detached: None,
            rails: p
                .rails
                .iter()
                .map(|r| self.document().stamp(r.0))
                .collect::<Result<_>>()?,
        };
        self.run_addon_command("BuilderProfilePlacer")?;
        let opened = (|| {
            let s = self
                .addon_session
                .as_mut()
                .ok_or(Error::Missing("Profile Placer"))?;
            if !matches!(s.owner.as_str(), "lamynus_matrix" | "lamynus_tools") {
                return Err(Error::Unsupported("Profile Placer provider"));
            }
            s.profile_edit = Some(edit);
            let fields = p
                .settings
                .as_object()
                .ok_or(Error::Invalid("profile settings"))?;
            for (key, value) in fields {
                if !key.starts_with("pp_") {
                    return Err(Error::Invalid("profile field"));
                }
                let raw = value
                    .as_str()
                    .map(str::to_owned)
                    .unwrap_or_else(|| value.to_string());
                self.set_builder_text(key, &raw)?;
            }
            self.set_builder_text("pp_mode", "free_place")?;
            self.set_builder_text("pp_mirror", if p.mirror.is_some() { "true" } else { "false" })?;
            if let Some(link) = p.mirror {
                self.set_builder_text("pp_mirror_rotate", if link.rotate { "true" } else { "false" })?;
            }
            self.set_builder_text("pp_added_stations", "")?;
            self.session_step(Input::Selection)?;
            self.refresh_builder_preview();
            Ok(())
        })();
        if opened.is_err() {
            self.cancel();
        }
        opened
    }

    pub(super) fn profile_record(
        &self,
        event: &Event,
        station: &Value,
        object: ObjectId,
        revision: u64,
        mirror: Option<Mirror>,
    ) -> Result<Extension> {
        let rails = event
            .selection
            .iter()
            .filter(|s| s.kind == "curve" && s.points.len() >= 2)
            .take(2)
            .map(|s| {
                let id = ObjectId(
                    uuid::Uuid::parse_str(&s.id).map_err(|_| Error::Invalid("profile rail"))?,
                );
                let stamp = self.document().stamp(id)?;
                Ok((id, stamp.generation, stamp.geometry_revision))
            })
            .collect::<Result<_>>()?;
        let record = Profile {
            object,
            revision,
            rails,
            settings: station.clone(),
            mirror,
        };
        Extension::new(
            1,
            serde_json::to_string(&record).map_err(|_| Error::Invalid("profile record"))?,
        )
    }

    pub(super) fn commit_profile_msr(
        &mut self,
        edit: &Edit,
        event: &Event,
        reply: &Reply,
    ) -> Result<usize> {
        let source = edit.target;
        self.document().resolve(&source)?;
        if self
            .profile_for_msr()
            .is_none_or(|p| p.object != source.object || p.mirror.map(|m| m.other) != edit.partner.map(|s| s.object))
        {
            return Err(Error::Stale("profile selection"));
        }
        let count = 1 + usize::from(edit.partner.is_some());
        if reply.create.len() != count {
            return Err(Error::Invalid("Move the mirrored profiles off the symmetry axis or break the mirror first"));
        }
        let mut changes = Vec::new();
        for (i, stamp) in std::iter::once(source).chain(edit.partner).enumerate() {
            let entity = self.document().resolve(&stamp)?;
            let station = &reply.state["pp_stations"][i];
            let (geometry, _, _) = super::addon_session::to_geometry(
                &reply.create[i], self.document().page_unit.factor())?;
            if !matches!(geometry, Geometry::Curve(_)) || !station.is_object() {
                return Err(Error::Invalid("profile result"));
            }
            let link = edit.partner.filter(|_| edit.detached.is_none()).map(|peer| Mirror {
                other: if i == 0 { peer.object } else { source.object },
                rotate: event.flag("pp_mirror_rotate", true),
            });
            let mut revision = entity.geometry_revision;
            if geometry != entity.geometry {
                revision = revision.checked_add(1).ok_or(Error::Overflow("profile revision"))?;
                changes.push(Mutation::Geometry { source: stamp, geometry });
            }
            let record = self.profile_record(event, station, stamp.object, revision, link)?;
            if entity.extension(PLACED_PROFILE_SLOT) != Some(&record) {
                let mut extensions = entity.extensions.clone();
                extensions.insert(PLACED_PROFILE_SLOT.into(), record);
                changes.push(Mutation::Extensions { source: stamp, extensions });
            }
        }
        if changes.is_empty() { return Ok(0); }
        self.publish_request_with_selection(
            TransactionRequest::new("Profile MSR", changes),
            Some(&[source.object]),
        )?;
        Ok(count)
    }
}
