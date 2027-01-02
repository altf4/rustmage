//! Activated-ability instances read while their layer-six effect is applied.
use super::ability_order::{
    GrantedAbilityKey, GrantedAbilityKind, LayerSixAction, LayerSixEffect, LayerSixObject,
    ManaGrantOrigin,
};
use super::ability_world::CharacteristicWorld;
use super::*;
use crate::cards::StaticAbilityFragment;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum DonorAbility {
    Merged(usize),
    CopyException(u16),
    Printed(Option<u64>),
    Retained(Option<u64>),
    Granted {
        source: ObjectRef,
        timestamp: u64,
        fragment: Option<(u16, u16)>,
    },
    SelfGranted(u64),
    Borrowed {
        slot: u64,
        link_cohort: u64,
    },
    Inherited {
        slot: u64,
        link_cohort: u64,
    },
    Mana {
        source: ObjectRef,
        origin: ManaGrantOrigin,
    },
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Acquisition {
    borrower_origin: Option<u64>,
    line: u16,
    spend_any_color: bool,
    donor: ObjectRef,
    ability: DonorAbility,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Acquisition {
    // These instances are part of the permanent's copiable text before layer six.
    // A different permanent inheriting one of them gains an independent ability.
    pub(super) fn is_copiable(self) -> bool {
        matches!(
            self.ability,
            DonorAbility::Merged(_) | DonorAbility::CopyException(_)
        )
    }

    pub(super) fn slot_identity(self) -> Self {
        let ability = match self.ability {
            DonorAbility::Borrowed { slot, .. } => DonorAbility::Borrowed {
                slot,
                link_cohort: 0,
            },
            DonorAbility::Inherited { slot, .. } => DonorAbility::Inherited {
                slot,
                link_cohort: 0,
            },
            unchanged => unchanged,
        };
        Self { ability, ..self }
    }

    pub(super) fn shares_link_cohort(self, other: Self) -> bool {
        self.borrower_origin == other.borrower_origin
            && self.line == other.line
            && self.donor == other.donor
            && match (self.ability, other.ability) {
                (
                    DonorAbility::Borrowed {
                        link_cohort: left, ..
                    },
                    DonorAbility::Borrowed {
                        link_cohort: right, ..
                    },
                )
                | (
                    DonorAbility::Inherited {
                        link_cohort: left, ..
                    },
                    DonorAbility::Inherited {
                        link_cohort: right, ..
                    },
                ) => left == right,
                (
                    DonorAbility::Granted {
                        source: left,
                        timestamp: left_time,
                        fragment: left_fragment,
                    },
                    DonorAbility::Granted {
                        source: right,
                        timestamp: right_time,
                        fragment: right_fragment,
                    },
                ) => {
                    left == right
                        && left_time == right_time
                        && left_fragment.map(|(line, _)| line)
                            == right_fragment.map(|(line, _)| line)
                }
                (left, right) => left == right,
            }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy)]
struct Template {
    words: TextChanges,
    definition: Card,
    ability: u16,
    origin: DonorAbility,
    mana: Option<ManaProduction>,
    attachment: Option<AttachmentTriggerView>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AbilityFilter {
    All,
    Nonloyalty,
    Loyalty,
}

impl AbilityFilter {
    fn includes(self, loyalty: bool) -> bool {
        match self {
            Self::All => true,
            Self::Nonloyalty => !loyalty,
            Self::Loyalty => loyalty,
        }
    }
    fn permits(self, template: Template) -> bool {
        self == Self::All || self.includes(template.is_loyalty())
    }

    fn intersection(self, other: Self) -> Option<Self> {
        match (self, other) {
            (Self::All, filter) | (filter, Self::All) => Some(filter),
            (first, second) => (first == second).then_some(first),
        }
    }
}

impl Template {
    fn new(definition: Card, ability: u16, origin: DonorAbility) -> Self {
        Self {
            words: TextChanges::default(),
            definition,
            ability,
            origin,
            mana: None,
            attachment: None,
        }
    }

    fn is_mana(self) -> bool {
        self.mana.is_some()
            || self
                .definition
                .activation(self.ability)
                .mana_production()
                .is_some()
    }

    fn is_loyalty(self) -> bool {
        self.mana.is_none()
            && self
                .definition
                .activation(self.ability)
                .cost
                .loyalty
                .is_some()
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn donors<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
    opposing: bool,
) -> Vec<CardId> {
    let recipient = world.object(id);
    let name = world.name(id);
    (0..world.game().state.objects.len())
        .map(|id| id as CardId)
        .filter(|&candidate| {
            let donor = world.object(candidate);
            candidate != id
                && donor.zone == Zone::Battlefield
                && world.kinds(candidate) & 1 != 0
                && if opposing {
                    donor.controller != recipient.controller
                } else {
                    donor.controller == recipient.controller
                        // CR201.2a: a nameless creature does not share a name.
                        && !crate::card_names::same_name(world.name(candidate), name)
                }
        })
        .collect()
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn library_top_donor<W: CharacteristicWorld + ?Sized>(
    world: &W,
    recipient: CardId,
    subtype: &str,
) -> Option<CardId> {
    let game = world.game();
    let player = world.object(recipient).controller;
    let top = game.top_library_card(player)?;
    // A prospective payment may move the currently visible top. Its
    // replacement remains hidden until the enclosing action has committed.
    (!game.continuous_library_top_deferred(player)
        && !world.library_top_hidden_by_payment(player)
        && world.object(top).zone == Zone::Library
        && world.reference(top) == game.object_ref(top)
        && world.subtypes(top).has(world.definition(top), subtype))
    .then_some(top)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn has_provider<W: CharacteristicWorld + ?Sized>(world: &W) -> bool {
    has_merged_activations(world)
        || world.static_sources().iter().any(|&id| {
            let object = world.object(id);
            object.zone == Zone::Battlefield
                && (object.card.inherits_activations()
                    || object.card.grants_other_walkers_loyalty())
        })
}

pub(super) fn has_merged_activations<W: CharacteristicWorld + ?Sized>(world: &W) -> bool {
    world.copy_rows_state().as_ref().is_some_and(|rows| {
        rows.iter().any(|row| {
            row.recipe.merge_activations.is_some()
                || row.recipe.exceptions.added_activation.is_some()
        })
    })
}

/// Copiable activated abilities of other components and copy exceptions are present
/// before layer six starts. They can be inherited or removed like printed
/// abilities. Each instance uses the merged permanent itself as its source.
pub(super) fn seed_merged_activations<W: CharacteristicWorld + ?Sized>(
    world: &W,
    objects: &mut [LayerSixObject],
    slots: &mut Vec<borrowed_activations::SlotRow>,
) {
    let groups = world
        .roles()
        .and_then(|state| state.merge_activations.as_ref());
    for row in world.copy_rows_state().iter().flat_map(|rows| rows.iter()) {
        let source = row.object;
        let id = source.card;
        let group = row.recipe.merge_activations;
        let added = row.recipe.exceptions.added_activation;
        if group.is_none() && added.is_none() {
            continue;
        }
        if world.reference(id) != source || world.object(id).zone != Zone::Battlefield {
            continue;
        }
        let inherited = &mut objects[id as usize].inherited;
        let mut add = |definition, ability, origin| {
            let mut descriptor = BorrowedDescriptor {
                words: world.object(id).text_changes,
                source,
                grantor: None,
                donor: source,
                zone: Zone::Battlefield,
                definition,
                ability,
                slot: 0,
                link: None,
                used: false,
                once_per_turn: false,
                acquisition: 0,
                inherited: Some(Acquisition {
                    borrower_origin: world.ability_origin(id),
                    line: 0,
                    spend_any_color: false,
                    donor: source,
                    ability: origin,
                }),
                mana: None,
                attachment: None,
            };
            borrowed_activations::assign_slot(world, slots, &mut descriptor);
            inherited.push(descriptor);
        };
        if let Some((template, count)) = added {
            for instance in 0..count {
                add(
                    template.definition,
                    template.ability,
                    DonorAbility::CopyException(instance),
                );
            }
        }
        if let Some(group) = group {
            let components =
                &groups.or_rollback("merged activation donors")[(group.get() - 1) as usize];
            for (component, &definition) in components.iter().enumerate() {
                for (index, activation) in definition.activations().iter().enumerate() {
                    let ability = index as u16;
                    if matches!(
                        activation.origin,
                        ActivationOrigin::Battlefield
                            | ActivationOrigin::BattlefieldBottomLibrary
                            | ActivationOrigin::BattlefieldAnyPlayer
                    ) && !definition.activation_is_template(ability)
                    {
                        add(definition, ability, DonorAbility::Merged(component));
                    }
                }
            }
        }
        borrowed_activations::assign_inherited_links(slots, inherited);
    }
}

pub(super) fn has_local_inheritance<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> bool {
    world.definition(id).inherits_activations()
        || world.stored_recipe(id).is_some_and(|recipe| {
            recipe.merge_activations.is_some() || recipe.exceptions.added_activation.is_some()
        })
}

pub(super) fn may_receive<W: CharacteristicWorld + ?Sized>(world: &W, id: CardId) -> bool {
    let object = world.object(id);
    if object.zone != Zone::Battlefield {
        return false;
    }
    has_local_inheritance(world, id)
        || (world
            .contributor_sources(|index| &index.activations.loyalty)
            .any(|source| {
                source != id
                    && world.object(source).controller == object.controller
                    && world.object(source).zone == Zone::Battlefield
                    && world.definition(source).grants_other_walkers_loyalty()
            })
            && world.kinds(id) & 64 != 0)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn abilities<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> Vec<BorrowedDescriptor> {
    let object = world.object(id);
    if object.zone != Zone::Battlefield || !may_receive(world, id) {
        return Vec::new();
    }
    ability_evaluation::evaluate_inherited(world).result.objects[id as usize]
        .inherited
        .to_vec()
}

/// Spend as any color only on an instance granted by this exact, active line.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn spends_any_color<W: CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
    slot: u64,
) -> bool {
    let object = world.object(source.card);
    let groups = object.card.static_ability_groups();
    let matching_group = |group: &crate::cards::StaticAbilityGroup| {
        group.fragments.iter().any(|fragment| {
            matches!(
                fragment,
                StaticAbilityFragment::InheritOpposingCreatureActivationsWithAnyColor
                    | StaticAbilityFragment::InheritChosenPermanentNonloyaltyActivationsWithAnyColor
            )
        })
    };
    if !groups.iter().any(matching_group) {
        return false;
    }
    // Announced instances keep their exact slot even if their donor has since
    // left. Projected or as-yet-unannounced slots can be rebuilt from layer six.
    let acquired = world
        .borrowed_slots()
        .iter()
        .find(|row| row.source == source && row.slot == slot)
        .and_then(|row| row.inherited)
        .or_else(|| descriptor(world, source, slot).and_then(|ability| ability.inherited));
    acquired.is_some_and(|row| {
        row.spend_any_color
            && row.borrower_origin == world.ability_origin(source.card)
            && groups.iter()
                .find(|group| group.line == row.line && matching_group(group))
                .is_some_and(|group| {
                    world.fragment_available(source.card, |fragment| {
                        group.fragments.iter().any(|candidate| {
                            std::ptr::eq(fragment, candidate)
                                && matches!(candidate, StaticAbilityFragment::InheritOpposingCreatureActivationsWithAnyColor
                                    | StaticAbilityFragment::InheritChosenPermanentNonloyaltyActivationsWithAnyColor)
                        })
                    })
                })
    })
}

/// Find an actual activated template other than the recipient's flattened tap
/// mana grants. Printed off-battlefield activations are still abilities.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn has_ability_other_than_flattened_mana<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> bool {
    let evaluation = if has_provider(world) {
        ability_evaluation::evaluate_inherited(world)
    } else {
        ability_evaluation::evaluate_abilities(world)
    };
    let state = &evaluation.result.objects[id as usize];
    evaluation
        .result
        .has_shared_activation(id, world.object(id).controller)
        || DonorInventory::new(world, id).visit(world, state, |template| {
            !matches!(template.origin, DonorAbility::Mana { .. })
        })
}

/// Inspect the final ordered ability layer without constructing donor inventories
/// for an entire target pool. Ability restrictions do not affect possession.
pub(super) fn has_nonmana_activated_ability<W: CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> bool {
    let evaluation = ability_evaluation::evaluate_inherited(world);
    let state = &evaluation.result.objects[id as usize];
    let nonmana = |definition: Card, ability: u16| {
        definition
            .try_activation(ability)
            .is_some_and(|ability| ability.mana_production().is_none())
    };
    (state.printed
        && (world.definition(id).has_printed_activation(true)
            || world
                .recipe(id)
                .exceptions
                .retained_activation
                .is_some_and(|retained| nonmana(retained.definition, retained.ability))))
        || state.grants.iter().any(|grant| {
            matches!(grant.kind, GrantedAbilityKind::ActivatedTemplate(ability)
                if nonmana(grant.granting_card, ability))
        })
        || state
            .inherited
            .iter()
            .any(|ability| ability.mana_production().is_none())
        || evaluation.has_nonmana_self_activation(world, id)
        || evaluation
            .shared_borrowed_capabilities(world, id, false)
            .any(|grant| grant.nonmana)
        || state.printed
            && borrowed_activations::local_abilities(world, id)
                .into_iter()
                .any(|ability| ability.mana_production().is_none())
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn descriptor<W: CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
    slot: u64,
) -> Option<BorrowedDescriptor> {
    world.game().state.objects.get(source.card as usize)?;
    if world.reference(source.card) != source {
        return None;
    }
    abilities(world, source.card)
        .into_iter()
        .find(|ability| ability.slot == slot)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct InheritedAbilityView {
    pub source: ObjectRef,
    /// May be the face-only observation handle for a library donor.
    pub donor: ObjectRef,
    pub definition: Card,
    pub ability: u16,
    /// Spectators of a face-only donor see zero in place of the actionable slot.
    pub slot: u64,
    pub used: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn inherited_ability_views(&self, viewer: Player) -> Vec<InheritedAbilityView> {
        if !has_provider(self) {
            return Vec::new();
        }
        ability_evaluation::evaluate_inherited(self)
            .result
            .objects
            .iter()
            .flat_map(|object| object.inherited.iter().copied())
            .map(|ability| {
                let donor = &self.state.objects[ability.donor.card as usize];
                let private = donor.zone == Zone::Library
                    && !self.may_see_library_top_reference(viewer, donor.owner);
                InheritedAbilityView {
                    source: ability.source,
                    donor: if private {
                        RevealedLibraryCard::FACE_ONLY
                    } else {
                        ability.donor
                    },
                    definition: ability.definition,
                    ability: ability.ability,
                    slot: if private { 0 } else { ability.slot },
                    used: ability.used,
                }
            })
            .collect()
    }
}

// Dependencies ask whether an effect can grant an eligible activation.
// Keep that question separate from listing every live instance in order.
#[derive(Default)]
struct ActivationKinds {
    loyalty: bool,
    other: bool,
}

impl ActivationKinds {
    fn record(&mut self, loyalty: bool) {
        if loyalty {
            self.loyalty = true;
        } else {
            self.other = true;
        }
    }

    fn matches(&self, filter: AbilityFilter) -> bool {
        self.loyalty && filter.includes(true) || self.other && filter.includes(false)
    }
}

struct DonorInventory {
    definition: Card,
    printed: legality_work::Rows<Template>,
    self_granted: legality_work::Rows<(u64, Template)>,
    borrowed: legality_work::Rows<BorrowedDescriptor>,
    // Zero denotes the donor's own links. Shared grants must name the
    // same physical source and incarnation as the linked ability.
    borrowed_kinds: linear::IdMap<ActivationKinds>,
    self_kinds: linear::IdMap<ActivationKinds>,
}

impl DonorInventory {
    fn new<W: CharacteristicWorld + ?Sized>(world: &W, id: CardId) -> Self {
        let definition = world.definition(id);
        let source = world.reference(id);
        let origin = world.ability_origin(id);
        let mut printed: Vec<_> = definition
            .activations()
            .iter()
            .enumerate()
            .filter_map(|(index, _)| {
                let ability = index as u16;
                (!definition.activation_is_template(ability))
                    .then(|| Template::new(definition, ability, DonorAbility::Printed(origin)))
            })
            .collect();
        if definition.mana_color().is_some()
            && !(definition.is_land()
                && definition.printed_intrinsic_mana_colors().next().is_some())
        {
            printed.push(Template::new(
                definition,
                u16::MAX,
                DonorAbility::Printed(origin),
            ));
        }
        if let Some(retained) = world.recipe(id).exceptions.retained_activation {
            printed.push(Template::new(
                retained.definition,
                retained.ability,
                DonorAbility::Retained(origin),
            ));
        }
        // Printed and retained abilities belong to the donor's copiable text.
        let words = world.object(id).text_changes;
        for template in &mut printed {
            template.words = words;
        }
        let self_granted: legality_work::Rows<(u64, Template)> = world
            .game()
            .state
            .self_granted_abilities
            .as_ref()
            .into_iter()
            .flat_map(|rows| rows.iter())
            .filter(|row| row.recipient == source)
            .filter_map(|row| {
                Some((
                    row.timestamp,
                    Template::new(
                        row.granting_card,
                        row.kind.activation()?,
                        DonorAbility::SelfGranted(row.timestamp),
                    ),
                ))
            })
            .collect();
        let borrowed = borrowed_activations::inventory(
            world,
            id,
            borrowed_activations::InventoryStage::BeforeLayerSix,
        );
        let mut borrowed_kinds = linear::IdMap::<ActivationKinds>::default();
        legality_work::relation_reads(borrowed.len());
        for ability in &borrowed {
            borrowed_kinds
                .entry(linear::identity(ability.grantor))
                .record(ability.rules().cost.loyalty.is_some());
        }
        let mut self_kinds = linear::IdMap::<ActivationKinds>::default();
        for &(timestamp, template) in &self_granted {
            self_kinds
                .entry(u128::from(timestamp))
                .record(template.is_loyalty());
        }
        Self {
            definition,
            printed: printed.into(),
            self_granted,
            borrowed: borrowed.into(),
            borrowed_kinds,
            self_kinds,
        }
    }

    fn borrowed_activation(&self, grantor: Option<ObjectRef>, filter: AbilityFilter) -> bool {
        self.borrowed_kinds
            .get(linear::identity(grantor))
            .is_some_and(|kinds| kinds.matches(filter))
    }

    fn self_activation(&self, timestamp: u64, filter: AbilityFilter) -> bool {
        self.self_kinds
            .get(u128::from(timestamp))
            .is_some_and(|kinds| kinds.matches(filter))
    }

    fn grant_has_activation(&self, grant: &GrantedAbilityKey, filter: AbilityFilter) -> bool {
        match grant.kind {
            GrantedAbilityKind::ActivatedTemplate(index) => {
                filter.includes(grant.granting_card.activation(index).cost.loyalty.is_some())
            }
            GrantedAbilityKind::LinkedExileActivations => {
                self.borrowed_activation(Some(grant.source), filter)
            }
            _ => false,
        }
    }

    fn has_printed_activation(&self, state: &LayerSixObject, filter: AbilityFilter) -> bool {
        self.printed.iter().any(|template| {
            filter.permits(*template)
                && if template.is_mana() {
                    state.printed_mana
                } else {
                    state.printed
                }
        }) || state.printed && self.borrowed_activation(None, filter)
    }

    // The set of enabled grants changes as effects start. Consult the
    // current layer for membership, never a cached answer from an earlier
    // layer. A removal can turn off every local link at once.
    fn has_copiable_activation(&self, state: &LayerSixObject, filter: AbilityFilter) -> bool {
        self.has_printed_activation(state, filter)
            || state.inherited.iter().any(|ability| {
                ability.inherited.is_some_and(Acquisition::is_copiable)
                    && filter.includes(ability.rules().cost.loyalty.is_some())
            })
    }

    fn has_activation(&self, state: &LayerSixObject, filter: AbilityFilter) -> bool {
        self.has_printed_activation(state, filter)
            || state
                .grants
                .iter()
                .any(|grant| self.grant_has_activation(grant, filter))
            || state
                .self_grants
                .iter()
                .any(|&t| self.self_activation(t, filter))
            || filter.includes(false) && state.mana.iter().any(|mana| mana.origin.is_some())
            || state.inherited.iter().any(|ability| {
                filter.includes(ability.mana.is_none() && ability.rules().cost.loyalty.is_some())
            })
    }

    fn visit<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        state: &LayerSixObject,
        mut emit: impl FnMut(Template) -> bool,
    ) -> bool {
        let mut active_self = linear::IdSet::default();
        if !self.self_granted.is_empty() {
            for &time in &state.self_grants {
                active_self.insert(time);
            }
        }
        let mut active_links = linear::IdSet::default();
        let mut mana_links = linear::IdSet::default();
        self.printed
            .iter()
            .copied()
            .filter(|template| {
                if template.is_mana() {
                    state.printed_mana
                } else {
                    state.printed
                }
            })
            .any(&mut emit)
            || state
                .grants
                .iter()
                .filter_map(|grant| {
                    if grant.kind == GrantedAbilityKind::LinkedExileActivations {
                        active_links.insert(linear::identity(Some(grant.source)));
                        return None;
                    }
                    if grant.kind == GrantedAbilityKind::LinkedExileManaActivations {
                        mana_links.insert(linear::identity(Some(grant.source)));
                        return None;
                    }
                    let GrantedAbilityKind::ActivatedTemplate(ability) = grant.kind else {
                        return None;
                    };
                    let attachment = grant.fragment.and_then(|(line, fragment)| {
                        let group = grant
                            .granting_card
                            .static_ability_groups()
                            .iter()
                            .find(|group| group.line == line)?;
                        matches!(
                            group.fragments.get(usize::from(fragment)),
                            Some(crate::cards::StaticAbilityFragment::AttachmentActivation { .. }
                                | crate::cards::StaticAbilityFragment::AttachmentConditionalActivation { .. })
                        )
                        .then(|| AttachmentTriggerView {
                            grantor: grant.source,
                            granting_card: grant.granting_card,
                            // Rebound to the current recipient when the inheritance is applied.
                            recipient: grant.source,
                            defender: None,
                            static_origin: None,
                            granted: true,
                            origin: world.provided_origin(grant.source),
                        })
                    });
                    Some(Template {
                        words: grant.fragment.map_or_else(
                            || returned_auras::activation_words(world, grant.source, grant.timestamp),
                            |_| world.object(grant.source.card).text_changes,
                        ),
                        attachment,
                        ..Template::new(
                            grant.granting_card,
                            ability,
                            DonorAbility::Granted {
                                source: grant.source,
                                timestamp: grant.timestamp,
                                fragment: grant.fragment,
                            },
                        )
                    })
                })
                .any(&mut emit)
            || self
                .self_granted
                .iter()
                .filter_map(|&(time, template)| active_self.contains(time).then_some(template))
                .any(&mut emit)
            || self
                .borrowed
                .iter()
                .filter_map(|ability| {
                    legality_work::relation_reads(1);
                    let active = ability.grantor.map_or(state.printed, |source| {
                        let key = linear::identity(Some(source));
                        active_links.contains(key)
                            || ability.mana_production().is_some() && mana_links.contains(key)
                    });
                    active.then(|| {
                        Template::new(
                            ability.definition,
                            ability.ability,
                            DonorAbility::Borrowed {
                                slot: ability.slot,
                                link_cohort: ability.link_cohort(),
                            },
                        )
                    })
                })
                .any(&mut emit)
            || state
                .mana
                .iter()
                .filter_map(|mana| {
                    let origin = mana.origin?;
                    let ability = if mana.sacrifice {
                        Card::GRANTED_SACRIFICE_MANA
                    } else {
                        Card::GRANTED_TAP_MANA
                    };
                    Some(Template {
                        words: if matches!(origin, ManaGrantOrigin::Static { .. }) {
                            world.object(mana.source.card).text_changes
                        } else {
                            TextChanges::default()
                        },
                        mana: Some(mana.production),
                        ..Template::new(
                            self.definition,
                            ability,
                            DonorAbility::Mana {
                                source: mana.source,
                                origin,
                            },
                        )
                    })
                })
                .any(&mut emit)
            || state.inherited.iter().any(|ability| {
                emit(Template {
                    words: ability.words,
                    mana: ability.mana,
                    attachment: ability.attachment,
                    ..Template::new(
                        ability.definition,
                        ability.ability,
                        DonorAbility::Inherited {
                            slot: ability.slot,
                            link_cohort: ability.link_cohort(),
                        },
                    )
                })
            })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) struct DonorInventories(legality_work::Rows<Option<Box<DonorInventory>>>);

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl DonorInventories {
    pub(super) fn new<W: CharacteristicWorld + ?Sized>(
        world: &W,
        effects: &[LayerSixEffect],
    ) -> Self {
        // Allocate the ID index only when a real donor appears.
        let mut by_id: Vec<Option<Box<DonorInventory>>> = Vec::new();
        for effect in effects {
            let LayerSixAction::InheritActivations { donors, .. } = &effect.action else {
                continue;
            };
            for &id in donors {
                legality_work::grow_with(&mut by_id, world.game().state.objects.len(), || None);
                by_id[id as usize].get_or_insert_with(|| Box::new(DonorInventory::new(world, id)));
            }
        }
        Self(by_id.into())
    }

    fn inventory(&self, id: CardId) -> &DonorInventory {
        self.0[id as usize]
            .as_deref()
            .or_rollback("indexed layer-six donor")
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn effect_changes_abilities<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        effect: &LayerSixEffect,
        donor: CardId,
        objects: &[LayerSixObject],
        filter: AbilityFilter,
    ) -> bool {
        let inventory = self.inventory(donor);
        let state = &objects[donor as usize];
        let recipient = effect.contains_recipient(donor);
        let grants_abilities = |rows: &[ability_order::LayerSixGrant]| {
            rows.iter().any(|row| {
                row.recipient == donor
                    && (filter.includes(false) && !row.mana.is_empty()
                        || row
                            .abilities
                            .iter()
                            .any(|grant| inventory.grant_has_activation(grant, filter)))
            })
        };
        match &effect.action {
            LayerSixAction::InheritActivations {
                donors,
                filter: provider_filter,
                ..
            } => {
                recipient
                    && filter
                        .intersection(*provider_filter)
                        .is_some_and(|combined| {
                            legality_work::rows(donors).iter().any(|&id| {
                                self.inventory(id)
                                    .has_activation(&objects[id as usize], combined)
                            })
                        })
            }
            LayerSixAction::Remove | LayerSixAction::RemovePlayerCreatures(..) => {
                recipient && inventory.has_activation(state, filter)
            }
            LayerSixAction::RemoveLandNonmana(_) => {
                recipient
                    && inventory.visit(world, state, |template| {
                        !template.is_mana() && filter.permits(template)
                    })
            }
            LayerSixAction::RemoveAndGrant(rows) => {
                recipient && inventory.has_activation(state, filter) || grants_abilities(rows)
            }
            LayerSixAction::RemovePrintedAndGrant(rows) => {
                recipient
                    && (inventory.has_copiable_activation(state, filter)
                        || filter.includes(false)
                            && state.mana.iter().any(|mana| mana.subtype_derived))
                    || grants_abilities(rows)
            }
            LayerSixAction::RemoveSubtypeMana => {
                recipient
                    && filter.includes(false)
                    && state.mana.iter().any(|mana| mana.subtype_derived)
            }
            LayerSixAction::GrantSelf(time) => {
                recipient && inventory.self_activation(*time, filter)
            }
            LayerSixAction::SelfGrantedMana { activation, .. } => {
                recipient
                    && (filter.includes(false)
                        || activation
                            .as_ref()
                            .is_some_and(|grant| inventory.grant_has_activation(grant, filter)))
            }
            LayerSixAction::PlusOneKeywords(_)
            | LayerSixAction::SharedActivation { .. }
            | LayerSixAction::CreatureKeywords { .. }
            | LayerSixAction::SelfGrantedKeywords { .. }
            | LayerSixAction::AcquiredStaticKeywords { .. } => false,
            LayerSixAction::GrantEach(rows)
            | LayerSixAction::RemoveKeywordsAndGrant { grants: rows, .. } => grants_abilities(rows),
            LayerSixAction::Grant { abilities, .. } => {
                recipient
                    && abilities
                        .iter()
                        .any(|grant| inventory.grant_has_activation(grant, filter))
            }
        }
    }

    pub(super) fn inherit<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        recipient: CardId,
        donors: &[CardId],
        (line, spend_any_color, filter, borrower_origin): (u16, bool, AbilityFilter, Option<u64>),
        objects: &mut [LayerSixObject],
        slots: &mut Vec<borrowed_activations::SlotRow>,
    ) {
        let source = world.reference(recipient);
        let mut inherited = Vec::new();
        for &id in legality_work::rows(donors) {
            let donor = world.reference(id);
            self.inventory(id)
                .visit(world, &objects[id as usize], |template| {
                    if !filter.permits(template) {
                        return false;
                    }
                    let mut ability = BorrowedDescriptor {
                        words: template.words,
                        source,
                        grantor: None,
                        donor,
                        zone: Zone::Battlefield,
                        definition: template.definition,
                        ability: template.ability,
                        slot: 0,
                        link: None,
                        used: false,
                        once_per_turn: false,
                        acquisition: 0,
                        inherited: Some(Acquisition {
                            borrower_origin,
                            line,
                            spend_any_color,
                            donor,
                            ability: template.origin,
                        }),
                        mana: template.mana,
                        attachment: template.attachment.map(|grant| AttachmentTriggerView {
                            recipient: source,
                            ..grant
                        }),
                    };
                    borrowed_activations::assign_slot(world, slots, &mut ability);
                    inherited.push(ability);
                    false
                });
        }
        borrowed_activations::assign_inherited_links(slots, &mut inherited);
        objects[recipient as usize].inherited.extend(inherited);
    }
}
