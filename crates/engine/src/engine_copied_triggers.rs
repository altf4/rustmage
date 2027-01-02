//! Immutable triggered abilities added to a token's copiable values before it enters.
use super::ability_world::CharacteristicWorld;
use super::*;
use crate::cards::{StaticAbilityFragment, TriggeredAbility};
use std::num::NonZeroU32;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CopiedTriggerTemplate {
    pub definition: Card,
    pub ability: u16,
    #[serde(skip_serializing_if = "CopiedTriggerKind::is_program")]
    pub kind: CopiedTriggerKind,
    /// Abilities of a single physical donor share linked information and use limits.
    pub cohort: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum CopiedTriggerKind {
    Program,
    DecayedAttack,
    /// The ability slot identifies the static group and the fragment identifies its mana trigger.
    TapMana {
        fragment: u16,
    },
}

impl CopiedTriggerKind {
    fn is_program(&self) -> bool {
        *self == Self::Program
    }
}

impl CopiedTriggerTemplate {
    pub(super) fn trigger(self) -> Option<&'static TriggeredAbility> {
        self.kind
            .is_program()
            .then(|| &self.definition.triggers()[usize::from(self.ability)])
    }
    fn tap_mana(self) -> Option<&'static StaticAbilityFragment> {
        let CopiedTriggerKind::TapMana { fragment } = self.kind else {
            return None;
        };
        Some(
            &self.definition.static_ability_groups()[usize::from(self.ability)].fragments
                [usize::from(fragment)],
        )
    }
}

/// Flat, immutable templates with a snapshot-owned backing allocation.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopiedTriggersView(SharedVec<CopiedTriggerTemplate>);

impl CopiedTriggersView {
    pub fn templates(&self) -> &[CopiedTriggerTemplate] {
        &self.0
    }
    pub(super) fn slots(self) -> impl Iterator<Item = (usize, CopiedTriggerTemplate)> {
        // Keep the shared allocation alive while event dispatch mutates elsewhere.
        (0..self.0.len()).map(move |index| (index, self.0[index]))
    }
}

impl Serialize for CopiedTriggersView {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.templates().serialize(serializer)
    }
}

pub(super) fn owned_bytes(groups: &Option<SharedVec<CopiedTriggersView>>) -> usize {
    groups.as_ref().map_or(0, |rows| {
        std::mem::size_of::<Vec<CopiedTriggersView>>()
            + std::mem::size_of_val(rows.as_slice())
            + rows
                .iter()
                .map(|row| {
                    std::mem::size_of::<Vec<CopiedTriggerTemplate>>()
                        + std::mem::size_of_val(row.templates())
                })
                .sum::<usize>()
    })
}

pub(super) fn is_donor_trigger(trigger: &TriggeredAbility) -> bool {
    !trigger.condition.is_granted()
        && !matches!(trigger.condition, TriggerCondition::CopiedTemplate(_))
}

pub(super) fn templates<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> Option<CopiedTriggersView> {
    // Ordinary games do not need to query the copy recipe.
    let groups = world.game().state.copied_trigger_groups.as_ref()?;
    if world.face_down(id) {
        return None;
    }
    let group = world.stored_recipe(id)?.copied_trigger_group?;
    Some(groups[(group.get() - 1) as usize].clone())
}

pub(super) fn tap_mana_triggers<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> impl Iterator<Item = &'static StaticAbilityFragment> + use<W> {
    templates(world, id)
        .into_iter()
        .flat_map(|view| view.slots())
        .filter_map(|(_, row)| row.tap_mana())
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn recipe_with_triggers(
        &mut self,
        mut recipe: CopyRecipe,
        additional: impl IntoIterator<Item = CopiedTriggerTemplate>,
    ) -> CopyRecipe {
        let mut additional = additional.into_iter().peekable();
        if additional.peek().is_none() {
            return recipe;
        }
        let groups = self
            .state
            .copied_trigger_groups
            .get_or_insert_with(Default::default);
        let mut templates = recipe.copied_trigger_group.map_or_else(Vec::new, |group| {
            groups[(group.get() - 1) as usize].templates().to_vec()
        });
        templates.extend(additional);
        // Preserve duplicates: two distinct copies of an ability trigger separately.
        // Identical programs with the same partition into donors can share a row.
        let matches = |existing: &[CopiedTriggerTemplate]| {
            existing.len() == templates.len()
                && existing
                    .iter()
                    .zip(&templates)
                    .enumerate()
                    .all(|(i, (a, b))| {
                        a.definition == b.definition
                            && a.ability == b.ability
                            && a.kind == b.kind
                            && (i == 0
                                || (a.cohort == existing[i - 1].cohort)
                                    == (b.cohort == templates[i - 1].cohort))
                    })
        };
        let index = groups
            .iter()
            .position(|row| matches(row.templates()))
            .unwrap_or_else(|| {
                groups.push(CopiedTriggersView(templates.into()));
                groups.len() - 1
            });
        recipe.copied_trigger_group = Some(
            NonZeroU32::new(u32::try_from(index + 1).capacity("copied trigger groups exhausted"))
                .or_rollback("recipe with triggers"),
        );
        recipe
    }

    pub(super) fn create_token_with_paid_exile_triggers(&mut self, item: &SpellView, token: Card) {
        let mut templates = Vec::new();
        for reference in item.reflexive_action_objects() {
            let object = &self.state.objects[reference.card as usize];
            if object.zone != Zone::Exile
                || self.object_ref(reference.card) != reference
                || !object.is_card()
                || self.exiled_face_down(reference)
            {
                continue;
            }
            let definition = object.card;
            let cohort = self.next_role_timestamp();
            templates.extend(
                definition
                    .triggers()
                    .iter()
                    .enumerate()
                    .filter(|(_, trigger)| is_donor_trigger(trigger))
                    .map(|(index, _)| CopiedTriggerTemplate {
                        definition,
                        cohort,
                        kind: CopiedTriggerKind::Program,
                        ability: u16::try_from(index).capacity("trigger slot exhausted"),
                    }),
            );
            if definition.keywords().contains(Keywords::DECAYED) {
                templates.push(CopiedTriggerTemplate {
                    definition,
                    cohort,
                    ability: 0,
                    kind: CopiedTriggerKind::DecayedAttack,
                });
            }
            for (group, ability) in definition.static_ability_groups().iter().enumerate() {
                for (slot, fragment) in ability.fragments.iter().enumerate() {
                    if mana_tap_bonus::is_tap_mana_trigger(fragment) {
                        templates.push(CopiedTriggerTemplate {
                            definition,
                            cohort,
                            ability: u16::try_from(group).capacity("static ability slot exhausted"),
                            kind: CopiedTriggerKind::TapMana {
                                fragment: u16::try_from(slot)
                                    .capacity("mana fragment slot exhausted"),
                            },
                        });
                    }
                }
            }
        }
        let recipe = self.recipe_with_triggers(item.described_token(token), templates);
        self.stage_copy_creation(item.controller, recipe, 1);
    }
}
