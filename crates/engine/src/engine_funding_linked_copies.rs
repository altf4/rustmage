//! Exact source-bound copy expiry inside borrowed cost worlds, without entries.
use super::*;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl FundingState<'_> {
    pub(super) fn refresh_source_bound_copies(&mut self) {
        let Some(rows) = self.temporary_copy_rows_state() else {
            return;
        };
        let changes = rows
            .iter()
            .filter(|row| {
                self.object(row.object.card).zone == Zone::Battlefield
                    && self.reference(row.object.card) == row.object
                    && row
                        .layers
                        .iter()
                        .any(|layer| layer.value.deadline.source().is_some())
            })
            .filter_map(|row| {
                let live = |layer: &temporary_copy::Layer| {
                    layer.value.deadline.source_applies(
                        row.object,
                        |id| self.object(id),
                        self.roles(),
                    )
                };
                if row.layers.iter().all(live) {
                    return None;
                }
                let mut remaining = row.clone();
                remaining.layers.retain(live);
                let materialize = !self.face_down(row.object.card)
                    && remaining.layers.last().map(|l| l.value.origin)
                        != Some(row.active().value.origin);
                Some((remaining, materialize))
            })
            .collect::<Vec<_>>();
        if changes.is_empty() {
            return;
        }
        self.prepare_entry_projection();
        for (row, materialize) in changes {
            let source = row.object;
            // A later projected event (such as a day/night change) must
            // not reconstruct expired layers, even if a mask hid them.
            let p = self
                .entry_projection
                .as_mut()
                .or_rollback("entry projection");
            let rows = p.temporary_copies.as_mut().or_rollback("temporary copies");
            let index = rows
                .iter()
                .position(|r| r.object == source)
                .or_rollback("refresh source bound copies");
            if row.layers.is_empty() {
                rows.remove(index);
                if rows.is_empty() {
                    p.temporary_copies = None;
                }
            } else {
                rows[index] = row.clone();
            }
            if !materialize {
                continue;
            }
            let active = row.layers.last();
            let object = &mut self
                .resources
                .iter_mut()
                .find(|r| r.id == source.card)
                .or_rollback("refresh source bound copies")
                .object;
            let recipe = row.materialize_into(object, active, p.roles.merged_permanent(source));
            let definition = object.card;
            if let Some(rows) = &mut self.copy_recipes {
                rows.retain(|r| r.object != source);
            }
            if let Some(recipe) = recipe {
                let rows = self.copy_recipes.get_or_insert_default();
                let at = rows.partition_point(|r| r.object.card < source.card);
                rows.insert(
                    at,
                    copies::CopyRow {
                        object: source,
                        recipe,
                    },
                );
            }
            if self.copy_recipes.as_ref().is_some_and(|r| r.is_empty()) {
                self.copy_recipes = None;
            }
            p.copy_origins.retain(|(r, _)| *r != source);
            p.copy_origins
                .push((source, active.map(|layer| layer.value.origin)));
            linear::order(&mut p.copy_origins, |(r, _)| linear::identity(Some(*r)));
            p.static_sources.retain(|&id| id != source.card);
            p.attachment_sources.retain(|&id| id != source.card);
            p.roles
                .base_stats
                .retain(|r| !(r.static_source && r.source == source));
            p.roles.live_static.retain(|r| r.source != source);
            p.roles.ability_timestamps.retain(|r| r.source != source);
            p.roles.ability_removal_sources.retain(|r| *r != source);
            p.roles.characteristic_sources.retain(|r| *r != source);
            let time = active
                .map(|l| l.value.provider_timestamp)
                .or(row.original_provider_time);
            p.register_at(source, definition, time.unwrap_or(0));
            p.hand_size.forget(source);
            if let Some(timestamp) =
                active.map_or(row.original_hand_time, |layer| layer.value.hand_timestamp)
            {
                p.hand_size.register_at(source, definition, timestamp);
            }
        }
    }
}
