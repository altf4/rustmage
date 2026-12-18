//! Resolution-created Aura forms and their abilities are not copiable values.
//! Land forms retain printed abilities and grant abilities to a land. Creature
//! forms instead blank the returning card and grant an activation to that Aura.
use super::ability_order::{
    GrantedAbilityKey, GrantedAbilityKind, GrantedManaAbility, LayerSixAction, LayerSixEffect,
    ManaGrantOrigin,
};
use super::ability_world::CharacteristicWorld;
use super::*;
use crate::cards::LandAuraSpec;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Spec {
    Land(&'static LandAuraSpec),
    ControlledCreature { activation: u16 },
}

impl Spec {
    pub(super) fn activation(self) -> u16 {
        match self {
            Self::Land(spec) => spec.activation,
            Self::ControlledCreature { activation } => activation,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Row {
    pub object: ObjectRef,
    pub timestamp: u64,
    pub definition: Card,
    pub spec: Spec,
}

pub(super) fn install(
    roles: &mut roles::RoleState,
    attachments: &mut Vec<CardId>,
    object: ObjectRef,
    timestamp: u64,
    definition: Card,
    spec: Spec,
) {
    debug_assert!(definition.self_granted_activation_template(spec.activation()));
    if let Spec::ControlledCreature { .. } = spec {
        roles
            .resolved_ability_modifications
            .push(ResolvedAbilityModificationView {
                recipient: object,
                source: object,
                timestamp,
                keywords: Keywords::NONE,
            });
    }
    roles.returned_auras.get_or_insert_default().push(Row {
        object,
        timestamp,
        definition,
        spec,
    });
    if !roles
        .ability_timestamps
        .iter()
        .any(|row| row.source == object)
    {
        roles.ability_timestamps.push(AbilitySourceTimestampView {
            source: object,
            timestamp,
        });
    }
    if !attachments.contains(&object.card) {
        attachments.push(object.card);
    }
}
pub(super) fn has_rows<W: CharacteristicWorld + ?Sized>(world: &W) -> bool {
    world
        .roles()
        .is_some_and(|roles| roles.returned_auras.is_some())
}
pub(super) fn row<W: CharacteristicWorld + ?Sized>(world: &W, id: CardId) -> Option<Row> {
    let rows = world.roles()?.returned_auras.as_ref()?;
    let object = world.object(id);
    (object.zone == Zone::Battlefield)
        .then(|| {
            rows.iter()
                .find(|row| row.object == world.reference(id))
                .copied()
        })
        .flatten()
}
impl Row {
    pub(super) fn effect_timestamp<W: CharacteristicWorld + ?Sized>(self, world: &W) -> u64 {
        world
            .roles()
            .and_then(|roles| {
                roles
                    .ability_timestamps
                    .iter()
                    .find(|provider| provider.source == self.object)
            })
            .map_or(self.timestamp, |provider| {
                self.timestamp.max(provider.timestamp)
            })
    }
}
pub(super) fn matches_recipient<W: CharacteristicWorld + ?Sized>(
    world: &W,
    spec: Spec,
    controller: Player,
    id: CardId,
) -> bool {
    world.object(id).controller == controller
        && match spec {
            Spec::ControlledCreature { .. } => world.kinds(id) & 1 != 0,
            Spec::Land(land) => {
                world.kinds(id) & 2 != 0
                    && world
                        .subtypes(id)
                        .has(world.definition(id), land.land_type.name())
            }
        }
}
#[allow(
    clippy::too_many_arguments,
    reason = "Live and projected Aura qualities are supplied without materializing a full object view"
)]
pub(super) fn can_enchant<W: CharacteristicWorld + ?Sized>(
    world: &W,
    definition: Card,
    controller: Player,
    colors: u8,
    kinds: u16,
    source_value: impl Fn() -> u64,
    subtypes: GrantedSubtypes,
    spec: Spec,
    target: ObjectRef,
) -> bool {
    let id = target.card;
    world.object(id).zone == Zone::Battlefield
        && world.reference(id) == target
        && matches_recipient(world, spec, controller, id)
        && !characteristic_query::CharacteristicQuery::in_world(world)
            .keywords(id)
            .protects_from_controller(colors, kinds, false, || source_value() % 2 == 1)
        && world
            .protection_exception(id)
            .is_none_or(|allowed| allowed == source_value())
        && !world.protected_from_source_subtype(
            id,
            || kinds & 1 != 0,
            |subtype| subtypes.has(definition, subtype),
        )
        && (matches!(spec, Spec::ControlledCreature { .. })
            || (!definition.enchants_player()
                && definition.aura().is_none_or(|printed| {
                    printed.relation != 1 && ability_world::aura_kind_matches(world, definition, id)
                })))
}
pub(super) fn enchant_ability_available(game: &Game, id: CardId) -> bool {
    if let Some(row) = row(game, id) {
        game.characteristic_query()
            .self_grant_available(row.object, row.timestamp)
    } else {
        game.printed_abilities_available(id)
    }
}
impl entries::EntryMove {
    pub(super) fn can_enter_attached_to<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        target: ObjectRef,
        preview: impl FnOnce() -> Option<ObjectView>,
    ) -> bool {
        if self.attach_to_controlled_creature
            && (world.object(target.card).zone != Zone::Battlefield
                || world.object(target.card).controller != self.controller
                || world.kinds(target.card) & 1 == 0)
        {
            return false;
        }
        if let Some((_, spec)) = self.returned_aura {
            if world.object(target.card).zone != Zone::Battlefield
                || world.reference(target.card) != target
                || !matches_recipient(world, spec, self.controller, target.card)
            {
                return false;
            }
            // Protection sees the incoming physical card's prospective qualities,
            // including battlefield color/type effects and copy replacements.
            let Some(aura) = preview() else {
                return false;
            };
            aura.kinds & (1 | crate::cards::BATTLE_KIND) == 0
                && aura.has_subtype("Aura")
                && can_enchant(
                    world,
                    aura.card,
                    self.controller,
                    aura.colors,
                    aura.kinds,
                    || aura.source_mana_value,
                    aura.granted_subtypes,
                    spec,
                    target,
                )
        } else {
            let kinds = characteristic_layers::add_nonland_permanent_artifact(
                world,
                self.controller,
                self.entry_kinds(),
            );
            ability_world::aura_can_enchant_with_kinds(
                world,
                self.before.card,
                self.controller,
                self.before.colors,
                kinds,
                || self.before.source_mana_value,
                || Game::entry_choice_subtypes(self),
                target,
            )
        }
    }
}

pub(super) fn append_effects<W: CharacteristicWorld + ?Sized>(
    world: &W,
    effects: &mut Vec<LayerSixEffect>,
) {
    let Some(rows) = world
        .roles()
        .and_then(|roles| roles.returned_auras.as_ref())
    else {
        return;
    };
    for row in rows.iter() {
        let source = row.object;
        let object = world.object(source.card);
        if object.zone != Zone::Battlefield || world.reference(source.card) != source {
            continue;
        }
        // Creature Auras acquire an activation on themselves via the ordinary
        // self-grant row at this timestamp. Its availability also tracks enchant.
        let Spec::Land(spec) = row.spec else {
            continue;
        };
        effects.push(LayerSixEffect {
            provider: None,
            started_earlier: true,
            timestamp: row.timestamp,
            recipients: vec![source.card],
            action: LayerSixAction::GrantSelf(row.timestamp),
        });
        let Some(land) = object.attached_to else {
            continue;
        };
        if !world.attachment_link(source, land)
            || world.kinds(source.card) & 1 != 0
            || !world.is_aura(source.card)
            || !matches_recipient(world, row.spec, object.controller, land.card)
        {
            continue;
        }
        let time = row.effect_timestamp(world);
        effects.push(LayerSixEffect {
            provider: None,
            started_earlier: false,
            timestamp: time,
            recipients: vec![land.card],
            action: LayerSixAction::SelfGrantedMana {
                acquisition: row.timestamp,
                mana: GrantedManaAbility {
                    source,
                    production: ManaProduction::Fixed(spec.mana),
                    sacrifice: false,
                    subtype_derived: false,
                    origin: Some(ManaGrantOrigin::Resolved(time)),
                },
                activation: Some(GrantedAbilityKey {
                    source,
                    kind: GrantedAbilityKind::ActivatedTemplate(spec.activation),
                    granting_card: row.definition,
                    grantor_controller: object.controller,
                    timestamp: time,
                    fragment: None,
                }),
            },
        });
    }
}
