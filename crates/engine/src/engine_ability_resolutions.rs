//! Successful resolutions, keyed by exact source incarnation and printed ability.
//! Rows survive source departure for queued packets, but are never inherited by
//! a new incarnation. They are discarded together at the next turn boundary.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AbilityResolutionView {
    pub source: ObjectRef,
    pub definition: Card,
    pub kind: StackKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<u64>,
    pub count: u64,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) type Rows = Option<SharedVec<AbilityResolutionView>>;

/// Historical order for a committed activation of one exact ability.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ActivationOrdinalView {
    pub stack_id: u64,
    pub source: ObjectRef,
    pub definition: Card,
    pub ability: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// Grant identity for both boast and fixed per-turn limits.
    pub boast_grant: Option<boast::GrantOrigin>,
    pub ordinal: u64,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn owned_bytes(rows: &Rows) -> usize {
    rows.as_ref().map_or(0, |r| {
        std::mem::size_of::<Vec<AbilityResolutionView>>()
            + r.len() * std::mem::size_of::<AbilityResolutionView>()
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn record_activation_ordinal(&mut self, item: &SpellView) {
        let (StackKind::ActivatedAbility { ability }, Some(source)) = (item.kind, item.source)
        else {
            return;
        };
        if item.is_copy {
            return;
        }
        let definition = item.trigger_definition();
        let limited = boast::tracks_turn_limit(definition, ability, definition.activation(ability));
        if !limited
            && !item.program().is_some_and(|(_, program)| {
                program.iter().any(|instruction| {
                    matches!(instruction, Instruction::IfActivationOrdinalAtLeast { .. })
                })
            })
        {
            return;
        }
        let origin = item.source_ability_origin;
        let boast_grant = limited.then(|| item.boast_grant()).flatten();
        if let Some(boast::GrantOrigin::Static { provider, .. }) = boast_grant {
            self.remember_static_trigger_provider(provider);
        }
        let ordinal = self
            .activation_use_count(source.object, definition, ability, origin, boast_grant)
            .checked_add(1)
            .capacity("activation ordinal exhausted");
        self.state
            .activation_ordinals
            .get_or_insert_default()
            .push(ActivationOrdinalView {
                stack_id: item.id,
                source: source.object,
                definition,
                ability,
                origin,
                boast_grant,
                ordinal,
            });
    }

    pub(super) fn activation_use_count(
        &self,
        source: ObjectRef,
        definition: Card,
        ability: u16,
        origin: Option<u64>,
        boast_grant: Option<boast::GrantOrigin>,
    ) -> u64 {
        self.state
            .activation_ordinals
            .as_ref()
            .and_then(|rows| {
                rows.iter().rev().find(|row| {
                    row.source == source
                        && row.definition == definition
                        && row.ability == ability
                        && row.origin == origin
                        && row.boast_grant == boast_grant
                })
            })
            .map_or(0, |row| row.ordinal)
    }

    pub(super) fn activation_ordinal(&self, item: &SpellView) -> Option<u64> {
        let rows = self.state.activation_ordinals.as_ref()?;
        rows.iter()
            .rev()
            .find(|row| row.stack_id == item.id)
            .map(|row| row.ordinal)
    }

    pub(super) fn record_ability_resolution(&mut self, item: &SpellView) {
        let Some(source) = item.source else {
            return;
        };
        assert!(matches!(
            item.kind,
            StackKind::TriggeredAbility { .. } | StackKind::ActivatedAbility { .. }
        ));
        let rows = self
            .state
            .ability_resolutions
            .get_or_insert_with(SharedVec::default);
        if let Some(row) = rows.iter_mut().find(|r| {
            r.source == source.object
                && r.kind == item.kind
                && r.definition == item.trigger_definition()
                && r.origin == item.source_ability_origin
        }) {
            row.count = row
                .count
                .checked_add(1)
                .capacity("ability resolution count exhausted");
        } else {
            rows.push(AbilityResolutionView {
                source: source.object,
                definition: item.trigger_definition(),
                kind: item.kind,
                origin: item.source_ability_origin,
                count: 1,
            });
        }
    }
    pub(super) fn ability_resolution_number(&self, item: &SpellView) -> u64 {
        let Some(source) = item.source else {
            return 0;
        };
        self.state
            .ability_resolutions
            .as_ref()
            .and_then(|rows| {
                rows.iter().find(|r| {
                    r.source == source.object
                        && r.kind == item.kind
                        && r.definition == item.trigger_definition()
                        && r.origin == item.source_ability_origin
                })
            })
            .map_or(0, |r| r.count)
    }
}
