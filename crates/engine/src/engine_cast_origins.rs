//! Live casting-origin and mana-type permissions, shared by real and funding worlds.
use super::*;
use crate::cards::{CastFilter, StaticAbilityFragment};
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn is_false(value: &bool) -> bool {
    !*value
}
pub(super) trait CastOrigins {
    fn reveals_library_top(self) -> bool;
    fn has_activation_mana_flexibility(self) -> bool;
    fn has_cast_origin_abilities(self) -> bool;
}

impl CastOrigins for Card {
    fn reveals_library_top(self) -> bool {
        self.static_ability_groups().iter().any(|group| {
            group
                .fragments
                .iter()
                .any(|fragment| matches!(fragment, StaticAbilityFragment::RevealLibraryTop))
        })
    }

    fn has_activation_mana_flexibility(self) -> bool {
        self.static_ability_groups().iter().any(|group| {
            group.fragments.iter().any(|fragment| {
                matches!(
                    fragment,
                    StaticAbilityFragment::SpendManaAsAnyColor
                        | StaticAbilityFragment::SpendAnyColorForCreatureActivations
                )
            })
        })
    }
    fn has_cast_origin_abilities(self) -> bool {
        self.static_ability_groups().iter().any(|g| {
            g.fragments.iter().any(|f| {
                matches!(
                    f,
                    StaticAbilityFragment::HandMiracle { .. }
                        | StaticAbilityFragment::RevealFirstDraw { .. }
                        | StaticAbilityFragment::CascadeFromHand { .. }
                        | StaticAbilityFragment::LookAtLibraryTop
                        | StaticAbilityFragment::LookAtLibraryTopIf(_)
                        | StaticAbilityFragment::RevealLibraryTop
                        | StaticAbilityFragment::CastCreatureFromLibraryTop
                        | StaticAbilityFragment::CastCreatureOfChosenTypeFromLibraryTop
                        | StaticAbilityFragment::CastFromLibraryTop(_)
                        | StaticAbilityFragment::CastFromLibraryTopIf { .. }
                        | StaticAbilityFragment::CastFromLibraryTopByRemovingCreatureCounter
                        | StaticAbilityFragment::CastInstantSorceryFromLibraryTopOnceEachTurn
                            | StaticAbilityFragment::CastFromLibraryTopSharingLinkedTypeOnceEachTurn
                        | StaticAbilityFragment::CastFromLibraryTopOnceEachOwnTurn(_)
                        | StaticAbilityFragment::CastCreaturePowerAtMostFromLibraryTopOnceEachTurn(
                            _
                        )
                        | StaticAbilityFragment::PlayFromLibraryTopWhileAttachedToCreature
                        | StaticAbilityFragment::PlayFromLibraryTopAfterAttacking
                        | StaticAbilityFragment::CastSubtypesFromLibraryTopWithCounter(_)
                        | StaticAbilityFragment::PlayLandFromLibraryTop
                        | StaticAbilityFragment::PlayFromLibraryTopForLife
                        | StaticAbilityFragment::PlayLandFromGraveyard
                        | StaticAbilityFragment::PlayFromGraveyardDuringOwnTurn
                        | StaticAbilityFragment::CastCyclingSpellsFromGraveyard
                        | StaticAbilityFragment::EmblemPlayPermanentFromGraveyard
                        | StaticAbilityFragment::EmblemPlaySourceExilesAnyColor
                        | StaticAbilityFragment::CastArtifactCreatureFromGraveyardOnceEachTurnWithFinality
                        | StaticAbilityFragment::CastAuraOrEquipmentFromGraveyardOnceEachOwnTurn
                        | StaticAbilityFragment::PlayPermanentFromGraveyardOrOutsideOnceEachTurn
                        | StaticAbilityFragment::PlayFromGraveyardOnceEachOwnTurn { .. }
                        | StaticAbilityFragment::CastFromGraveyardOnceEachOwnTurnBySacrificingCreature(_)
                        | StaticAbilityFragment::GraveyardInstantSorceryFlashback
                        | StaticAbilityFragment::OwnTurnGraveyardFlashbackExceptSubtype(_)
                        | StaticAbilityFragment::OwnTurnGraveyardSubtypeFlashback { .. }
                        | StaticAbilityFragment::LinkedExilePaidCastOnOwnTurnWithFlash
                        | StaticAbilityFragment::LinkedExilePaidCastAnyOwner(_)
                        | StaticAbilityFragment::PlayLinkedExileAnyColorAtClassLevel(_)
                        | StaticAbilityFragment::PlayCollectedExileOnceEachTurn
                        | StaticAbilityFragment::PlayOwnedExileWithCounter(_)
                        | StaticAbilityFragment::CastOpponentsIceExileWithSnowMana
                        | StaticAbilityFragment::GrantManaCostMayhem
                        | StaticAbilityFragment::GrantGraveyardJumpStartForColorCount(_)
                        | StaticAbilityFragment::GrantGraveyardEscape(_)
                        | StaticAbilityFragment::CastFromGraveyardWithLife { .. }
                        | StaticAbilityFragment::CastFromGraveyardWithLifeDuringOwnTurn { .. }
                        | StaticAbilityFragment::SpendAnyManaForCreatures
                        | StaticAbilityFragment::SpendAnyColorForSpellSubtype(_)
                        | StaticAbilityFragment::GraveyardPermanentTypes
                        | StaticAbilityFragment::GraveyardSmallCreaturesWithFinality
                        | StaticAbilityFragment::GrantGraveyardCreatureSneak { .. }
                        | StaticAbilityFragment::CastGraveyardCreaturesUsingSneak { .. }
                        | StaticAbilityFragment::ForeignStashPlay
                        | StaticAbilityFragment::FreeSpellCast(_)
                        | StaticAbilityFragment::FreeFirstSpellOnOwnTurn
                        | StaticAbilityFragment::FreeSpellCastAtMostControlledLands
                        | StaticAbilityFragment::GrantHandWarp { .. }
                        | StaticAbilityFragment::ColoredLegendaryWebSlinging(_)
                )
            })
        })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn has_fragment<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    predicate: impl Fn(&StaticAbilityFragment) -> bool,
) -> bool {
    has_fragment_from(world, Some(player), |_, fragment| predicate(fragment))
}
fn has_fragment_from<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Option<Player>,
    predicate: impl Fn(CardId, &StaticAbilityFragment) -> bool,
) -> bool {
    world.static_sources().iter().any(|&id| {
        let object = world.object(id);
        let matches = |fragment: &StaticAbilityFragment| predicate(id, fragment);
        object.zone == Zone::Battlefield
            && player.is_none_or(|player| object.controller == player)
            && object
                .card
                .static_ability_groups()
                .iter()
                .any(|g| g.fragments.iter().any(matches))
            && world.fragment_available(id, matches)
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn emblem_permanent_graveyard_origin_available<
    W: ability_world::CharacteristicWorld + ?Sized,
>(
    world: &W,
    player: Player,
) -> bool {
    world.static_sources().iter().any(|&id| {
        let object = world.object(id);
        object.zone == Zone::Command
            && object.controller == player
            && object.card.is_emblem()
            && object.card.static_ability_groups().iter().any(|group| {
                group.fragments.iter().any(|fragment| {
                    matches!(
                        fragment,
                        StaticAbilityFragment::EmblemPlayPermanentFromGraveyard
                    )
                })
            })
    })
}
fn attached_to_creature<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> bool {
    world.object(id).attached_to.is_some_and(|bearer| {
        world.attachment_link(world.reference(id), bearer) && world.kinds(bearer.card) & 1 != 0
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn source_attacked<W: ability_world::CharacteristicWorld + ?Sized>(world: &W, id: CardId) -> bool {
    world
        .game()
        .state
        .attacked_this_turn
        .contains(&world.reference(id))
}
pub(super) fn graveyard_land_plays_prohibited<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    actor: Player,
) -> bool {
    has_fragment(world, actor.other(), |fragment| {
        matches!(
            fragment,
            StaticAbilityFragment::OpponentGraveyardLandPlaysProhibited
        )
    })
}

/// The land route changes only its origin. Timing and the land allowance are
/// checked by the ordinary play action.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn land_origin_available<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    origin: Zone,
) -> bool {
    let state = &world.game().state.players[player.index()];
    if origin == Zone::Library && (state.library_top_life_play || state.library_top_play) {
        return true;
    }
    if origin == Zone::Graveyard && graveyard_land_plays_prohibited(world, player) {
        return false;
    }
    if origin == Zone::Graveyard && emblem_permanent_graveyard_origin_available(world, player) {
        return true;
    }
    if origin == Zone::Graveyard
        && let Some(rows) = world.game().state.self_granted_abilities.as_deref()
        && rows
            .iter()
            .any(|row| row.kind == SelfGrantedAbilityKind::PlayLandFromGraveyard)
    {
        let query = characteristic_query::CharacteristicQuery::in_world(world);
        if rows.iter().any(|row| {
            row.kind == SelfGrantedAbilityKind::PlayLandFromGraveyard
                && world.object(row.recipient.card).zone == Zone::Battlefield
                && world.reference(row.recipient.card) == row.recipient
                && world.object(row.recipient.card).controller == player
                && row
                    .expires_turn
                    .is_none_or(|turn| turn == world.game().state.turn)
                && query.self_grant_available(row.recipient, row.timestamp)
        }) {
            return true;
        }
    }
    has_fragment_from(world, Some(player), |id, fragment| {
        match (origin, fragment) {
            (Zone::Library, StaticAbilityFragment::PlayFromLibraryTopWhileAttachedToCreature) => {
                attached_to_creature(world, id)
            }
            (Zone::Library, StaticAbilityFragment::PlayFromLibraryTopAfterAttacking) => {
                source_attacked(world, id)
            }
            (Zone::Library, StaticAbilityFragment::PlayLandFromLibraryTop)
            | (Zone::Library, StaticAbilityFragment::PlayFromLibraryTopForLife)
            | (Zone::Graveyard, StaticAbilityFragment::PlayLandFromGraveyard) => true,
            _ => false,
        }
    })
}
fn is_library_top<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    card: CardId,
) -> bool {
    let object = world.object(card);
    object.zone == Zone::Library
        && object.owner == player
        && object.is_card()
        && world.game().state.players[player.index()]
            .library
            .iter()
            .rev()
            .copied()
            .find(|&id| {
                let candidate = world.object(id);
                candidate.zone == Zone::Library && candidate.is_card()
            })
            == Some(card)
}
/// The grant authorizes only the current top of the other player's library.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn foreign_library_top<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    card: CardId,
) -> bool {
    world.game().state.players[player.index()].opposing_library_top_play
        && is_library_top(world, player.other(), card)
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn library_cast_guard<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    id: CardId,
    fragment: &StaticAbilityFragment,
) -> bool {
    match *fragment {
        StaticAbilityFragment::CastFromLibraryTopIf { value, minimum, .. } => {
            world
                .game()
                .stat_value_in_world(world, value, world.reference(id), player)
                >= minimum
        }
        _ => true,
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn ordinary_library_spell_permission<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    definition: Card,
    mana_value: u64,
) -> bool {
    let subtypes = subtypes::spell_subtypes(world, player, definition, GrantedSubtypes::default());
    let keywords = std::cell::OnceCell::new();
    !definition.is_land()
        && (world.game().state.players[player.index()].library_top_play
            || has_fragment_from(world, Some(player), |id, fragment| match fragment {
                StaticAbilityFragment::CastCreatureFromLibraryTop => definition.is_creature(),
                StaticAbilityFragment::CastCreatureOfChosenTypeFromLibraryTop => {
                    definition.is_creature()
                        && matches!(
                            world.entry_value(world.reference(id)), Some(EntryChoiceValue::CreatureType(chosen))
                                if subtypes.has(definition, chosen.name())
                        )
                }
                f @ (StaticAbilityFragment::CastFromLibraryTop(filter)
                | StaticAbilityFragment::CastFromLibraryTopIf { filter, .. }) => {
                    library_cast_guard(world, player, id, f)
                        && filter.matches_characteristics(
                            definition,
                            mana_value,
                            characteristic_layers::add_nonland_permanent_artifact(
                                world,
                                player,
                                definition.kind_mask(),
                            ),
                            |subtype| subtypes.has(definition, subtype),
                            |wanted| {
                                definition.keywords().intersects(wanted)
                                    || keywords
                                        .get_or_init(|| {
                                            characteristic_query::CharacteristicQuery::in_world(
                                                world,
                                            )
                                            .proposed_spell_keywords(player, definition, subtypes)
                                        })
                                        .intersects(wanted)
                            },
                        )
                }
                StaticAbilityFragment::PlayFromLibraryTopWhileAttachedToCreature => {
                    attached_to_creature(world, id)
                }
                StaticAbilityFragment::PlayFromLibraryTopAfterAttacking => {
                    source_attacked(world, id)
                }
                _ => false,
            }))
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn library_spell_with_counter_permission<
    W: ability_world::CharacteristicWorld + ?Sized,
>(
    world: &W,
    player: Player,
    definition: Card,
) -> bool {
    let subtypes = subtypes::spell_subtypes(world, player, definition, GrantedSubtypes::default());
    !definition.is_land()
        && has_fragment(world, player, |fragment| match fragment {
            StaticAbilityFragment::CastSubtypesFromLibraryTopWithCounter(types) => {
                types
                    .iter()
                    .any(|subtype| subtypes.has(definition, subtype))
                    || definition.keywords().contains(Keywords::CHANGELING)
            }
            _ => false,
        })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn add_library_spell_value_cuts<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    definition: Card,
    cuts: &mut Vec<u64>,
) {
    for &id in world.static_sources() {
        let object = world.object(id);
        if object.zone != Zone::Battlefield || object.controller != player {
            continue;
        }
        for fragment in object
            .card
            .static_ability_groups()
            .iter()
            .flat_map(|group| group.fragments)
        {
            if let StaticAbilityFragment::CastFromLibraryTop(filter)
            | StaticAbilityFragment::CastFromLibraryTopIf { filter, .. } = fragment
                && library_cast_guard(world, player, id, fragment)
                && world.fragment_available(id, |candidate| std::ptr::eq(candidate, fragment))
            {
                filter.add_scalar_x_cuts(definition, cuts);
            }
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn library_spell_face_permission<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    definition: Card,
) -> bool {
    if library_spell_value_permission(world, player, definition, definition.fixed_mana_value()) {
        return true;
    }
    let symbols = u64::from(definition.x_symbols());
    if definition.is_land() || symbols == 0 {
        return false;
    }
    let mut cuts = Vec::new();
    add_library_spell_value_cuts(world, player, definition, &mut cuts);
    cuts.into_iter()
        .filter(|&x| x <= u64::from(u32::MAX))
        .any(|x| {
            ordinary_library_spell_permission(
                world,
                player,
                definition,
                definition.fixed_mana_value() + symbols * x,
            )
        })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn library_spell_value_permission<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    definition: Card,
    mana_value: u64,
) -> bool {
    ordinary_library_spell_permission(world, player, definition, mana_value)
        || library_spell_with_counter_permission(world, player, definition)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn library_spell_origin_available<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    card: CardId,
    definition: Card,
) -> bool {
    (is_library_top(world, player, card)
        && library_spell_face_permission(world, player, definition))
        || (!definition.is_land() && foreign_library_top(world, player, card))
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn spends_any_type<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    purpose: mana_lots::Purpose,
) -> bool {
    matches!(purpose, mana_lots::Purpose::Spell(source) if source.spend_any_mana
        || source.linked_mana_source.is_some_and(|linked|
            exile::threshold_linked_source_available(world, player, linked)))
        || (matches!(purpose, mana_lots::Purpose::Spell(source) if source.kinds & 1 != 0)
            && has_fragment(world, player, |f| {
                matches!(f, StaticAbilityFragment::SpendAnyManaForCreatures)
            }))
        || (matches!(purpose, mana_lots::Purpose::Spell(source) if source.foreign_stash)
            && world.game().state.active == player
            && has_fragment(world, player, |f| {
                matches!(f, StaticAbilityFragment::ForeignStashPlay)
            }))
}
pub(super) fn activation_spends_any_color<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    source: ObjectRef,
    slot: Option<u64>,
) -> bool {
    let object = world.object(source.card);
    let live = object.zone == Zone::Battlefield
        && object.controller == player
        && world.reference(source.card) == source;
    if live && slot.is_some_and(|slot| inherited_activations::spends_any_color(world, source, slot))
    {
        return true;
    }
    let creature = live && world.kinds(source.card) & 1 != 0;
    has_fragment(world, player, |fragment| {
        matches!(fragment, StaticAbilityFragment::SpendManaAsAnyColor)
            || (creature
                && matches!(
                    fragment,
                    StaticAbilityFragment::SpendAnyColorForCreatureActivations
                ))
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn spends_snow_as_any_color<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    purpose: mana_lots::Purpose,
) -> bool {
    matches!(purpose, mana_lots::Purpose::Spell(source) if source.opposing_ice_exile)
        && has_fragment(world, player, |fragment| {
            matches!(
                fragment,
                StaticAbilityFragment::CastOpponentsIceExileWithSnowMana
            )
        })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn spends_mana_as_any_color<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
) -> bool {
    has_fragment(world, player, |fragment| {
        matches!(fragment, StaticAbilityFragment::SpendManaAsAnyColor)
    })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn spends_any_color<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    purpose: mana_lots::Purpose,
) -> bool {
    match purpose {
        mana_lots::Purpose::Spell(source) => {
            source.spend_any_color
                || source.color_payment_source.is_some_and(|provider| {
                    let id = provider.object().card;
                    let object = world.object(id);
                    if object.zone != Zone::Battlefield
                        || object.controller != player
                        || world.reference(id) != provider.object()
                    {
                        return false;
                    }
                    let ability_origin = match provider {
                        CastColorPaymentSource::Collection { ability_origin, .. } => ability_origin,
                        CastColorPaymentSource::LinkedClass {
                            object,
                            ability_origin,
                            minimum_class_level,
                        } => {
                            return linked_class_play_level(world, player, object, ability_origin)
                                == Some(minimum_class_level);
                        }
                        CastColorPaymentSource::ControlledAllowance { allowance, .. } => {
                            return world.game().state.linked_choices.as_ref().is_some_and(
                                |state| {
                                    state.paid_exile_allowances.iter().any(|grant| {
                                        grant.view.id == allowance
                                            && grant.view.player == player
                                            && grant.view.source == provider.object()
                                    })
                                },
                            );
                        }
                    };
                    if world.ability_origin(id) != ability_origin {
                        return false;
                    }
                    let query = characteristic_query::CharacteristicQuery::in_world(world);
                    world
                        .recipe(id)
                        .definition
                        .static_ability_groups()
                        .iter()
                        .flat_map(|group| group.fragments)
                        .any(|fragment| {
                            matches!(
                                fragment,
                                StaticAbilityFragment::PlayCollectedExileOnceEachTurn
                            ) && query.continuous_fragment_available(id, |found| {
                                std::ptr::eq(fragment, found)
                            })
                        })
                })
                || has_fragment(world, player, |fragment| match *fragment {
                    StaticAbilityFragment::SpendManaAsAnyColor => true,
                    StaticAbilityFragment::SpendAnyColorForSpellSubtype(subtype) => {
                        subtypes::spell_subtypes(world, player, source.card, source.subtypes)
                            .has(source.card, subtype)
                    }
                    _ => false,
                })
        }
        mana_lots::Purpose::Activation(source) => source.source_object.map_or_else(
            || spends_mana_as_any_color(world, player),
            |object| activation_spends_any_color(world, player, object, source.activation_slot),
        ),
        _ => spends_mana_as_any_color(world, player),
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn linked_class_play_level<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    source: ObjectRef,
    origin: Option<u64>,
) -> Option<u8> {
    let object = world.object(source.card);
    if object.zone != Zone::Battlefield
        || object.controller != player
        || world.reference(source.card) != source
        || world.ability_origin(source.card) != origin
    {
        return None;
    }
    let query = characteristic_query::CharacteristicQuery::in_world(world);
    world
        .recipe(source.card)
        .definition
        .static_ability_groups()
        .iter()
        .flat_map(|group| group.fragments)
        .find_map(|fragment| {
            let StaticAbilityFragment::PlayLinkedExileAnyColorAtClassLevel(minimum) = *fragment
            else {
                return None;
            };
            (object.class_level >= minimum
                && query.continuous_fragment_available(source.card, |found| {
                    std::ptr::eq(found, fragment)
                }))
            .then_some(minimum)
        })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
pub(super) struct PaymentRequirements {
    pub required: Mana,
    pub generic: u64,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl PaymentRequirements {
    pub(super) fn new(required: Mana, generic: u32) -> Self {
        Self {
            required,
            generic: u64::from(generic),
        }
    }

    pub(super) fn substitute(mut self, symbols: usize) -> Self {
        for amount in &mut self.required[..symbols] {
            self.generic += u64::from(std::mem::take(amount));
        }
        self
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn activation_payment_cost<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    source: ObjectRef,
    slot: Option<u64>,
    cost: ManaCost,
) -> PaymentRequirements {
    let payment = PaymentRequirements::new(cost.colored, cost.generic);
    if cost.colored[..5] != [0; 5] && activation_spends_any_color(world, player, source, slot) {
        payment.substitute(5)
    } else {
        payment
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn payment_requirements<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    player: Player,
    purpose: mana_lots::Purpose,
    required: Mana,
    generic: u32,
) -> PaymentRequirements {
    let payment = PaymentRequirements::new(required, generic);
    if spends_any_type(world, player, purpose) {
        payment.substitute(6)
    } else if required[..5] != [0; 5] && spends_any_color(world, player, purpose) {
        payment.substitute(5)
    } else {
        payment
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn payment_goal<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    goal: &FundingGoal,
    purpose: mana_lots::Purpose,
) -> PaymentRequirements {
    payment_requirements(world, goal.actor, purpose, goal.required, goal.generic)
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn filtered_free_cast_available(&self, player: Player, definition: Card) -> bool {
        if definition.is_land() {
            return false;
        }
        if !self.state.players[player.index()].has_cast_spell_this_game
            && definition.static_ability_groups().iter().any(|group| {
                group.fragments.iter().any(|fragment| {
                    matches!(fragment, StaticAbilityFragment::SelfFreeFirstSpellThisGame)
                })
            })
        {
            return true;
        }
        let first_spell = self.state.active == player
            && self.state.players[player.index()].spells_cast_this_turn == 0;
        let only_controller = (!first_spell).then_some(player);
        let subtypes =
            subtypes::spell_subtypes(self, player, definition, GrantedSubtypes::default());
        has_fragment_from(self, only_controller, |id, fragment| match *fragment {
            StaticAbilityFragment::FreeSpellCast(filter) => {
                self.state.objects[id as usize].controller == player
                    && filter.matches_characteristics(
                        definition,
                        definition.fixed_mana_value(),
                        characteristic_layers::add_nonland_permanent_artifact(
                            self,
                            player,
                            definition.kind_mask(),
                        ),
                        |subtype| subtypes.has(definition, subtype),
                        |wanted| definition.keywords().intersects(wanted),
                    )
            }
            StaticAbilityFragment::FreeFirstSpellOnOwnTurn => first_spell,
            StaticAbilityFragment::FreeSpellCastAtMostControlledLands => {
                self.state.objects[id as usize].controller == player
                    && self
                        .state
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(index, object)| {
                            object.zone == Zone::Battlefield
                                && object.controller == player
                                && self.current_kinds(*index as CardId) & 2 != 0
                        })
                        .count() as u64
                        >= definition.fixed_mana_value()
            }
            _ => false,
        })
    }
    // Only rights handled by the ordinary priority traversal belong
    // here. Dedicated limited casts, life casts and plots have separate visitors.
    pub(super) fn library_top_play_origin(&self, player: Player) -> bool {
        land_origin_available(self, player, Zone::Library)
            || has_fragment_from(self, Some(player), |id, fragment| match fragment {
                StaticAbilityFragment::CastCreatureFromLibraryTop
                | StaticAbilityFragment::CastCreatureOfChosenTypeFromLibraryTop
                | StaticAbilityFragment::CastFromLibraryTop(_)
                | StaticAbilityFragment::CastSubtypesFromLibraryTopWithCounter(_) => true,
                StaticAbilityFragment::CastFromLibraryTopIf { .. } => {
                    library_cast_guard(self, player, id, fragment)
                }
                _ => false,
            })
    }
    pub(super) fn can_play_library_top_for_life(&self, player: Player) -> bool {
        self.state.players[player.index()].library_top_life_play
            || has_fragment(self, player, |fragment| {
                matches!(fragment, StaticAbilityFragment::PlayFromLibraryTopForLife)
            })
    }
    pub(super) fn can_play_static_land(&self, player: Player, card: CardId) -> bool {
        self.can_play_static_land_face(player, card, self.state.objects[card as usize].card)
    }
    pub(super) fn can_play_static_land_face(
        &self,
        player: Player,
        card: CardId,
        definition: Card,
    ) -> bool {
        if !definition.is_land() {
            return false;
        }
        let object = &self.state.objects[card as usize];
        if foreign_library_top(self, player, card) {
            return true;
        }
        object.owner == player
            && object.is_card()
            && land_origin_available(self, player, object.zone)
            && !ability_world::CharacteristicWorld::direct_entry_prohibited(self, card)
            && (object.zone != Zone::Library || is_library_top(self, player, card))
    }
    pub(super) fn can_cast_library_top(&self, player: Player, card: CardId) -> bool {
        self.can_cast_library_face(player, card, self.state.objects[card as usize].card)
    }
    pub(super) fn can_cast_library_face(
        &self,
        player: Player,
        card: CardId,
        definition: Card,
    ) -> bool {
        library_spell_origin_available(self, player, card, definition)
    }
    pub(super) fn has_library_spell_face(&self, player: Player, card: CardId) -> bool {
        let foreign = foreign_library_top(self, player, card);
        if !foreign && !is_library_top(self, player, card) {
            return false;
        }
        let physical = self.state.objects[card as usize].card;
        CastFace::choices(physical)
            .filter(|&face| face != CastFace::Back || !physical.transforming_double_face())
            .filter_map(|face| face.definition(physical))
            .chain(physical.disguise_spec().map(|_| {
                Card::from_name("@face-down/disguise").or_rollback("pinned catalogue identity")
            }))
            .any(|definition| {
                if foreign {
                    !definition.is_land()
                } else {
                    library_spell_face_permission(self, player, definition)
                }
            })
    }
    pub(super) fn can_look_library_top(&self, player: Player) -> bool {
        let state = &self.state.players[player.index()];
        let permits_look = |id, fragment: &StaticAbilityFragment| match *fragment {
            StaticAbilityFragment::LookAtLibraryTop => true,
            StaticAbilityFragment::LookAtLibraryTopIf(condition) => {
                self.stat_value(condition, self.object_ref(id), player) != 0
            }
            _ => false,
        };
        state.library_top_life_play
            || state.library_top_play
            || has_fragment_from(self, Some(player), permits_look)
            || self.state.copy_recipes.as_ref().is_some_and(|rows| {
                rows.iter().any(|row| {
                    let id = row.object.card;
                    let object = &self.state.objects[id as usize];
                    object.zone == Zone::Battlefield
                        && object.controller == player
                        && self.object_ref(id) == row.object
                        && !self.is_face_down(row.object)
                        && self.printed_abilities_available(id)
                        && row
                            .recipe
                            .definition
                            .static_ability_groups()
                            .iter()
                            .any(|group| {
                                group
                                    .fragments
                                    .iter()
                                    .any(|fragment| permits_look(id, fragment))
                                    && entry_modes::group_enabled(self, row.object, group)
                            })
                })
            })
            || self.attached_library_top_permission(player)
    }
    pub(super) fn visible_library_top(&self, viewer: Player, owner: Player) -> Option<ObjectRef> {
        if let Some(object) = self
            .private_library_top(viewer, owner)
            .or_else(|| self.continuously_revealed_library_top(owner))
        {
            return Some(object);
        }
        if self.library_top_deferred(owner) {
            return None;
        }
        if (self.shares_information(viewer, owner) && self.can_look_library_top(owner))
            || (self.shares_information(viewer, owner.other())
                && self.state.players[owner.other().index()].opposing_library_top_play)
        {
            self.top_library_card(owner).map(|id| self.object_ref(id))
        } else {
            self.public_library_top(owner)
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct GraveyardTypeUse {
    pub source: ObjectRef,
    pub turn: u32,
    pub permanent_type: PermanentType,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn visit_graveyard_permanent_plays(
        &self,
        actor: Player,
        proposed: Option<&Action>,
        sorcery: bool,
        casting_prohibited: bool,
        cast_alternatives: &[PaidCastAlternative],
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        if actor != self.state.active {
            return false;
        }
        let requested = match Self::priority_origin(proposed) {
            Some(PaidCastOrigin::GraveyardType { permission, .. }) => Some(permission),
            Some(_) => return false,
            None => None,
        };
        let graveyard = std::cell::OnceCell::new();
        let spent = std::cell::OnceCell::new();
        let land_plays_prohibited = std::cell::OnceCell::new();
        for &id in &self.state.static_sources {
            if requested.is_some_and(|source| source != self.object_ref(id)) {
                continue;
            }
            let object = &self.state.objects[id as usize];
            if object.zone != Zone::Battlefield
                || object.controller != actor
                || !object.card.static_ability_groups().iter().any(|g| {
                    g.fragments
                        .iter()
                        .any(|f| matches!(f, StaticAbilityFragment::GraveyardPermanentTypes))
                })
                || !self.printed_abilities_available(id)
            {
                continue;
            }
            let permission = self.object_ref(id);
            let cards = graveyard.get_or_init(|| self.priority_graveyard_cards(actor, proposed));
            if cards.is_empty() {
                return false;
            }
            // Index uses for this turn once. A source that has changed zones
            // no longer owns its previous incarnation's spent type.
            let spent_types = if let Some(uses) = self.state.graveyard_type_uses.as_deref() {
                let masks = spent.get_or_init(|| {
                    let mut masks = legality_work::table(0u16, self.state.objects.len());
                    for row in legality_work::rows(uses) {
                        if row.turn == self.state.turn
                            && self.object_ref(row.source.card) == row.source
                        {
                            masks[row.source.card as usize] |= row.permanent_type.mask();
                        }
                    }
                    masks
                });
                masks[id as usize]
            } else {
                0
            };
            for &card in legality_work::rows(cards) {
                let object = &self.state.objects[card as usize];
                let front_types = self.current_kinds(card) & !spent_types;
                // Start with the proposed face-down spell, then apply type grants
                // such as Encroaching Mycosynth before checking available slots.
                let disguise_types = if !casting_prohibited
                    && let Some(face) = self.disguise_cast_definition(card)
                    && (sorcery || self.cast_timing_granted(actor, self.object_ref(card), face))
                {
                    self.spell_face_kinds_for(actor, self.object_ref(card), face) & !spent_types
                } else {
                    0
                };
                let can_disguise = disguise_types != 0 && self.disguise_mana_fundable(actor, card);
                for permanent_type in PermanentType::ALL {
                    if can_disguise
                        && disguise_types & permanent_type.mask() != 0
                        && emit(Action::AnnounceDisguiseGraveyard {
                            card,
                            permission,
                            permanent_type,
                        })
                    {
                        return true;
                    }
                    if front_types & permanent_type.mask() == 0 {
                        continue;
                    }
                    let available = if permanent_type == PermanentType::Land {
                        sorcery
                            && !*land_plays_prohibited
                                .get_or_init(|| graveyard_land_plays_prohibited(self, actor))
                            && (!self.state.land_played
                                || self
                                    .continuous_land_plays(actor)
                                    .checked_add(
                                        self.state.players[actor.index()].extra_land_plays_granted,
                                    )
                                    .capacity("land allowance exhausted")
                                    > self.state.continuous_land_plays_used)
                    } else {
                        !object.card.is_land()
                            && !casting_prohibited
                            && self.permitted_cast_available(
                                actor,
                                card,
                                CastMethod::Normal,
                                CastFace::Normal,
                                sorcery,
                                false,
                            )
                    };
                    if permanent_type != PermanentType::Land
                        && !object.card.is_land()
                        && !casting_prohibited
                        && self.sneak_window(actor, card)
                        && self.permitted_cast_available(
                            actor,
                            card,
                            CastMethod::Sneak,
                            CastFace::Normal,
                            false,
                            false,
                        )
                        && emit(Action::AnnounceSneak {
                            card,
                            permission: Some(SneakPermission::GraveyardType(
                                permission,
                                permanent_type,
                            )),
                        })
                    {
                        return true;
                    }
                    if permanent_type != PermanentType::Land
                        && !casting_prohibited
                        && self.visit_paid_cast_alternative_face(
                            actor,
                            card,
                            CastFace::Normal,
                            sorcery,
                            PaidCastOrigin::GraveyardType {
                                permission,
                                permanent_type,
                            },
                            cast_alternatives,
                            emit,
                        )
                    {
                        return true;
                    }
                    if available
                        && emit(Action::PlayGraveyardPermanent {
                            card,
                            permission,
                            permanent_type,
                        })
                    {
                        return true;
                    }
                    if permanent_type != PermanentType::Land
                        && !casting_prohibited
                        && !object.card.is_land()
                        && object.card.flash_surcharge().is_some()
                        && self.permitted_cast_available(
                            actor,
                            card,
                            CastMethod::Normal,
                            CastFace::Normal,
                            sorcery,
                            true,
                        )
                        && emit(Action::AnnounceGraveyardFace {
                            object: self.object_ref(card),
                            face: CastFace::Normal,
                            flash_surcharge: true,
                            origin: PaidCastOrigin::GraveyardType {
                                permission,
                                permanent_type,
                            },
                        })
                    {
                        return true;
                    }
                }
                if spent_types & PermanentType::Land.mask() == 0
                    && sorcery
                    && self.can_play_modal_land_back(actor, object.card)
                    && !*land_plays_prohibited
                        .get_or_init(|| graveyard_land_plays_prohibited(self, actor))
                    && !ability_world::CharacteristicWorld::direct_entry_prohibited(self, card)
                    && emit(Self::permitted_land_play(
                        self.object_ref(card),
                        LandPlayPermission::GraveyardType { source: permission },
                        CastFace::Back,
                    ))
                {
                    return true;
                }

                if casting_prohibited {
                    continue;
                }
                for face in CastFace::choices(object.card).filter(|&face| {
                    matches!(face, CastFace::Back | CastFace::Prototype)
                        || face.room_door().is_some()
                }) {
                    let Some(definition) = face.definition(object.card).filter(|d| !d.is_land())
                    else {
                        continue;
                    };
                    let types = self.spell_face_kinds_for(actor, self.object_ref(card), definition)
                        & !spent_types;
                    if types == 0 {
                        continue;
                    }
                    let door = face.room_door();
                    let cast_options = [false, true].map(|flash_surcharge| {
                        let available =
                            (!flash_surcharge || door.is_some() || face == CastFace::Prototype)
                                && self.permitted_cast_available(
                                    actor,
                                    card,
                                    CastMethod::Normal,
                                    face,
                                    sorcery,
                                    flash_surcharge,
                                );
                        (flash_surcharge, available)
                    });
                    for permanent_type in PermanentType::ALL
                        .into_iter()
                        .filter(|ty| types & ty.mask() != 0)
                    {
                        if self.visit_paid_cast_alternative_face(
                            actor,
                            card,
                            face,
                            sorcery,
                            PaidCastOrigin::GraveyardType {
                                permission,
                                permanent_type,
                            },
                            cast_alternatives,
                            emit,
                        ) || cast_options
                            .into_iter()
                            .any(|(flash_surcharge, available)| {
                                available
                                    && emit(match door {
                                        Some(door) => Action::AnnounceGraveyardRoom {
                                            card,
                                            door,
                                            flash_surcharge,
                                            permission,
                                            permanent_type,
                                        },
                                        None if face == CastFace::Prototype => {
                                            Action::AnnounceGraveyardFace {
                                                object: self.object_ref(card),
                                                face,
                                                flash_surcharge,
                                                origin: PaidCastOrigin::GraveyardType {
                                                    permission,
                                                    permanent_type,
                                                },
                                            }
                                        }
                                        None => Action::AnnounceGraveyardBack {
                                            card,
                                            permission,
                                            permanent_type,
                                        },
                                    })
                            })
                        {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }
    pub(super) fn spent_graveyard_types(&self, source: ObjectRef) -> u16 {
        self.state.graveyard_type_uses.as_deref().map_or(0, |rows| {
            rows.iter()
                .filter(|row| row.source == source && row.turn == self.state.turn)
                .fold(0, |mask, row| mask | row.permanent_type.mask())
        })
    }
    pub(super) fn consume_graveyard_type(
        &mut self,
        source: ObjectRef,
        permanent_type: PermanentType,
    ) {
        let turn = self.state.turn;
        let rows = self
            .state
            .graveyard_type_uses
            .get_or_insert_with(Default::default);
        rows.retain(|row| row.turn == turn);
        rows.try_reserve(1)
            .capacity("graveyard permission use allocation exhausted");
        rows.push(GraveyardTypeUse {
            source,
            turn,
            permanent_type,
        });
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn foreign_stash(&self, player: Player, card: CardId) -> bool {
        let object = &self.state.objects[card as usize];
        object.zone == Zone::Exile
            && object.owner != player
            && self.counter_count(card, CounterKind::Stash) > 0
    }
    pub(super) fn can_play_foreign_stash(&self, player: Player, card: CardId) -> bool {
        self.state.active == player
            && self.foreign_stash(player, card)
            && has_fragment(self, player, |f| {
                matches!(f, StaticAbilityFragment::ForeignStashPlay)
            })
    }
    pub(super) fn exile_discarded_with_stash(&mut self, item: &SpellView) {
        let Some(subject) = &item.reflexive_subject else {
            return;
        };
        let object = subject.object;
        if self.object_ref(object.card) != object
            || self.state.objects[object.card as usize].zone != Zone::Graveyard
        {
            return;
        }
        let event = self.move_object(object.card, Zone::Exile);
        if event.moved && event.destination == Zone::Exile {
            self.effect_counter(
                event.after.card,
                CounterKind::Stash,
                1,
                replacements::ResumeMode::Program,
            );
        }
    }
}

/// Printed-cost casting permission; kinds are checked against the chosen spell face.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ResolutionPaidCast {
    pub kinds: u8,
    #[serde(skip_serializing_if = "is_zero_u32")]
    pub generic_reduction: u32,
    pub exile_instants_sorceries: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub bottom_on_graveyard: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub spend_any_mana: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ResolutionFreeCasts {
    #[serde(skip_serializing_if = "is_false")]
    pub discard_instead_of_mana: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub uncast_to_hand: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub siege_transformed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid: Option<ResolutionPaidCast>,
    /// Nonzero masks constrain the type of each offered spell face.
    #[serde(skip_serializing_if = "is_zero_u8")]
    pub spell_kinds: u8,
    /// Successful spells still permitted by this immediate casting instruction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub casts_remaining: Option<u16>,
    /// Exact proposed child; only its committed cast consumes a quota.
    #[serde(skip)]
    pub(super) pending_cast: Option<(u64, ObjectRef)>,
    /// Inclusive total spell mana value remaining for this free-cast instruction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining_mana_value: Option<u64>,
    pub alternative_cost: Option<ManaCost>,
    pub maximum_mana_value: Option<u64>,
    /// The offered spell face must have this permanent type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permanent_type: Option<PermanentType>,
    /// The offered face must be a permanent spell.
    #[serde(skip_serializing_if = "is_false")]
    pub permanent_spell_only: bool,
    pub origin: Zone,
    /// Additional source zone if this single casting permission spans two zones.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_origin: Option<Zone>,
    /// This permission also covers the player's exact, legally viewable cards in exile.
    #[serde(skip_serializing_if = "is_false")]
    pub include_owned_viewable_exile: bool,
    pub exile_on_graveyard: bool,
    pub allow_lands: bool,
    pub player: Player,
    pub remaining: Vec<ObjectRef>,
}

impl ResolutionFreeCasts {
    fn includes_origin(&self, zone: Zone) -> bool {
        zone == self.origin
            || Some(zone) == self.additional_origin
            || (self.include_owned_viewable_exile && zone == Zone::Exile)
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn resolution_cast_instruction(&self) -> Option<Instruction> {
        let resolution = self.state.resolving.as_ref()?;
        resolution
            .program
            .get(resolution.pc.checked_sub(1)?)
            .copied()
    }

    pub(super) fn offer_library_top_free_once_per_turn(&mut self, item: &SpellView) -> bool {
        let player = item.controller;
        let Some(id) = self.top_library_card(player) else {
            return false;
        };
        let object = self.object_ref(id);
        self.remember_private_library_top(player, player, object);
        // An already queued trigger can still perform the mandatory look.
        if self.optional_ability_used(item) {
            return false;
        }
        self.offer_exact_free_cast(player, object, Zone::Library, None);
        true
    }

    pub(super) fn public_library_cast_offer(&self) -> bool {
        matches!(
            self.resolution_cast_instruction(),
            Some(
                Instruction::RevealTopLandOrCastFor(_)
                    | Instruction::RevealLibraryUntilMayCastFree(_)
                    | Instruction::RevealLibraryTopMayCastFreeUpTo(_)
                    | Instruction::RevealLibraryTopPlayFreeElseExile
            )
        )
    }

    pub(super) fn public_draw_copy_cast_offer(&self) -> bool {
        matches!(
            self.resolution_cast_instruction(),
            Some(Instruction::CopyRevealedDrawMayCast { .. })
        )
    }

    fn resolution_cast_alternative_method(&self) -> CastMethod {
        match self.resolution_cast_instruction() {
            Some(Instruction::OfferMadnessCast(_)) => CastMethod::Madness,
            Some(
                Instruction::CopyRememberedCardMayCast {
                    alternative: Some(_),
                }
                | Instruction::RevealTopLandOrCastFor(_),
            ) => CastMethod::ResolutionAlternative,
            _ => CastMethod::Miracle,
        }
    }

    pub(super) fn resolution_alternative_cost_for(&self, item: &SpellView) -> Option<ManaCost> {
        item.cast
            .filter(|cast| cast.method.uses_resolution_alternative())?;
        self.state.resolution_free_casts.as_ref()?.alternative_cost
    }

    pub(super) fn offer_madness_cast(&mut self, item: &SpellView, cost: ManaCost) -> bool {
        let Some(source) = item.source else {
            return false;
        };
        if self.object_ref(source.id) != source.object
            || self.state.objects[source.id as usize].zone != Zone::Exile
        {
            return false;
        }
        self.offer_exact_free_cast(item.controller, source.object, Zone::Exile, None);
        self.state
            .resolution_free_casts
            .as_mut()
            .or_rollback("suspended cast")
            .alternative_cost = Some(cost);
        if self.visit_resolution_casts(item.controller, &mut |action| {
            matches!(action, Action::CastExiledDuringResolution { .. })
        }) {
            return true;
        }
        self.finish_resolution_free_casts();
        false
    }

    pub(super) fn finish_resolution_free_casts(&mut self) {
        let Some(offer) = self.state.resolution_free_casts.take() else {
            return;
        };
        if self.public_draw_copy_cast_offer() {
            for object in offer.remaining {
                self.cease_card_copy(object);
            }
        } else if self.resolution_cast_instruction()
            == Some(Instruction::RevealLibraryTopPlayFreeElseExile)
        {
            self.move_unplayed_library_cards(offer.player, &offer.remaining, Zone::Exile);
        } else if offer.uncast_to_hand {
            if offer.origin == Zone::Library {
                self.move_unplayed_library_cards(offer.player, &offer.remaining, Zone::Hand);
            } else {
                self.move_exact_exiles_to_hand(&offer.remaining);
            }
        } else if self.resolution_cast_alternative_method() == CastMethod::Madness {
            for object in offer.remaining {
                if self.object_ref(object.card) == object
                    && self.state.objects[object.card as usize].zone == Zone::Exile
                {
                    // A declined madness spell reaches the graveyard as the
                    // continuation of the discard, with a new exact incarnation.
                    let event = self.move_object(object.card, Zone::Graveyard);
                    self.record_mayhem_discards(std::slice::from_ref(&event));
                }
            }
        }
    }

    fn move_exact_exiles_to_hand(&mut self, exiled: &[ObjectRef]) {
        let ids: Vec<_> = exiled
            .iter()
            .filter_map(|&object| {
                (self.object_ref(object.card) == object
                    && self.state.objects[object.card as usize].zone == Zone::Exile)
                    .then_some(object.card)
            })
            .collect();
        if ids.is_empty() {
            return;
        }
        // Knowledge of a face-down card does not become public when it moves to hand.
        let known = ids
            .iter()
            .copied()
            .filter(|&id| {
                self.can_view_hideaway(
                    self.state.objects[id as usize].owner.other(),
                    self.object_ref(id),
                )
            })
            .collect::<Vec<_>>();
        let events = self.move_objects_raw(&ids, Zone::Hand);
        for event in &events {
            if event.moved
                && event.destination == Zone::Hand
                && known.contains(&event.before.id)
                && !self.state.known_hand.contains(&event.after)
            {
                self.state.known_hand.push(event.after);
            }
        }
        self.finish_zone_events(&events, &[]);
    }

    pub(super) fn cast_one_remembered_exile_free_then_rest_to_hand(
        &mut self,
        player: Player,
        minimum: u16,
    ) -> bool {
        let exiled = std::mem::take(&mut self.state.active_resolution_mut().milled);
        if exiled.is_empty() || exiled.len() < usize::from(minimum) {
            self.move_exact_exiles_to_hand(&exiled);
            return false;
        }
        self.offer_exact_free_casts(player, exiled.into(), Zone::Exile, None, true);
        true
    }

    pub(super) fn exile_until_first_nonland(&mut self, player: Player) -> Option<ObjectRef> {
        self.exile_until_first_nonland_recording(player, |_| ())
    }

    fn exile_until_first_nonland_recording(
        &mut self,
        player: Player,
        mut record: impl FnMut(ObjectRef),
    ) -> Option<ObjectRef> {
        let cards = exile::top_library_cards(self, player, u128::MAX);
        for id in cards {
            if self.state.objects[id as usize].zone != Zone::Library {
                continue;
            }
            let event = self.move_object(id, Zone::Exile);
            if event.moved && event.destination == Zone::Exile {
                record(event.after);
                if event.before.kinds & 2 == 0 {
                    return Some(event.after);
                }
            }
        }
        None
    }

    pub(super) fn start_exile_each_until_nonland_casts(
        &mut self,
        item: &SpellView,
        maximum_casts: u16,
    ) -> bool {
        let mut exiled = Vec::new();
        for player in [self.state.active, self.state.active.other()] {
            self.exile_until_first_nonland_recording(player, |object| exiled.push(object));
        }
        self.state.active_resolution_mut().milled = exiled.into();
        self.start_effect_choice(
            item,
            EffectChoiceKind::ExcludeExiledCardFromCast { maximum_casts },
            PlayerSet::Opponent,
            evidence::cost(0).filter,
            1,
            None,
        )
    }

    pub(super) fn offer_free_casts_after_exclusion(
        &mut self,
        player: Player,
        excluded: Option<ObjectRef>,
        maximum_casts: u16,
    ) -> bool {
        let mut remaining = std::mem::take(&mut self.state.active_resolution_mut().milled);
        remaining.retain(|&object| {
            let card = &self.state.objects[object.card as usize];
            excluded != Some(object)
                && card.zone == Zone::Exile
                && self.object_ref(object.card) == object
                && CastFace::choices(card.card).any(|face| {
                    face.definition(card.card)
                        .is_some_and(|face| !face.is_land())
                })
        });
        if remaining.is_empty() || maximum_casts == 0 {
            return false;
        }
        self.offer_bounded_exact_free_casts(player, remaining.into(), Zone::Exile, maximum_casts);
        true
    }

    pub(super) fn remembered_exile_copy_candidate(
        &self,
        object: ObjectRef,
        excluded_kinds: u16,
    ) -> bool {
        self.is_exact_face_up_exile_card(object)
            && self.current_kinds(object.card) & excluded_kinds == 0
            && legality_work::rows(
                &match self.state.resolving.as_ref() {
                    Some(value) => value,
                    None => return false,
                }
                .milled,
            )
            .contains(&object)
    }

    pub(super) fn choose_remembered_exile_to_copy(
        &mut self,
        item: &SpellView,
        excluded_kinds: u16,
    ) -> bool {
        let mut candidates = self
            .state
            .resolving
            .as_ref()
            .or_rollback("active resolution")
            .milled
            .iter()
            .copied()
            .filter(|&object| self.remembered_exile_copy_candidate(object, excluded_kinds));
        let Some(first) = candidates.next() else {
            self.state.active_resolution_mut().milled.clear();
            return false;
        };
        if candidates.next().is_none() {
            return self.offer_remembered_exile_copy(item.controller, first, excluded_kinds);
        }
        self.start_effect_choice(
            item,
            EffectChoiceKind::CopyRememberedExileCastFree { excluded_kinds },
            PlayerSet::Controller,
            evidence::cost(0).filter,
            1,
            None,
        )
    }

    pub(super) fn copy_linked_exile_cards_cast_free(&mut self, item: &SpellView) -> bool {
        let Some(source) = item.source else {
            return false;
        };
        let linked = self.linked_exile_for_cohort(
            source.object,
            item.source_ability_origin,
            item.linked_activation_cohort(),
        );
        let mut remaining = Vec::new();
        for object in linked {
            if self.is_exact_face_up_exile_card(object) {
                let recipe = self.copiable_recipe(object);
                let copy = self.allocate_card_copy(recipe.definition, item.controller);
                self.set_copy_recipe(copy, recipe);
                remaining.push(copy);
            }
        }
        if remaining.is_empty() {
            return false;
        }
        self.offer_exact_free_casts(item.controller, remaining, Zone::Exile, None, false);
        self.state
            .resolution_free_casts
            .as_mut()
            .or_rollback("suspended cast")
            .casts_remaining = None;
        true
    }

    pub(super) fn offer_remembered_exile_copy(
        &mut self,
        controller: Player,
        object: ObjectRef,
        excluded_kinds: u16,
    ) -> bool {
        let valid = self.remembered_exile_copy_candidate(object, excluded_kinds);
        self.state.active_resolution_mut().milled.clear();
        if !valid {
            return false;
        }
        let recipe = self.copiable_recipe(object);
        let copy = self.allocate_card_copy(recipe.definition, controller);
        self.set_copy_recipe(copy, recipe);
        self.offer_exact_free_cast(controller, copy, Zone::Exile, None);
        if self.visit_resolution_casts(controller, &mut |action| {
            matches!(action, Action::CastExiledDuringResolution { .. })
        }) {
            return true;
        }
        self.finish_resolution_free_casts();
        false
    }

    pub(super) fn finish_committed_card_copy_offer(&mut self) -> bool {
        if self
            .state
            .resolution_free_casts
            .as_ref()
            .is_some_and(|offer| offer.casts_remaining == Some(0))
            && matches!(
                self.resolution_cast_instruction(),
                Some(
                    Instruction::CopyRememberedExileCastFree { .. }
                        | Instruction::CopyRevealedDrawMayCast { .. }
                )
            )
        {
            self.finish_resolution_free_casts();
            return true;
        }
        false
    }

    pub(super) fn offer_first_exiled_nonland_for_discard(&mut self, player: Player) -> bool {
        let Some(object) = self.exile_until_first_nonland(player) else {
            return false;
        };
        self.offer_exact_free_cast(player, object, Zone::Exile, None);
        self.state
            .resolution_free_casts
            .as_mut()
            .or_rollback("suspended cast")
            .discard_instead_of_mana = true;
        true
    }

    pub(super) fn exile_nonland_life_free_cast(&mut self, player: Player) -> bool {
        if let Some(object) = self.exile_until_first_nonland(player) {
            self.state.resolution_free_casts = Some(Box::new(ResolutionFreeCasts {
                additional_origin: None,
                include_owned_viewable_exile: false,
                discard_instead_of_mana: false,
                permanent_type: None,
                permanent_spell_only: false,
                uncast_to_hand: true,
                siege_transformed: false,
                spell_kinds: 0,
                paid: None,
                casts_remaining: Some(1),
                pending_cast: None,
                remaining_mana_value: None,
                alternative_cost: None,
                maximum_mana_value: u64::try_from(
                    self.state.players[player.index()].life_gained_this_turn,
                )
                .ok()
                .and_then(|value| value.checked_add(1)),
                origin: Zone::Exile,
                exile_on_graveyard: false,
                allow_lands: false,
                player,
                remaining: vec![object],
            }));
            self.state.pending = Pending::ResolutionCasts { player };
            return true;
        }
        false
    }
    pub(super) fn exile_top_offer_paid_cast(&mut self, player: Player, library: Player) -> bool {
        let Some(card) = self.top_library_card(library) else {
            return false;
        };
        let event = self.move_object(card, Zone::Exile);
        if !event.moved || event.destination != Zone::Exile {
            return false;
        }
        self.offer_cards_paid_cast(player, Zone::Exile, vec![event.after], Some(1));
        true
    }

    pub(super) fn offer_cards_paid_cast(
        &mut self,
        player: Player,
        origin: Zone,
        remaining: Vec<ObjectRef>,
        casts_remaining: Option<u16>,
    ) {
        self.offer_cards_with_paid_rules(
            player,
            origin,
            remaining,
            casts_remaining,
            ResolutionPaidCast {
                generic_reduction: 0,
                kinds: u8::MAX,
                exile_instants_sorceries: false,
                bottom_on_graveyard: false,
                spend_any_mana: false,
            },
        );
    }

    pub(super) fn offer_cards_with_paid_rules(
        &mut self,
        player: Player,
        origin: Zone,
        remaining: Vec<ObjectRef>,
        casts_remaining: Option<u16>,
        paid: ResolutionPaidCast,
    ) {
        self.state.resolution_free_casts = Some(Box::new(ResolutionFreeCasts {
            additional_origin: None,
            include_owned_viewable_exile: false,
            discard_instead_of_mana: false,
            permanent_type: None,
            permanent_spell_only: false,
            uncast_to_hand: false,
            siege_transformed: false,
            spell_kinds: 0,
            paid: Some(paid),
            casts_remaining,
            pending_cast: None,
            remaining_mana_value: None,
            alternative_cost: None,
            maximum_mana_value: None,
            origin,
            exile_on_graveyard: false,
            allow_lands: false,
            player,
            remaining,
        }));
        self.state.pending = Pending::ResolutionCasts { player };
    }

    pub(super) fn offer_exiled_search_result_free_cast(
        &mut self,
        player: Player,
        maximum: u64,
    ) -> bool {
        let Some(object) = self.exiled_search_result() else {
            return false;
        };
        // The surrounding program moves the exact uncast card after the offer.
        self.offer_exact_free_cast(player, object, Zone::Exile, Some(maximum));
        true
    }

    pub(super) fn offer_discard_result_free_cast(
        &mut self,
        player: Player,
        object: ObjectRef,
    ) -> bool {
        if self.object_ref(object.card) != object {
            return false;
        }
        let origin = self.state.objects[object.card as usize].zone;
        if !matches!(origin, Zone::Graveyard | Zone::Exile | Zone::Command) {
            return false;
        }
        self.offer_exact_free_cast(player, object, origin, None);
        true
    }

    pub(super) fn offer_exact_free_cast(
        &mut self,
        player: Player,
        object: ObjectRef,
        origin: Zone,
        remaining_mana_value: Option<u64>,
    ) {
        self.offer_exact_free_casts(player, vec![object], origin, remaining_mana_value, false);
    }

    pub(super) fn offer_owned_countered_exile(
        &mut self,
        player: Player,
        counter: CounterKind,
        spell_kinds: u8,
    ) {
        let objects = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(index, obj)| {
                let id = index as CardId;
                (obj.owner == player
                    && obj.zone == Zone::Exile
                    && obj.is_card()
                    && self.counter_count(id, counter) > 0)
                    .then(|| self.object_ref(id))
            })
            .collect();
        self.offer_exact_free_casts(player, objects, Zone::Exile, None, false);
        self.state
            .resolution_free_casts
            .as_mut()
            .or_rollback("suspended cast")
            .spell_kinds = spell_kinds;
    }

    pub(super) fn offer_remembered_exile_or_hand(
        &mut self,
        player: Player,
        spell_kinds: u8,
        maximum: u64,
    ) {
        let objects = self
            .state
            .resolving
            .as_ref()
            .or_rollback("active resolution")
            .remembered_objects
            .as_ref()
            .map_or_else(Vec::new, |objects| objects.to_vec());
        self.offer_exact_free_casts(player, objects, Zone::Exile, None, true);
        let offer = self
            .state
            .resolution_free_casts
            .as_mut()
            .or_rollback("suspended cast");
        offer.spell_kinds = spell_kinds;
        // This instruction has an inclusive ceiling. The shared cast offer uses an exclusive bound.
        offer.maximum_mana_value = maximum.checked_add(1);
    }

    pub(super) fn offer_repeated_exact_free_casts(
        &mut self,
        player: Player,
        remaining: Vec<ObjectRef>,
        origin: Zone,
    ) {
        let count = u16::try_from(remaining.len()).capacity("free card-copy cast count exhausted");
        self.offer_bounded_exact_free_casts(player, remaining, origin, count);
    }

    pub(super) fn offer_bounded_exact_free_casts(
        &mut self,
        player: Player,
        remaining: Vec<ObjectRef>,
        origin: Zone,
        count: u16,
    ) {
        assert!(count > 0);
        self.offer_exact_free_casts(player, remaining, origin, None, false);
        self.state
            .resolution_free_casts
            .as_mut()
            .or_rollback("suspended cast")
            .casts_remaining = Some(count);
    }

    pub(super) fn offer_exact_free_casts(
        &mut self,
        player: Player,
        remaining: Vec<ObjectRef>,
        origin: Zone,
        remaining_mana_value: Option<u64>,
        uncast_to_hand: bool,
    ) {
        self.state.resolution_free_casts = Some(Box::new(ResolutionFreeCasts {
            additional_origin: None,
            include_owned_viewable_exile: false,
            discard_instead_of_mana: false,
            permanent_type: None,
            permanent_spell_only: false,
            uncast_to_hand,
            siege_transformed: false,
            spell_kinds: 0,
            paid: None,
            casts_remaining: Some(1),
            pending_cast: None,
            remaining_mana_value,
            alternative_cost: None,
            maximum_mana_value: None,
            origin,
            exile_on_graveyard: false,
            allow_lands: false,
            player,
            remaining,
        }));
        self.state.pending = Pending::ResolutionCasts { player };
    }

    pub(super) fn offer_hand_free_cast(
        &mut self,
        player: Player,
        maximum: u128,
        permanent_type: Option<PermanentType>,
        permanent_spell_only: bool,
    ) {
        let remaining = self.resolution_owned_cards(player, |zone| zone == Zone::Hand);
        // An empty choice still uses the same public resolution step.
        self.state.resolution_free_casts = Some(Box::new(ResolutionFreeCasts {
            additional_origin: None,
            include_owned_viewable_exile: false,
            discard_instead_of_mana: false,
            permanent_type,
            permanent_spell_only,
            uncast_to_hand: false,
            siege_transformed: false,
            spell_kinds: 0,
            paid: None,
            casts_remaining: Some(1),
            pending_cast: None,
            remaining_mana_value: u64::try_from(maximum).ok(),
            alternative_cost: None,
            maximum_mana_value: None,
            origin: Zone::Hand,
            exile_on_graveyard: false,
            allow_lands: false,
            player,
            remaining,
        }));
        self.state.pending = Pending::ResolutionCasts { player };
    }

    fn resolution_owned_cards(
        &self,
        player: Player,
        includes: impl Fn(Zone) -> bool,
    ) -> Vec<ObjectRef> {
        self.state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, object)| {
                object.owner == player && object.is_card() && includes(object.zone)
            })
            .map(|(id, object)| (self.object_ref(id as CardId), object.zone))
            .filter(|&(reference, zone)| {
                zone != Zone::Exile || self.can_view_hideaway(player, reference)
            })
            .map(|(reference, _)| reference)
            .collect()
    }

    pub(super) fn offer_owned_hand_graveyard_exile_free(&mut self, player: Player) {
        self.offer_exact_free_casts(player, Vec::new(), Zone::Hand, None, false);
        let offer = self
            .state
            .resolution_free_casts
            .as_mut()
            .or_rollback("suspended cast");
        offer.additional_origin = Some(Zone::Graveyard);
        offer.include_owned_viewable_exile = true;
    }

    pub(super) fn offer_hand_or_graveyard_free_casts(
        &mut self,
        player: Player,
        spell_kinds: u8,
        maximum_casts: u16,
        total_mana_value: u64,
        exile_on_graveyard: bool,
    ) {
        self.offer_exact_free_casts(
            player,
            Vec::new(),
            Zone::Hand,
            Some(total_mana_value),
            false,
        );
        let offer = self
            .state
            .resolution_free_casts
            .as_mut()
            .or_rollback("suspended cast");
        offer.additional_origin = Some(Zone::Graveyard);
        offer.spell_kinds = spell_kinds;
        offer.casts_remaining = Some(maximum_casts);
        offer.exile_on_graveyard = exile_on_graveyard;
    }

    pub(super) fn offer_any_number_from_hand_free(&mut self, player: Player) {
        self.offer_exact_free_casts(player, Vec::new(), Zone::Hand, None, false);
        self.state
            .resolution_free_casts
            .as_mut()
            .or_rollback("suspended cast")
            .casts_remaining = None;
    }

    pub(super) fn opponent_face_up_exiles(&self, player: Player) -> Vec<ObjectRef> {
        self.resolution_owned_cards(player.other(), |zone| zone == Zone::Exile)
            .into_iter()
            .filter(|&r| !self.exiled_face_down(r))
            .collect()
    }

    pub(super) fn resolution_cast_candidates<'a>(
        &self,
        offer: &'a ResolutionFreeCasts,
    ) -> std::borrow::Cow<'a, [ObjectRef]> {
        if matches!(
            self.resolution_cast_instruction(),
            Some(Instruction::CastOpponentFaceUpExileFree(_))
        ) {
            // Paying one spell's additional costs can change the set of exiled cards.
            std::borrow::Cow::Owned(self.opponent_face_up_exiles(offer.player))
        } else if offer.origin == Zone::Hand
            && (offer.additional_origin.is_some()
                || self.resolution_cast_instruction()
                    == Some(Instruction::CastAnyNumberFromHandFree))
        {
            // Additional costs and mana abilities may change either zone between spells.
            std::borrow::Cow::Owned(
                self.resolution_owned_cards(offer.player, |zone| offer.includes_origin(zone)),
            )
        } else {
            std::borrow::Cow::Borrowed(legality_work::rows(&offer.remaining))
        }
    }

    pub(super) fn offer_hand_free_cast_sharing_type(&mut self, item: &SpellView) -> bool {
        self.state.active_resolution_mut().moved_count = Some(0);
        let Some(event) = item.cast_event.as_deref() else {
            return false;
        };
        self.offer_hand_free_cast(item.controller, u128::MAX, None, false);
        self.state
            .resolution_free_casts
            .as_mut()
            .or_rollback("suspended cast")
            .maximum_mana_value = Some(event.mana_value);
        true
    }

    /// Apply any copiable type exceptions to the chosen face without looking up
    /// the card's current zone or substituting the physical front face.
    pub(super) fn spell_face_kinds(&self, object: ObjectRef, face: Card) -> u16 {
        self.copy_recipe(object).map_or_else(
            || face.kind_mask(),
            |mut recipe| {
                recipe.definition = face;
                recipe.kinds()
            },
        )
    }

    /// Use the chosen face and any copiable supertype override, independently of origin.
    pub(super) fn spell_face_legendary(&self, object: ObjectRef, face: Card) -> bool {
        self.copy_recipe(object)
            .and_then(|recipe| recipe.overrides)
            .and_then(|overrides| overrides.legendary)
            .unwrap_or_else(|| face.is_legendary())
    }

    pub(super) fn spell_face_kinds_for(
        &self,
        caster: Player,
        object: ObjectRef,
        face: Card,
    ) -> u16 {
        characteristic_layers::add_nonland_permanent_artifact(
            self,
            caster,
            self.spell_face_kinds(object, face),
        )
    }

    /// Paid and free casts share the chosen face and current spell grants.
    pub(super) fn proposed_spell_matches(
        &self,
        actor: Player,
        object: ObjectRef,
        definition: Card,
        filter: CastFilter,
    ) -> bool {
        filter.matches_characteristics_with_legendary(
            definition,
            definition.fixed_mana_value(),
            self.spell_face_kinds_for(actor, object, definition),
            |subtype| self.proposed_spell_has_subtype(actor, object, definition, subtype),
            |wanted| {
                if definition.keywords().intersects(wanted) {
                    return true;
                }
                let types =
                    subtypes::spell_subtypes(self, actor, definition, GrantedSubtypes::default());
                self.characteristic_query()
                    .proposed_spell_keywords(actor, definition, types)
                    .intersects(wanted)
            },
            || self.spell_face_legendary(object, definition),
        )
    }

    /// Size of the chosen spell, including any characteristic-defining ability.
    pub(super) fn proposed_creature_stats(
        &self,
        actor: Player,
        card: CardId,
        definition: Card,
    ) -> Stats {
        if definition.dynamic_stats().is_none()
            && let Effect::Creature(power, toughness) = definition.effect()
        {
            return Stats {
                power: i128::from(power),
                toughness: i128::from(toughness),
            };
        }
        let world = self
            .cast_departure(self.object_ref(card), actor)
            .or_rollback("proposed spell in a library or graveyard")
            .with_definition(definition);
        characteristic_query::CharacteristicQuery::in_world(&world).base_stats(card)
    }

    pub(super) fn offer_paid_graveyard_cast(
        &mut self,
        item: &SpellView,
        kinds: u8,
        exile_instants_sorceries: bool,
    ) {
        // Keep all exact cards: legality depends on the chosen face, not the
        // physical front. Ineligible cards produce no legal cast action.
        let remaining = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.owner == item.controller && o.zone == Zone::Graveyard && o.is_card())
            .map(|(id, _)| self.object_ref(id as CardId))
            .collect();
        self.state.resolution_free_casts = Some(Box::new(ResolutionFreeCasts {
            additional_origin: None,
            include_owned_viewable_exile: false,
            discard_instead_of_mana: false,
            permanent_type: None,
            permanent_spell_only: false,
            uncast_to_hand: false,
            siege_transformed: false,
            spell_kinds: 0,
            paid: Some(ResolutionPaidCast {
                generic_reduction: 0,
                kinds,
                exile_instants_sorceries,
                bottom_on_graveyard: false,
                spend_any_mana: false,
            }),
            casts_remaining: Some(1),
            pending_cast: None,
            remaining_mana_value: None,
            alternative_cost: None,
            maximum_mana_value: None,
            origin: Zone::Graveyard,
            exile_on_graveyard: false,
            allow_lands: false,
            player: item.controller,
            remaining,
        }));
        self.state.pending = Pending::ResolutionCasts {
            player: item.controller,
        };
    }
    pub(super) fn offer_graveyard_free_cast_then_exile(
        &mut self,
        player: Player,
        owners: impl IntoIterator<Item = Player>,
        spell_kinds: u8,
        maximum_mana_value: Option<u64>,
    ) -> bool {
        let owner_mask = owners
            .into_iter()
            .fold(0u8, |mask, owner| mask | (1 << owner.index()));
        let remaining: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, object)| {
                owner_mask & (1 << object.owner.index()) != 0
                    && object.zone == Zone::Graveyard
                    && object.is_card()
            })
            .map(|(id, _)| self.object_ref(id as CardId))
            .collect();
        if remaining.is_empty() {
            return false;
        }
        // This instruction allows one cast. The existing inclusive budget
        // imposes the per-face mana-value ceiling on that one cast.
        self.offer_exact_free_casts(
            player,
            remaining,
            Zone::Graveyard,
            maximum_mana_value,
            false,
        );
        let offer = self
            .state
            .resolution_free_casts
            .as_mut()
            .or_rollback("suspended cast");
        offer.spell_kinds = spell_kinds;
        offer.exile_on_graveyard = true;
        true
    }

    pub(super) fn offer_targeted_graveyard_cast(
        &mut self,
        item: &SpellView,
        paid: Option<ResolutionPaidCast>,
        exile_on_graveyard: bool,
        remember: bool,
    ) -> bool {
        let mut seen = linear::IdSet::default();
        let remaining: Vec<_> = item
            .targets
            .iter()
            .filter_map(|bound| {
                bound.object.filter(|object| {
                    self.same_target_object(*bound)
                        && self.state.objects[object.card as usize].zone == Zone::Graveyard
                        && self.state.objects[object.card as usize].is_card()
                        && seen.insert(linear::identity(Some(*object)))
                })
            })
            .collect();
        if remaining.is_empty() {
            return false;
        }
        self.state.resolution_free_casts = Some(Box::new(ResolutionFreeCasts {
            additional_origin: None,
            include_owned_viewable_exile: false,
            discard_instead_of_mana: false,
            permanent_type: None,
            permanent_spell_only: false,
            uncast_to_hand: false,
            siege_transformed: false,
            spell_kinds: 0,
            paid,
            casts_remaining: if remember {
                Some(u16::try_from(remaining.len()).capacity("resolution cast quota"))
            } else {
                paid.map(|_| 1)
            },
            pending_cast: None,
            remaining_mana_value: None,
            alternative_cost: None,
            maximum_mana_value: None,
            origin: Zone::Graveyard,
            exile_on_graveyard,
            allow_lands: false,
            player: item.controller,
            remaining,
        }));
        self.state.pending = Pending::ResolutionCasts {
            player: item.controller,
        };
        true
    }
    pub(super) fn exile_each_top_cast_free(&mut self, player: Player) {
        let cards: Vec<_> = [self.state.active, self.state.active.other()]
            .into_iter()
            .filter_map(|p| self.top_library_card(p))
            .collect();
        let events = self.move_objects_raw(&cards, Zone::Exile);
        let remaining = events
            .iter()
            .filter(|event| event.moved && event.destination == Zone::Exile)
            .map(|event| event.after)
            .collect();
        self.finish_zone_events(&events, &[]);
        self.state.resolution_free_casts = Some(Box::new(ResolutionFreeCasts {
            additional_origin: None,
            include_owned_viewable_exile: false,
            discard_instead_of_mana: false,
            permanent_type: None,
            permanent_spell_only: false,
            uncast_to_hand: false,
            siege_transformed: false,
            spell_kinds: 0,
            paid: None,
            casts_remaining: None,
            pending_cast: None,
            remaining_mana_value: None,
            alternative_cost: None,
            maximum_mana_value: None,
            origin: Zone::Exile,
            exile_on_graveyard: false,
            player,
            remaining,
            allow_lands: false,
        }));
        self.state.pending = Pending::ResolutionCasts { player };
    }
    pub(super) fn resolution_offer_spends_any_mana(&self, actor: Player, card: CardId) -> bool {
        self.state
            .resolution_free_casts
            .as_ref()
            .is_some_and(|offer| {
                offer.player == actor
                    && offer.paid.is_some_and(|paid| paid.spend_any_mana)
                    && self.state.objects[card as usize].zone == offer.origin
                    && ability_evaluation::resolution_offers(self, self.object_ref(card))
            })
    }
    pub(super) fn paid_resolution_reduction(&self, actor: Player, card: CardId) -> u64 {
        let Some(offer) = &self.state.resolution_free_casts else {
            return 0;
        };
        let Some(paid) = offer.paid else { return 0 };
        if paid.generic_reduction == 0 || offer.player != actor {
            return 0;
        }
        let object = self.object_ref(card);
        let zone = self.state.objects[card as usize].zone;
        let eligible =
            offer.includes_origin(zone) && ability_evaluation::resolution_offers(self, object);
        let casting = zone == Zone::Stack
            && offer
                .pending_cast
                .is_some_and(|(_, pending)| pending == object);
        if eligible || casting {
            u64::from(paid.generic_reduction)
        } else {
            0
        }
    }

    pub(super) fn linked_paid_resolution_terms(
        &self,
        actor: Player,
        card: CardId,
    ) -> Option<ResolutionPaidCast> {
        let offer = self.state.resolution_free_casts.as_ref()?;
        if offer.player != actor
            || !matches!(
                self.resolution_cast_instruction(),
                Some(Instruction::CastOneOwnedLinkedPaid(_))
            )
        {
            return None;
        }
        let offered = self.state.objects[card as usize].zone == offer.origin
            && ability_evaluation::resolution_offers(self, self.object_ref(card));
        let announcing = self.state.announcing.as_ref().is_some_and(|announcement| {
            offer
                .pending_cast
                .is_some_and(|(id, _)| id == announcement.item.id)
                && announcement
                    .item
                    .source
                    .is_some_and(|source| source.id == card)
        });
        if offered || announcing {
            offer.paid
        } else {
            None
        }
    }

    pub(super) fn visit_resolution_casts(
        &self,
        player: Player,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        if emit(Action::FinishResolutionCasts) {
            return true;
        }
        let casting_prohibited = self.casting_prohibited_for(player);
        let Some(free) = &self.state.resolution_free_casts else {
            return false;
        };
        // The cumulative budget models casting without paying mana costs.
        // Paid and alternative-cost offers can choose nonzero X and need a
        // separate announced-value legality check before they can use it.
        if free.casts_remaining == Some(0)
            || (free.remaining_mana_value.is_some()
                && (free.paid.is_some() || free.alternative_cost.is_some()))
        {
            return false;
        }
        let instruction = self.resolution_cast_instruction();
        // The offer may outlive several completed casts. Re-evaluate a live
        // characteristic ceiling before each choice, after their additional costs.
        let live_mana_value_limit = match instruction {
            Some(Instruction::CastRememberedExileFreeUpTo(value)) => self
                .state
                .resolving
                .as_ref()
                .and_then(|resolution| resolution.item.source)
                .map(|source| {
                    u64::try_from(self.stat_value(value, source.object, player).max(0))
                        .unwrap_or(u64::MAX)
                }),
            _ => None,
        };
        let exact_hand_mana_value = matches!(
            instruction,
            Some(Instruction::CastHandPermanentFreeAtManaValue(_))
        );
        let qualify_hand_split_card = matches!(
            instruction,
            Some(Instruction::CastHandFreeUpToCardManaValue(_))
        );
        let exact_paid_resolution_offer =
            matches!(instruction, Some(Instruction::CastOneOwnedLinkedPaid(_)));
        let matching_types = if instruction == Some(Instruction::CastHandFreeSharingCastType) {
            let Some(event) = self
                .state
                .resolving
                .as_ref()
                .and_then(|resolution| resolution.item.cast_event.as_deref())
            else {
                return false;
            };
            Some(event.kinds)
        } else {
            None
        };
        let filter = match instruction {
            Some(
                Instruction::CastFilteredHandFree(filter)
                | Instruction::CastOwnedHandGraveyardExileFree(filter)
                | Instruction::CastOneOwnedLinkedPaid(filter),
            ) => filter,
            _ => CastFilter::Any,
        };
        let qualifies = |object, card: Card, kinds| {
            filter.matches_characteristics_with_legendary(
                card,
                card.fixed_mana_value(),
                kinds,
                |subtype| self.proposed_spell_has_subtype(player, object, card, subtype),
                |wanted| card.keywords().intersects(wanted),
                || self.spell_face_legendary(object, card),
            )
        };
        let paid_graveyard = free.paid.is_some() && free.origin == Zone::Graveyard;
        let cast_alternatives = if !casting_prohibited
            && free.paid.is_some()
            && free.alternative_cost.is_none()
            && !free.discard_instead_of_mana
        {
            self.source_cast_alternatives(player)
        } else {
            Vec::new()
        };
        let exile_zero = if !casting_prohibited
            && free.paid.is_some()
            && free.origin == Zone::Exile
            && free.alternative_cost.is_none()
            && !free.discard_instead_of_mana
            && !self.nonhand_cast_prohibited(player)
        {
            self.exile_zero_providers(player)
        } else {
            Vec::new()
        };
        let mut hand_play_prohibited = None;
        for &object in self.resolution_cast_candidates(free).iter() {
            let origin = self.state.objects[object.card as usize].zone;
            if self.object_ref(object.card) != object
                || (origin == Zone::Hand
                    && *hand_play_prohibited.get_or_insert_with(|| self.hand_play_prohibited(player)))
                || (!free.includes_origin(origin)
                    // CR 707.12: copies of the exact targets can occupy different public
                    // zones after replacements. The candidate list freezes their incarnations.
                    && !(instruction == Some(Instruction::ExileTargetsCopyCastFree)
                        && matches!(origin, Zone::Graveyard | Zone::Command)))
                // CR 406.3b applies when the resulting spell must have specified qualities.
                || (origin == Zone::Exile && free.spell_kinds != 0
                    && !self.can_view_hideaway(player, object))
            {
                continue;
            }
            let physical = self.state.objects[object.card as usize].card;
            // Split cards, including Rooms, have both halves' mana values in hand.
            // Once the card qualifies, use the ordinary rules for choosing a cast face.
            if qualify_hand_split_card
                && (physical.split_faces().is_some() || physical.room().is_some())
                && free
                    .remaining_mana_value
                    .is_some_and(|limit| physical.fixed_mana_value() > limit)
            {
                continue;
            }
            if free.allow_lands
                && (origin != Zone::Graveyard || !graveyard_land_plays_prohibited(self, player))
                && !ability_world::CharacteristicWorld::direct_entry_prohibited(self, object.card)
                && self.state.active == player
                && (!self.state.land_played
                    || self
                        .continuous_land_plays(player)
                        .checked_add(self.state.players[player.index()].extra_land_plays_granted)
                        .capacity("land allowance exhausted")
                        > self.state.continuous_land_plays_used)
            {
                if physical.is_land() && emit(Action::PlayLand { card: object.card }) {
                    return true;
                }
                if !physical.transforming_double_face()
                    && CastFace::choices(physical).any(|face| face == CastFace::Back)
                    && CastFace::Back
                        .definition(physical)
                        .is_some_and(|card| card.is_land())
                    && emit(Action::PlayResolutionLandBack { object })
                {
                    return true;
                }
            }
            if casting_prohibited || (origin != Zone::Hand && self.nonhand_cast_prohibited(player))
            {
                continue;
            }
            // A paid permission permits a card's alternative disguise cost.
            // Disguise is a creature spell with mana value zero regardless of
            // the printed face; free-cast permissions cannot pay this cost.
            if free
                .paid
                .is_some_and(|paid| paid.kinds == u8::MAX || paid.kinds & 1 != 0)
                && (free.spell_kinds == 0 || free.spell_kinds & 1 != 0)
                && !free.siege_transformed
                && free.maximum_mana_value.is_none_or(|maximum| maximum > 0)
                && (filter == CastFilter::Any || {
                    let face = match Card::from_name("@face-down/disguise") {
                        Some(value) => value,
                        None => return false,
                    };
                    qualifies(
                        object,
                        face,
                        self.spell_face_kinds_for(player, object, face),
                    )
                })
                && self.disguise_mana_fundable(player, object.card)
                && emit(Action::AnnounceDisguise { card: object.card })
            {
                return true;
            }
            let granted_harmonize = paid_graveyard
                && self.has_graveyard_cast(player, object.card, GraveyardCastKind::Harmonize);
            for face in CastFace::choices(self.state.objects[object.card as usize].card) {
                if free.siege_transformed && face != CastFace::Back {
                    continue;
                }
                let physical = self.state.objects[object.card as usize].card;
                let definition = face.definition(physical);
                let eligible = definition.is_some_and(|card| {
                    let kinds = self.spell_face_kinds_for(player, object, card);
                    !card.is_land()
                        && matching_types.is_none_or(|shared| kinds & shared != 0)
                        && (filter == CastFilter::Any || qualifies(object, card, kinds))
                        && (free.spell_kinds == 0 || kinds & u16::from(free.spell_kinds) != 0)
                        && (!free.permanent_spell_only || CastFilter::Permanent.matches(card))
                        && free
                            .permanent_type
                            .is_none_or(|kind| kinds & kind.mask() != 0)
                        && free.paid.is_none_or(|paid| {
                            paid.kinds == u8::MAX || kinds & u16::from(paid.kinds) != 0
                        })
                        && free
                            .maximum_mana_value
                            .is_none_or(|maximum| card.fixed_mana_value() < maximum)
                        && live_mana_value_limit
                            .is_none_or(|maximum| card.fixed_mana_value() <= maximum)
                        && if exact_hand_mana_value {
                            free.remaining_mana_value == Some(card.fixed_mana_value())
                        } else {
                            free.remaining_mana_value
                                .is_none_or(|left| card.fixed_mana_value() <= left)
                        }
                });
                if !eligible {
                    continue;
                }
                if self.visit_exile_zero_face(
                    player,
                    object,
                    face,
                    true,
                    ExileZeroOrigin::PaidResolution,
                    &exile_zero,
                    emit,
                ) {
                    return true;
                }
                if (free.paid.is_none()
                    || definition.is_some_and(|card| !card.info().mana_cost.is_empty()))
                    && self.permitted_cast_with_alternative(
                        player,
                        object.card,
                        if free.paid.is_some() {
                            CastMethod::Normal
                        } else if free.alternative_cost.is_some() {
                            self.resolution_cast_alternative_method()
                        } else {
                            CastMethod::Free
                        },
                        face,
                        true,
                        false,
                        None,
                        None,
                        None,
                        false,
                        cast_permissions::OriginAlternative {
                            origin_discard: free.discard_instead_of_mana,
                            exact_paid_resolution_offer,
                            ..Default::default()
                        },
                    )
                    && emit(
                        if (origin == Zone::Library && self.public_library_cast_offer())
                            || (origin == Zone::Hand && self.public_draw_copy_cast_offer())
                        {
                            Action::CastRevealedDuringResolution { object, face }
                        } else if origin == Zone::Hand
                            || (origin == Zone::Library && free.uncast_to_hand)
                        {
                            Action::CastFreeDuringResolution { object, face }
                        } else {
                            Action::CastExiledDuringResolution { object, face }
                        },
                    )
                {
                    return true;
                }
                if free.paid.is_some()
                    && self.visit_paid_cast_alternative_face(
                        player,
                        object.card,
                        face,
                        true,
                        PaidCastOrigin::PaidResolution,
                        &cast_alternatives,
                        emit,
                    )
                {
                    return true;
                }
                if paid_graveyard
                    && self.visit_resolution_mayhem_face(player, object.card, face, &mut *emit)
                {
                    return true;
                }
                if paid_graveyard
                    && face == CastFace::Normal
                    && self.self_flashback_available(player, object.card)
                    && self.permitted_cast_available(
                        player,
                        object.card,
                        CastMethod::Flashback,
                        face,
                        true,
                        false,
                    )
                    && emit(Action::AnnounceFlashback { card: object.card })
                {
                    return true;
                }
                if paid_graveyard
                    && self.visit_granted_flashback_face(
                        player,
                        object.card,
                        face,
                        true,
                        false,
                        emit,
                    )
                {
                    return true;
                }
                if paid_graveyard
                    && face == CastFace::Normal
                    && physical.harmonize_cost().is_some()
                    && self.state.objects[object.card as usize].owner == player
                    && self.permitted_cast_available(
                        player,
                        object.card,
                        CastMethod::Harmonize,
                        face,
                        true,
                        false,
                    )
                    && emit(Action::AnnounceHarmonize { card: object.card })
                {
                    return true;
                }
                if granted_harmonize
                    && self.permitted_cast_available(
                        player,
                        object.card,
                        CastMethod::GrantedHarmonize,
                        face,
                        true,
                        false,
                    )
                    && emit(Action::AnnounceGrantedHarmonize {
                        card: object.card,
                        face,
                    })
                {
                    return true;
                }
                if free.paid.is_some()
                    && definition.is_some_and(|definition| {
                        self.filtered_free_cast_available(player, definition)
                            || self.turn_free_creature_available(player, definition)
                    })
                    && self.permitted_cast_available(
                        player,
                        object.card,
                        CastMethod::Free,
                        face,
                        true,
                        false,
                    )
                    && emit(Action::CastFreeDuringResolution { object, face })
                {
                    return true;
                }
            }
        }
        false
    }
    pub(super) fn cast_during_resolution_with_cost(
        &mut self,
        player: Player,
        object: ObjectRef,
        face: CastFace,
        method_override: Option<CastMethod>,
    ) {
        self.cast_during_resolution_configured(
            player,
            object,
            face,
            method_override,
            None,
            |_, _| {},
        );
    }

    pub(super) fn configure_paid_resolution_offer(&self, item: &mut SpellView) {
        let offer = self
            .state
            .resolution_free_casts
            .as_ref()
            .or_rollback("resolution cast offer");
        let paid = offer.paid.or_rollback("paid resolution cast offer");
        let cast = item.cast.as_mut().or_rollback("spell cast details");
        cast.spend_any_mana = paid.spend_any_mana;
        cast.exile_on_graveyard = offer.exile_on_graveyard
            || (paid.exile_instants_sorceries
                && item.source.or_rollback("object source").card.kind_mask() & 12 != 0);
        cast.stash_origin = false;
    }

    pub(super) fn isolate_linked_paid_resolution_cast(&mut self, item: &mut SpellView) {
        if matches!(
            self.resolution_cast_instruction(),
            Some(Instruction::CastOneOwnedLinkedPaid(_))
        ) {
            self.configure_paid_resolution_offer(item);
            if let Some(links) = &mut self.state.linked_choices {
                links
                    .play_approvals
                    .retain(|approval| approval.0 != item.id);
            }
        }
    }

    pub(super) fn cast_during_resolution_configured(
        &mut self,
        player: Player,
        object: ObjectRef,
        face: CastFace,
        method_override: Option<CastMethod>,
        alternative: Option<PaidCastAlternative>,
        configure: impl FnOnce(&mut Self, &mut SpellView),
    ) {
        let offer = self
            .state
            .resolution_free_casts
            .as_ref()
            .or_rollback("suspended cast");
        let paid = offer.paid;
        let discard_instead_of_mana = offer.discard_instead_of_mana;
        let alternative_cost = self
            .state
            .resolution_free_casts
            .as_ref()
            .or_rollback("suspended cast")
            .alternative_cost;
        let exile_on_graveyard = self
            .state
            .resolution_free_casts
            .as_ref()
            .or_rollback("suspended cast")
            .exile_on_graveyard;
        self.state
            .resolution_free_casts
            .as_mut()
            .or_rollback("suspended cast")
            .remaining
            .retain(|&r| r != object);
        self.reveal_hideaway_object(object);
        let mut item = self.cast_item(player, object.card, [0; 6]);
        if let Some(free) = self.state.resolution_free_casts.as_mut()
            && (free.casts_remaining.is_some() || free.remaining_mana_value.is_some())
        {
            free.pending_cast = Some((item.id, item.source.or_rollback("casting source").object));
        }
        self.set_cast_face(&mut item, face);
        let method = method_override.unwrap_or_else(|| {
            if paid.is_some() {
                CastMethod::Normal
            } else if alternative_cost.is_some() {
                self.resolution_cast_alternative_method()
            } else {
                CastMethod::Free
            }
        });
        let cast = item.cast.as_mut().or_rollback("cast record");
        cast.method = method;
        cast.spend_any_mana |= paid.is_some_and(|paid| paid.spend_any_mana);
        if method.is_harmonize() {
            self.configure_harmonize_cast(&mut item, method);
        }
        item.cast
            .as_mut()
            .or_rollback("cast record")
            .exile_on_graveyard = exile_on_graveyard
            || paid.is_some_and(|p| {
                p.exile_instants_sorceries
                    && item
                        .source
                        .or_rollback("cast spell has source")
                        .card
                        .kind_mask()
                        & (4 | 8)
                        != 0
            });
        if matches!(
            method,
            CastMethod::Free
                | CastMethod::Miracle
                | CastMethod::ResolutionAlternative
                | CastMethod::Madness
                | CastMethod::Flashback
                | CastMethod::GrantedZeroFlashback
                | CastMethod::GrantedFixedFlashback(_)
                | CastMethod::Mayhem
        ) && item
            .source
            .or_rollback("cast spell has source")
            .card
            .x_symbols()
            > 0
            && !(method == CastMethod::Flashback
                && item
                    .source
                    .or_rollback("object source")
                    .card
                    .flashback_uses_counter_x())
        {
            item.x = Some(0);
        }
        if method.is_flashback() {
            self.state.objects[object.card as usize].flashback = true;
        }
        self.isolate_linked_paid_resolution_cast(&mut item);
        self.remember_suspend_cast(object, item.id);
        configure(self, &mut item);
        if let Some(choice) = alternative {
            if method == CastMethod::WebSlinging {
                Self::configure_web_slinging(&mut item);
            }
            self.open_payment_announcement_configured(
                item,
                Counters::default(),
                None,
                None,
                |announcement| choice.configure_announcement(announcement),
            );
        } else {
            self.open_payment_announcement_configured(
                item,
                Counters::default(),
                None,
                None,
                |announcement| {
                    if discard_instead_of_mana {
                        announcement.add_origin_discard_cost();
                    }
                },
            );
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn forget_graveyard_type_source(&mut self, source: ObjectRef) {
        if !self
            .state
            .graveyard_type_uses
            .as_ref()
            .is_some_and(|rows| rows.iter().any(|row| row.source == source))
        {
            return;
        }
        let rows = self
            .state
            .graveyard_type_uses
            .as_mut()
            .or_rollback("graveyard type uses");
        rows.retain(|row| row.source != source);
        if rows.is_empty() {
            self.state.graveyard_type_uses = None;
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn consume_resolution_cast_quota(&mut self, player: Player, stack: Option<usize>) {
        let Some(item) = stack.map(|i| &self.state.stack[i]) else {
            return;
        };
        let (id, value) = (item.id, item.mana_value());
        if let Some(free) = self.state.resolution_free_casts.as_mut()
            && free.player == player
            && free.pending_cast.is_some_and(|(pending, _)| pending == id)
        {
            if let Some(left) = &mut free.casts_remaining {
                *left = left.checked_sub(1).or_rollback("a legal quota cast");
            }
            if let Some(left) = &mut free.remaining_mana_value {
                *left = left.checked_sub(value).or_rollback("a legal budget cast");
            }
            free.pending_cast = None;
            match self.resolution_cast_instruction() {
                Some(Instruction::LookLibraryTopMayCastFreeOncePerTurn) => {
                    let item = self.state.active_resolution().item.clone();
                    self.record_optional_ability_use(&item);
                }
                Some(Instruction::CastTargetedGraveyardFreeRemembering) => {
                    self.state
                        .active_resolution_mut()
                        .remembered_resolution_casts
                        .get_or_insert_default()
                        .push(id);
                }
                _ => {}
            }
        }
    }
    pub(super) fn exile_damage_event_library_cast_free(&mut self, item: &SpellView) -> bool {
        let Some(damage) = item.damage_event else {
            return false;
        };
        // The maximum is exclusive. At or above u64::MAX every represented
        // mana value qualifies, so leave the offer uncapped.
        let maximum_mana_value = u64::try_from(damage.amount)
            .ok()
            .and_then(|value| value.checked_add(1));
        self.exile_top_offer_free_cast(
            item.controller,
            damage.player,
            damage.amount,
            maximum_mana_value,
            0,
        )
    }

    pub(super) fn exile_top_offer_free_cast(
        &mut self,
        player: Player,
        library: Player,
        amount: u128,
        maximum_mana_value: Option<u64>,
        spell_kinds: u8,
    ) -> bool {
        let ids = exile::top_library_cards(self, library, amount);
        let events = self.move_objects_raw(&ids, Zone::Exile);
        let remaining: Vec<_> = events
            .iter()
            .filter(|event| event.moved && event.destination == Zone::Exile)
            .map(|event| event.after)
            .collect();
        self.finish_zone_events(&events, &[]);
        if remaining.is_empty() {
            return false;
        }
        self.state.resolution_free_casts = Some(Box::new(ResolutionFreeCasts {
            additional_origin: None,
            include_owned_viewable_exile: false,
            discard_instead_of_mana: false,
            permanent_type: None,
            permanent_spell_only: false,
            uncast_to_hand: false,
            siege_transformed: false,
            spell_kinds,
            paid: None,
            casts_remaining: None,
            pending_cast: None,
            remaining_mana_value: None,
            alternative_cost: None,
            maximum_mana_value,
            origin: Zone::Exile,
            exile_on_graveyard: false,
            allow_lands: false,
            player,
            remaining,
        }));
        self.state.pending = Pending::ResolutionCasts { player };
        true
    }
    pub(super) fn exile_target_top_cast_free(
        &mut self,
        item: &SpellView,
        amount: u16,
        maximum_casts: u16,
    ) -> bool {
        let target = item
            .targets
            .iter()
            .filter(|b| {
                self.target_spec(item)
                    .group(b.group)
                    .is_some_and(|spec| self.item_target_matches(item, spec.rule, b.target))
            })
            .find_map(|b| {
                if let Target::Player(p) = b.target {
                    Some(p)
                } else {
                    None
                }
            });
        let Some(owner) = target else {
            return false;
        };
        let ids = exile::top_library_cards(self, owner, u128::from(amount));
        let events = self.move_objects_raw(&ids, Zone::Exile);
        let remaining = events
            .iter()
            .filter(|e| e.moved && e.destination == Zone::Exile)
            .map(|e| e.after)
            .collect();
        self.finish_zone_events(&events, &[]);
        self.state.resolution_free_casts = Some(Box::new(ResolutionFreeCasts {
            additional_origin: None,
            include_owned_viewable_exile: false,
            discard_instead_of_mana: false,
            permanent_type: None,
            permanent_spell_only: false,
            uncast_to_hand: false,
            siege_transformed: false,
            spell_kinds: 0,
            paid: None,
            casts_remaining: Some(maximum_casts),
            pending_cast: None,
            remaining_mana_value: None,
            alternative_cost: None,
            maximum_mana_value: None,
            origin: Zone::Exile,
            exile_on_graveyard: false,
            allow_lands: false,
            player: item.controller,
            remaining,
        }));
        self.state.pending = Pending::ResolutionCasts {
            player: item.controller,
        };
        true
    }
}
