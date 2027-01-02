//! Resolution-created Aura forms and their abilities are not copiable values.
//! Land forms retain printed abilities and grant abilities to a land. Creature
//! forms may preserve printed abilities or replace them with an activation.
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
    /// Enchant creature, ending on detachment. The creature keeps its abilities.
    Bestow,
    /// Enchant creature for this incarnation, even if it becomes unattached.
    Creature,
    /// The death trigger defines both the enchant restriction and the ability
    /// granted to the land. Neither changes the returning card's printed text.
    Land {
        spec: &'static LandAuraSpec,
        words: TextChanges,
    },
    ControlledCreature {
        activation: u16,
    },
}

impl Spec {
    pub(super) fn activation(self) -> u16 {
        match self {
            Self::Bestow | Self::Creature => unreachable!("this Aura form grants no activation"),
            Self::Land { spec, .. } => spec.activation,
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
    debug_assert!(
        matches!(spec, Spec::Bestow | Spec::Creature)
            || definition.self_granted_activation_template(spec.activation())
    );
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
/// End exactly the layer-four effect created by bestow. Preserve all
/// independent effects, timestamps, and the permanent's object identity.
pub(super) fn end_bestow(roles: &mut roles::RoleState, object: ObjectRef) {
    let Some(rows) = &mut roles.returned_auras else {
        return;
    };
    let Some(index) = rows
        .iter()
        .position(|row| row.object == object && row.spec == Spec::Bestow)
    else {
        return;
    };
    let timestamp = rows[index].timestamp;
    rows.remove(index);
    if rows.is_empty() {
        roles.returned_auras = None;
    }
    roles.animations.retain(|row| {
        !(row.object == object && row.timestamp == timestamp && row.enchantment_noncreature)
    });
}
pub(super) fn has_rows<W: CharacteristicWorld + ?Sized>(world: &W) -> bool {
    world
        .roles()
        .is_some_and(|roles| roles.returned_auras.is_some())
}
pub(super) fn row<W: CharacteristicWorld + ?Sized>(world: &W, id: CardId) -> Option<Row> {
    (world.object(id).zone == Zone::Battlefield)
        .then(|| ability_evaluation::returned_aura(world, world.reference(id)))
        .flatten()
}
impl Row {
    pub(super) fn effect_timestamp<W: CharacteristicWorld + ?Sized>(self, world: &W) -> u64 {
        ability_evaluation::provider_time(world, self.object)
            .map_or(self.timestamp, |time| self.timestamp.max(time))
    }
}
/// Look up the particular grant in the same world that supplied it. An
/// unrelated activation or a later incarnation cannot inherit these words.
pub(super) fn activation_words<W: CharacteristicWorld + ?Sized>(
    world: &W,
    grantor: ObjectRef,
    timestamp: u64,
) -> TextChanges {
    if let Some(row) = row(world, grantor.card)
        && row.object == grantor
        && let Spec::Land { words, .. } = row.spec
        && row.effect_timestamp(world) == timestamp
    {
        words
    } else {
        TextChanges::default()
    }
}

pub(super) fn matches_recipient<W: CharacteristicWorld + ?Sized>(
    world: &W,
    spec: Spec,
    controller: Player,
    id: CardId,
) -> bool {
    match spec {
        Spec::Bestow | Spec::Creature => world.kinds(id) & 1 != 0,
        Spec::ControlledCreature { .. } => {
            world.object(id).controller == controller && world.kinds(id) & 1 != 0
        }
        Spec::Land { spec, words } => {
            world.object(id).controller == controller
                && world.kinds(id) & 2 != 0
                && world
                    .subtypes(id)
                    .has(world.definition(id), words.land_type(spec.land_type).name())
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
    words: TextChanges,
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
        && !world
            .protections_from_source(
                id,
                || Some((colors, kinds, controller)),
                |subtype| subtypes.has(definition, subtype),
            )
            .prevents_enchanting()
        && (matches!(spec, Spec::ControlledCreature { .. })
            || (!definition.enchants_player()
                && definition.aura().is_none_or(|printed| {
                    printed
                        .relation
                        .matches(controller, world.object(id).controller)
                        && ability_world::aura_kind_matches(world, definition, words, id)
                })))
}
pub(super) fn enchant_ability_available(game: &Game, id: CardId) -> bool {
    if let Some(row) = row(game, id)
        && row.spec != Spec::Bestow
    {
        game.characteristic_query()
            .self_grant_available(row.object, row.timestamp)
    } else {
        game.printed_abilities_available(id)
    }
}
impl entries::EntryMove {
    pub(super) fn can_enter_attached_to<'a, W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        target: ObjectRef,
        preview: impl FnOnce() -> Option<&'a ObjectView>,
    ) -> bool {
        let recipient = world.object(target.card);
        if recipient.zone != Zone::Battlefield
            || world.reference(target.card) != target
            || self.attach_to_controlled_creature
                && (recipient.controller != self.controller || world.kinds(target.card) & 1 == 0)
            || self.returned_aura.is_some_and(|(_, spec)| {
                !matches_recipient(world, spec, self.controller, target.card)
            })
        {
            return false;
        }
        // CR 303.4f and 611.3c. Protection sees the incoming Aura's
        // battlefield qualities, including color changes and copy effects.
        let Some(aura) = preview() else {
            return false;
        };
        if aura.kinds & (1 | crate::cards::BATTLE_KIND) != 0 || !aura.has_subtype("Aura") {
            return false;
        }
        if let Some((_, spec)) = self.returned_aura {
            can_enchant(
                world,
                aura.card,
                aura.text_changes,
                self.controller,
                aura.colors,
                aura.kinds,
                || aura.source_mana_value,
                aura.granted_subtypes,
                spec,
                target,
            )
        } else {
            ability_world::aura_can_enchant_with_kinds(
                &characteristic_query::CharacteristicQuery::in_world(world),
                aura.card,
                aura.text_changes,
                self.controller,
                aura.colors,
                aura.kinds,
                || aura.source_mana_value,
                || aura.granted_subtypes,
                target,
            )
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn become_creature_aura(&mut self, source: ObjectRef) {
        if !self.on_battlefield(source.card) || self.object_ref(source.card) != source {
            return;
        }
        let definition = self.state.objects[source.card as usize].card;
        let timestamp = self.next_role_timestamp();
        let roles = self.state.roles.get_or_insert_default();
        // Copied entry triggers can resolve independently. Replace the previous
        // grant's timestamp so intervening ability removal resolves in layer six.
        if let Some(rows) = &mut roles.returned_auras {
            rows.retain(|row| row.object != source || row.spec != Spec::Creature);
        }
        install(
            roles,
            &mut self.state.attachment_sources,
            source,
            timestamp,
            definition,
            Spec::Creature,
        );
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
        if !matches!(row.spec, Spec::Land { .. } | Spec::Creature) {
            continue;
        }
        effects.push(LayerSixEffect {
            provider: None,
            started_earlier: true,
            timestamp: row.timestamp,
            recipients: vec![source.card],
            action: LayerSixAction::GrantSelf(row.timestamp),
        });
        let Spec::Land { spec, .. } = row.spec else {
            continue;
        };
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
