//! Owned mandatory spell and activation costs, chosen after targets and paid before cast completion.
use super::*;
use untap_rules::UntapCause;

// The remaining candidates can be proposed exactly after an indexed handoff.
pub(super) const MAX_COST_GROUP_PROJECTIONS: usize = 16;

pub(super) fn chosen_cost_creature_matches<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    actor: Player,
    reference: ObjectRef,
    choice: EffectChoiceKind,
) -> bool {
    let object = world.object(reference.card);
    let payment_kind = choice.payment_kind();
    world.reference(reference.card) == reference
        && world.kinds(reference.card) & 1 != 0
        && match object.zone {
            Zone::Battlefield => {
                payment_kind != EffectChoiceKind::RevealCreatureCard && object.controller == actor
            }
            Zone::Hand
                if matches!(
                    payment_kind,
                    EffectChoiceKind::ChooseControlledOrRevealCreature
                        | EffectChoiceKind::RevealCreatureCard
                ) =>
            {
                object.owner == actor
                    && object.is_card()
                    && match choice {
                        EffectChoiceKind::RevealCreatureCardWithColors(colors) => {
                            colors.matches(world.colors(reference.card))
                        }
                        _ => true,
                    }
            }
            Zone::Exile if payment_kind == EffectChoiceKind::ChooseControlledOrWarpedCreature => {
                object.owner == actor
                    && world
                        .game()
                        .warped_card(reference)
                        .is_some_and(|row| row.owner == actor)
            }
            _ => false,
        }
}

pub(super) fn graveyard_exile_card_matches<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    actor: Player,
    reference: ObjectRef,
    name: Option<&str>,
) -> bool {
    let object = world.object(reference.card);
    object.zone == Zone::Graveyard
        && object.owner == actor
        && object.is_card()
        && world.reference(reference.card) == reference
        && name.is_none_or(|name| crate::card_names::same_name(world.name(reference.card), name))
        && !world.graveyard_exile_prohibited(reference.card)
}

pub(super) fn controlled_exile_group_candidate<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    actor: Player,
    source: ObjectRef,
    object: ObjectRef,
    kind: EffectChoiceKind,
) -> bool {
    let controlled = |reference: ObjectRef| {
        let current = world.object(reference.card);
        world.reference(reference.card) == reference
            && current.zone == Zone::Battlefield
            && current.controller == actor
    };
    source != object
        && controlled(source)
        && controlled(object)
        && match kind {
            EffectChoiceKind::ExileSourceAndOtherPermanents {
                all_kinds,
                or_subtype,
                ..
            } => {
                world.kinds(object.card) & all_kinds == all_kinds
                    || world
                        .subtypes(object.card)
                        .has(world.definition(object.card), or_subtype)
            }
            EffectChoiceKind::ExileSourceAndNamedArtifacts(names) => {
                world.kinds(object.card) & 16 != 0
                    && names
                        .iter()
                        .any(|name| crate::card_names::same_name(world.name(object.card), name))
            }
            _ => false,
        }
}

/// A prefix can choose either card first. A completed pair must contain
/// the required subtype, regardless of the order in which it was chosen.
pub(super) fn discard_group_matches<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    kind: EffectChoiceKind,
    chosen: &[ObjectRef],
) -> bool {
    match kind {
        EffectChoiceKind::DiscardTwoIncludingSubtype(subtype) => {
            chosen.len() < 2
                || chosen.iter().any(|object| {
                    world
                        .subtypes(object.card)
                        .has(world.definition(object.card), subtype)
                })
        }
        _ => true,
    }
}

/// Match the reserved permanents to distinct required names. This also accepts a
/// legal incomplete choice while another component of the activation is paid.
pub(super) fn named_exile_group_matches<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    kind: EffectChoiceKind,
    chosen: &[ObjectRef],
) -> bool {
    let EffectChoiceKind::ExileSourceAndNamedArtifacts([first, second]) = kind else {
        return true;
    };
    let named =
        |object: ObjectRef, name: &str| crate::card_names::same_name(world.name(object.card), name);
    match chosen {
        [] => true,
        [one] => named(*one, first) || named(*one, second),
        [one, two] => {
            one != two
                && ((named(*one, first) && named(*two, second))
                    || (named(*one, second) && named(*two, first)))
        }
        _ => false,
    }
}

pub(super) fn named_graveyard_exile_candidate<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    actor: Player,
    source: ObjectRef,
    object: ObjectRef,
    name: &str,
) -> bool {
    source != object
        && graveyard_exile_card_matches(world, actor, source, None)
        && graveyard_exile_card_matches(world, actor, object, Some(name))
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CandidatePurpose {
    Announcement,
    FundingPreview,
    Resolution,
}

/// A prohibition applies in the world where the cost is paid. An earlier
/// mana activation may remove its provider. A replacement of an otherwise
/// legal zone move is handled separately by the zone-change rules.
pub(super) fn exiles_from_graveyard(kind: EffectChoiceKind) -> bool {
    matches!(
        kind.payment_kind(),
        EffectChoiceKind::ExileControlledOrGraveyard
            | EffectChoiceKind::ExileCraftNonlands(_)
            | EffectChoiceKind::ExileCraftMaterials(_)
            | EffectChoiceKind::ExileGraveyard
            | EffectChoiceKind::ExileGraveyardCards(_)
            | EffectChoiceKind::ExileGraveyardRange { .. }
            | EffectChoiceKind::ExileGraveyardSymbols { .. }
    )
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn counter_cost_bearer<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    actor: Player,
    reference: ObjectRef,
    requirement: CounterCostRequirement,
) -> bool {
    let object = world.object(reference.card);
    object.zone == Zone::Battlefield
        && world.reference(reference.card) == reference
        && object.controller == actor
        && requirement.excluded_source != Some(reference)
        && (requirement.bearer_kinds == 0
            || world.kinds(reference.card) & requirement.bearer_kinds != 0)
}

/// A craft material is tested in its current zone, including abilities gained
/// or removed on the battlefield. Activation permission is not relevant.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn has_craft_activated_ability<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
) -> bool {
    let object = world.object(id);
    let printed = object.zone != Zone::Battlefield || world.printed_abilities_available(id);
    let card = world.definition(id);
    let layered_grant = object.zone == Zone::Battlefield
        && ability_evaluation::evaluate_if_needed(world).is_some_and(|evaluation| {
            let current = &evaluation.result.objects[id as usize];
            evaluation
                .result
                .has_shared_activation(id, object.controller)
                || current.grants.iter().any(|grant| {
                    matches!(
                        grant.kind,
                        ability_order::GrantedAbilityKind::ActivatedTemplate(_)
                    )
                })
                || world
                    .game()
                    .state
                    .self_granted_abilities
                    .as_ref()
                    .is_some_and(|rows| {
                        rows.iter().any(|row| {
                            row.recipient == world.reference(id)
                                && row.kind.activation().is_some()
                                && current.self_grants.contains(&row.timestamp)
                        })
                    })
        });
    ability_evaluation::has_graveyard_activation_grant(world, id)
        || (printed
            && (world.recipe(id).exceptions.retained_activation.is_some()
                || card.mana_color().is_some()
                || card.activations().iter().enumerate().any(|(index, _)| {
                    !card.self_granted_activation_template(index as u16)
                        && (!card.grants_activation(index as u16)
                            || world.source_activation_template_available(id, index as u16))
                })))
        || (object.zone == Zone::Battlefield
            && (layered_grant
                || !world.granted_mana(id).is_empty()
                || !borrowed_activations::abilities(world, id).is_empty()))
}

/// Evaluate the complete cost in the actual or projected characteristic world.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn legendary_name_match<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    actor: Player,
    card: CardId,
) -> bool {
    world.legendary(card)
        && (0..world.game().state.objects.len()).any(|i| {
            let id = i as CardId;
            let o = world.object(id);
            o.zone == Zone::Battlefield
                && o.controller == actor
                && world.legendary(id)
                && crate::card_names::same_name(world.name(card), world.name(id))
        })
}

/// Exact nonmana witnesses for one completed or projected mana activation.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ManaCostObjects {
    One(ObjectRef),
    Group(std::sync::Arc<[ObjectRef]>),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ManaCostObjects {
    pub(super) fn from_slice(objects: &[ObjectRef]) -> Self {
        match objects {
            [object] => Self::One(*object),
            group => Self::Group(group.into()),
        }
    }
    pub(super) fn objects(&self) -> &[ObjectRef] {
        match self {
            Self::One(object) => std::slice::from_ref(object),
            Self::Group(group) => group,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct AdditionalCostView {
    pub kind: EffectChoiceKind,
    pub candidates: Vec<ObjectRef>,
    pub selected: Option<ObjectRef>,
    pub selected_group: Vec<ObjectRef>,
    pub creature_counter_payments: Vec<(ObjectRef, CounterKind)>,
    pub paid: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_finish_group: Option<bool>,
}
/// A tap-symbol cost and a separate tap-permanents cost cannot both tap the
/// same source. Without the tap symbol the source is an ordinary candidate.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn tap_cost_reserves_source(goal: &FundingGoal, object: ObjectRef) -> bool {
    goal.source
        .as_ref()
        .is_some_and(|(source, ability, _, definition, ..)| {
            *source == object && definition.activation(*ability).cost.tap
        })
}

fn records_discarded_creature_types(item: &SpellView) -> bool {
    item.program().is_some_and(|(_, program)| {
        program
            .iter()
            .any(|instruction| matches!(instruction, Instruction::IfPaidDiscardWasSubtype { .. }))
    })
}

pub(super) fn records_sacrificed_creature_types(item: &SpellView) -> bool {
    item.program().is_some_and(|(_, program)| {
        program.iter().any(|instruction| {
            matches!(
                instruction,
                Instruction::SearchSacrificedCreatureTypeAndManaValue { .. }
                    | Instruction::IfSacrificedCreatureSubtype { .. }
            )
        })
    })
}

// Freeze the actual objects sacrificed before any cost replacement or later effect
// can change their characteristics. A mana-instead branch never pays this cost.
fn records_sacrifice_outcome(a: &Announcement) -> bool {
    a.cost_discount_count().is_some()
        || a.item
            .cast
            .is_some_and(|cast| cast.additional_cost_route == Some(AdditionalCostRoute::Nonmana))
        || a.item.program().is_some_and(|(_, program)| {
            program.iter().any(|instruction| match instruction {
                Instruction::IfSacrificedVehicle { .. }
                | Instruction::IfSacrificedOutlaw { .. }
                | Instruction::IfSacrificedSuspected { .. }
                | Instruction::IfSacrificedKlingon { .. }
                | Instruction::IfSacrificedCreatureSubtype { .. }
                | Instruction::IfSacrificedLegendary { .. }
                | Instruction::ScheduleStepWithTargetsAndSacrifices { .. }
                | Instruction::OpponentsSacrificeMatchingPaidCardTypes
                | Instruction::SearchSacrificedCreatureTypeAndManaValue { .. }
                | Instruction::SearchCreatureWithMoreColorsThanSacrificed(_) => true,
                Instruction::IfAmountAtLeast { value, .. } => value.any_leaf(|value| {
                    matches!(
                        value,
                        AmountValue::PaidAdditionalCostCount
                            | AmountValue::PaidAdditionalCostSelectionCount
                    )
                }),
                _ => instruction
                    .reads_amount(|value| value == AmountValue::PaidCreatureSacrificeCount),
            })
        })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn land_return_candidate<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    actor: Player,
    object: ObjectRef,
    land_filter: crate::cards::LandReturnFilter,
) -> bool {
    let live = world.object(object.card);
    world.reference(object.card) == object
        && live.zone == Zone::Battlefield
        && live.controller == actor
        && world.kinds(object.card) & 2 != 0
        && match land_filter {
            crate::cards::LandReturnFilter::Any => true,
            crate::cards::LandReturnFilter::Snow => world.snow(object.card),
            crate::cards::LandReturnFilter::Basic => world.definition(object.card).is_basic_land(),
        }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn craft_material_selection_complete(&self) -> bool {
        let Some(a) = self.state.announcing.as_ref() else {
            return false;
        };
        let Some(materials) = a
            .additional_cost()
            .and_then(|cost| cost.kind.craft_materials())
        else {
            return false;
        };
        let selected = a
            .additional_group
            .as_deref()
            .map_or(&[][..], |rows| rows.as_slice());
        materials.accepts(selected.len()) && self.cast_cost_group_fundable(selected, true)
    }
    pub(super) fn resolution_payment_candidate(
        &self,
        spec: AdditionalCost,
        actor: Player,
        source: ObjectRef,
        object: ObjectRef,
    ) -> bool {
        self.additional_candidate_in_world(
            self,
            spec,
            actor,
            source,
            object,
            CandidatePurpose::Resolution,
        )
    }
    pub(super) fn additional_candidate(
        &self,
        spec: AdditionalCost,
        actor: Player,
        source: ObjectRef,
        object: ObjectRef,
    ) -> bool {
        self.additional_candidate_in_world(
            self,
            spec,
            actor,
            source,
            object,
            CandidatePurpose::Announcement,
        )
    }
    /// A mana ability may remove a prohibition before this additional cost is paid.
    /// The funding search still checks the prohibition in the payment world.
    pub(super) fn additional_candidate_for_funding(
        &self,
        spec: AdditionalCost,
        actor: Player,
        source: ObjectRef,
        object: ObjectRef,
    ) -> bool {
        self.additional_candidate_in_world(
            self,
            spec,
            actor,
            source,
            object,
            CandidatePurpose::FundingPreview,
        )
    }
    pub(super) fn additional_reservation_candidate(
        &self,
        spec: AdditionalCost,
        actor: Player,
        source: ObjectRef,
        object: ObjectRef,
    ) -> bool {
        let zone = self.state.objects[object.card as usize].zone;
        if spec.in_zone(zone).kind.sacrifices_permanent_as_cost() {
            self.additional_candidate_for_funding(spec, actor, source, object)
        } else {
            self.additional_candidate(spec, actor, source, object)
        }
    }
    pub(super) fn additional_candidate_in_world<W: ability_world::CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        spec: AdditionalCost,
        actor: Player,
        source: ObjectRef,
        object: ObjectRef,
        purpose: CandidatePurpose,
    ) -> bool {
        if object.card as usize >= self.state.objects.len()
            || matches!(spec.kind, EffectChoiceKind::DiscardOneMatchingOr { .. })
        {
            return false;
        }
        if spec.kind.chooses_cost_creature() {
            return chosen_cost_creature_matches(world, actor, object, spec.kind);
        }
        if let Some((_, land_filter)) = spec.kind.return_land_group() {
            return land_return_candidate(world, actor, object, land_filter);
        }
        if matches!(
            spec.kind.payment_kind(),
            EffectChoiceKind::ExileSourceAndOtherPermanents { .. }
        ) {
            return controlled_exile_group_candidate(world, actor, source, object, spec.kind);
        }
        if let EffectChoiceKind::ExileSourceAndNamed { name, .. } = spec.kind {
            return named_graveyard_exile_candidate(world, actor, source, object, name);
        }
        if let EffectChoiceKind::ExileHandCardsOfColor { color, .. } = spec.kind
            && (object == source || world.colors(object.card) & (1 << color.index()) == 0)
        {
            return false;
        }
        let o = world.object(object.card);
        if spec.kind.is_attached_sacrifice() && o.attached_to != Some(source) {
            return false;
        }
        if purpose != CandidatePurpose::FundingPreview
            && exiles_from_graveyard(spec.kind)
            && world.graveyard_exile_prohibited(object.card)
        {
            return false;
        }
        if matches!(
            spec.kind.payment_kind(),
            EffectChoiceKind::ExileCraftNonlands(_)
        ) && !has_craft_activated_ability(world, object.card)
        {
            return false;
        }
        if purpose != CandidatePurpose::FundingPreview
            && matches!(spec.kind.payment_kind(), EffectChoiceKind::BlightCost(n) if n > 0)
            && replacements::counter_kind_prohibited(world, object, CounterKind::MinusOne)
        {
            return false;
        }
        if spec.kind.craft_materials().is_some()
            && (object == source || !craft::material_matches(world, spec.kind, object))
        {
            return false;
        }
        let spec = spec.in_zone(o.zone);
        if let Some(requirement) = spec.kind.counter_requirement(Some(source))
            && (!counter_cost_bearer(world, actor, object, requirement)
                || requirement
                    .kind
                    .is_some_and(|kind| world.counter_count(object.card, kind) == 0))
        {
            return false;
        }
        if spec.kind.sacrifices_permanent_as_cost()
            && match purpose {
                CandidatePurpose::Resolution => world.sacrifice_prohibited(object.card),
                CandidatePurpose::Announcement => world.sacrifice_payment_prohibited(object.card),
                CandidatePurpose::FundingPreview => false,
            }
        {
            return false;
        }
        let controls_cost_object = match spec.kind.payment_kind() {
            EffectChoiceKind::Behold
            | EffectChoiceKind::BeholdMany(_)
            | EffectChoiceKind::BeholdAndExile => match o.zone {
                Zone::Battlefield => o.controller == actor,
                Zone::Hand => o.owner == actor,
                _ => false,
            },
            EffectChoiceKind::Discard
            | EffectChoiceKind::DiscardCards(_)
            | EffectChoiceKind::DiscardXCards(Some(_))
            | EffectChoiceKind::DiscardNamed(_)
            | EffectChoiceKind::DiscardMatchingLegendary
            | EffectChoiceKind::DiscardLegendary
            | EffectChoiceKind::ExileFromHand
            | EffectChoiceKind::ExileHandCardsOfColor { .. }
            | EffectChoiceKind::ExileGraveyard
            | EffectChoiceKind::ExileGraveyardCards(_)
            | EffectChoiceKind::ExileGraveyardRange { .. }
            | EffectChoiceKind::ExileGraveyardSymbols { .. } => o.owner == actor,
            EffectChoiceKind::BlightCost(_)
            | EffectChoiceKind::ExileControlled
            | EffectChoiceKind::ExilePermanentsForTargetManaValue { .. }
            | EffectChoiceKind::Sacrifice
            | EffectChoiceKind::SacrificeRange { .. }
            | EffectChoiceKind::SacrificeDifferentNames(_)
            | EffectChoiceKind::SacrificePermanents(_)
            | EffectChoiceKind::ReturnUnblockedAttacker
            | EffectChoiceKind::ReturnToHand
            | EffectChoiceKind::RemoveCreatureCounters(_)
            | EffectChoiceKind::RemoveCreatureCounter(_)
            | EffectChoiceKind::RemoveOnePermanentCounter { .. }
            | EffectChoiceKind::RemoveChosenXPermanentCounters { .. }
            | EffectChoiceKind::RemovePermanentCounters { .. }
            | EffectChoiceKind::RemoveOtherPermanentCounters { .. }
            | EffectChoiceKind::TapPermanents(_)
            | EffectChoiceKind::UntapCreatures(_) => o.controller == actor,
            _ => false,
        };
        if !controls_cost_object
            || world.reference(object.card) != object
            || object == source
                && (matches!(
                    spec.kind.payment_kind(),
                    EffectChoiceKind::Discard
                        | EffectChoiceKind::DiscardCards(_)
                        | EffectChoiceKind::DiscardXCards(Some(_))
                        | EffectChoiceKind::DiscardNamed(_)
                        | EffectChoiceKind::DiscardMatchingLegendary
                        | EffectChoiceKind::DiscardLegendary
                ) || spec.filter.other)
            || spec.filter.source_only && object != source
        {
            return false;
        }
        if spec.kind.payment_kind() == EffectChoiceKind::DiscardLegendary
            && !world.legendary(object.card)
        {
            return false;
        }
        if spec.kind.payment_kind() == EffectChoiceKind::DiscardMatchingLegendary
            && !legendary_name_match(world, actor, object.card)
        {
            return false;
        }
        if spec.kind.payment_kind() == EffectChoiceKind::ReturnUnblockedAttacker
            && !self.ninjutsu_attacker(actor, object)
        {
            return false;
        }
        Self::additional_object_matches(
            spec,
            world.game().text_at(source),
            actor,
            o,
            source == object,
            world.kinds(object.card),
            world.mana_value(object.card),
            || characteristic_query::CharacteristicQuery::in_world(world).keywords(object.card),
            world.subtypes(object.card),
            world.name(object.card),
            || world.colors(object.card),
            || world.legendary(object.card),
            || world.suspected(object.card),
            || world.snow(object.card),
        ) && (!matches!(spec.kind, EffectChoiceKind::UntapCreatures(_))
            || Self::continuous_untap_allowed(world, object.card, UntapCause::Effect))
    }
    #[allow(
        clippy::too_many_arguments,
        reason = "Live and borrowed cost predicates share explicit characteristics"
    )]
    pub(super) fn additional_object_matches(
        spec: AdditionalCost,
        words: TextChanges,
        actor: Player,
        o: &Object,
        is_source: bool,
        kinds: u16,
        mana_value: u64,
        keywords: impl FnOnce() -> Keywords,
        subtypes: GrantedSubtypes,
        name: &str,
        colors: impl Fn() -> u8,
        legendary: impl Fn() -> bool,
        suspected: impl Fn() -> bool,
        snow: impl Fn() -> bool,
    ) -> bool {
        let spec = spec.in_zone(o.zone);
        if spec.kind == EffectChoiceKind::SacrificeSnowLand && (kinds & 2 == 0 || !snow()) {
            return false;
        }
        if let EffectChoiceKind::SacrificeManaValue { value }
        | EffectChoiceKind::DiscardManaValue { value } = spec.kind
            && value != Some(mana_value)
        {
            return false;
        }
        if !spec.kind.cost_matches_any(
            o.card,
            kinds,
            subtypes,
            o.is_token(),
            is_source,
            o.dealt_damage_this_turn(),
            || name,
            colors,
            legendary,
            suspected,
            |mask| words.colors(mask),
            |name| words.subtype(name),
        ) {
            return false;
        }
        if matches!(o.zone, Zone::Hand | Zone::Graveyard) && !o.is_card() {
            return false;
        }
        let zone = match spec.kind.payment_kind() {
            EffectChoiceKind::Behold
            | EffectChoiceKind::BeholdMany(_)
            | EffectChoiceKind::BeholdAndExile
                if matches!(o.zone, Zone::Battlefield | Zone::Hand) =>
            {
                o.zone
            }
            EffectChoiceKind::ExileGraveyard
            | EffectChoiceKind::ExileGraveyardCards(_)
            | EffectChoiceKind::ExileGraveyardRange { .. }
            | EffectChoiceKind::ExileGraveyardSymbols { .. } => Zone::Graveyard,
            EffectChoiceKind::Discard
            | EffectChoiceKind::DiscardCards(_)
            | EffectChoiceKind::DiscardXCards(Some(_))
            | EffectChoiceKind::DiscardNamed(_)
            | EffectChoiceKind::DiscardMatchingLegendary
            | EffectChoiceKind::DiscardLegendary
            | EffectChoiceKind::ExileFromHand
            | EffectChoiceKind::ExileHandCardsOfColor { .. } => Zone::Hand,
            EffectChoiceKind::BlightCost(_)
            | EffectChoiceKind::ExileControlled
            | EffectChoiceKind::ExilePermanentsForTargetManaValue { .. }
            | EffectChoiceKind::Sacrifice
            | EffectChoiceKind::SacrificeRange { .. }
            | EffectChoiceKind::SacrificeDifferentNames(_)
            | EffectChoiceKind::SacrificePermanents(_)
            | EffectChoiceKind::ReturnUnblockedAttacker
            | EffectChoiceKind::ReturnToHand
            | EffectChoiceKind::RemoveCreatureCounters(_)
            | EffectChoiceKind::RemoveCreatureCounter(_)
            | EffectChoiceKind::RemoveOnePermanentCounter { .. }
            | EffectChoiceKind::RemoveChosenXPermanentCounters { .. }
            | EffectChoiceKind::RemovePermanentCounters { .. }
            | EffectChoiceKind::RemoveOtherPermanentCounters { .. }
            | EffectChoiceKind::TapPermanents(_)
            | EffectChoiceKind::UntapCreatures(_) => Zone::Battlefield,
            _ => return false,
        };
        if let EffectChoiceKind::DiscardNamed(required) = spec.kind.payment_kind()
            && !crate::card_names::same_name(name, required)
        {
            return false;
        }
        if let EffectChoiceKind::ExileGraveyardSymbols { color, .. } = spec.kind.payment_kind()
            && o.card.colors() & (1 << color.index()) == 0
        {
            return false;
        }
        if spec.kind.payment_kind() == EffectChoiceKind::Behold
            && zone == Zone::Hand
            && !o.is_card()
        {
            return false;
        }
        if matches!(spec.kind.payment_kind(), EffectChoiceKind::BlightCost(_)) && kinds & 1 == 0 {
            return false;
        }
        let f = spec.filter;
        if matches!(
            spec.kind.payment_kind(),
            EffectChoiceKind::ExileGraveyard
                | EffectChoiceKind::ExileGraveyardCards(_)
                | EffectChoiceKind::ExileGraveyardRange { .. }
                | EffectChoiceKind::ExileGraveyardSymbols { .. }
        ) && !o.is_card()
        {
            return false;
        }
        if matches!(
            spec.kind,
            EffectChoiceKind::ReturnTappedCreature | EffectChoiceKind::UntapCreatures(_)
        ) && (!o.tapped || kinds & 1 == 0)
        {
            return false;
        }
        if spec.kind == EffectChoiceKind::ReturnTappedPermanentToHand && !o.tapped {
            return false;
        }
        if matches!(spec.kind.payment_kind(), EffectChoiceKind::TapPermanents(_)) && o.tapped {
            return false;
        }
        (if zone == Zone::Battlefield {
            o.controller
        } else {
            o.owner
        }) == actor
            && o.zone == zone
            && f.matches_kinds_and_token(kinds, o.is_token())
            && f.matches_subtypes(|subtype| subtypes.has(o.card, subtype))
            && (f.keywords == Keywords::NONE || keywords().contains(f.keywords))
    }

    pub(super) fn spell_can_fund(&self, actor: Player, card: CardId, cost: ManaCost) -> bool {
        self.spell_can_fund_for_definition(actor, card, cost, self.effective_spell_card(card))
    }
    pub(super) fn spell_can_fund_for_definition(
        &self,
        actor: Player,
        card: CardId,
        cost: ManaCost,
        definition: Card,
    ) -> bool {
        self.spell_can_fund_for_purpose(
            actor,
            card,
            cost,
            definition,
            self.spell_mana_purpose_for_card(actor, card, definition),
        )
    }
    pub(super) fn spell_can_fund_for_purpose(
        &self,
        actor: Player,
        card: CardId,
        cost: ManaCost,
        definition: Card,
        purpose: mana_lots::Purpose,
    ) -> bool {
        if self.spell_origin_prohibited(actor, card, definition) {
            return false;
        }
        let skips_additional = definition.mana_alternative_replaces_additional(cost);
        let total = if let mana_lots::Purpose::Spell(source) = &purpose {
            self.spell_total_for_traits(
                actor,
                card,
                cost,
                definition,
                spell_costs::SpellCostTraits::from_purpose(source),
            )
        } else {
            self.spell_total_for_definition(actor, card, cost, definition)
        };
        let Some(cost) = total else {
            return false;
        };
        if skips_additional {
            return self.can_fund_for(
                FundingGoal {
                    actor,
                    required: cost.colored,
                    generic: cost.generic,
                    source: None,
                    reserve: None,
                },
                purpose,
            );
        }
        self.spell_total_fundable_for_purpose(actor, card, cost, None, definition, purpose)
    }
    pub(super) fn spell_can_fund_total(
        &self,
        actor: Player,
        card: CardId,
        cost: ManaCost,
        route: Option<ForageRoute>,
    ) -> bool {
        self.spell_can_fund_total_for_definition(
            actor,
            card,
            cost,
            route,
            self.effective_spell_card(card),
        )
    }
    pub(super) fn spell_can_fund_total_for_definition(
        &self,
        actor: Player,
        card: CardId,
        cost: ManaCost,
        route: Option<ForageRoute>,
        definition: Card,
    ) -> bool {
        self.spell_can_fund_total_at_value(actor, card, cost, route, definition, None)
    }
    pub(super) fn spell_can_fund_total_at_value(
        &self,
        actor: Player,
        card: CardId,
        cost: ManaCost,
        route: Option<ForageRoute>,
        definition: Card,
        mana_value: Option<u64>,
    ) -> bool {
        let mut purpose = self.spell_mana_purpose_for_card(actor, card, definition);
        if let (mana_lots::Purpose::Spell(source), Some(value)) = (&mut purpose, mana_value) {
            source.mana_value = value;
        }
        self.spell_total_fundable_for_purpose(actor, card, cost, route, definition, purpose)
    }

    pub(super) fn announcement_spell_total_fundable(
        &self,
        a: &Announcement,
        cost: ManaCost,
        route: Option<ForageRoute>,
    ) -> bool {
        let Some(source) = a.item.source else {
            return false;
        };
        self.spell_total_fundable_for_purpose(
            a.item.controller,
            source.id,
            cost,
            route,
            source.card,
            self.purpose_for_item(&a.item),
        )
    }

    fn spell_total_fundable_for_purpose(
        &self,
        actor: Player,
        card: CardId,
        cost: ManaCost,
        route: Option<ForageRoute>,
        definition: Card,
        purpose: mana_lots::Purpose,
    ) -> bool {
        if let mana_lots::Purpose::Spell(spell) = purpose
            && !self.spell_kind_and_value_allowed(actor, spell.kinds, spell.mana_value)
        {
            return false;
        }
        let base = FundingGoal {
            actor,
            required: cost.colored,
            generic: cost.generic,
            source: None,
            reserve: None,
        };
        if let Some(spec) = definition.additional_cost()
            && let Some(unit) = spec.kind.generic_reduction_per_card()
        {
            return (0..=self.cost_discount_limit(spec.kind, actor, card)).any(|count| {
                let mut goal = base.clone();
                goal.generic = goal.generic.saturating_sub(count.saturating_mul(unit));
                self.preview_optional_cast_costs(
                    goal,
                    purpose,
                    self.object_ref(card),
                    spec.kind
                        .declared_discount_cost(count)
                        .map(|kind| AdditionalCost { kind, ..spec }),
                    None,
                    &[],
                    false,
                    &[],
                    &[CastCostClause::Mana],
                )
                .or_rollback("a declared discount always previews an ordered mana cost")
            });
        }
        if let Some(result) = self.preview_optional_cast_costs(
            base.clone(),
            purpose,
            self.object_ref(card),
            definition.additional_cost(),
            route,
            &[],
            false,
            &[],
            &[],
        ) {
            return result;
        }
        if matches!(purpose, mana_lots::Purpose::Spell(spell) if convoke::spell_potential(self, &spell))
        {
            return self.can_fund_convoke_for(base, purpose);
        }
        if improvise::potential(self, definition) {
            return self.can_fund_contributions_for(base, purpose, false);
        }
        if definition
            .additional_cost()
            .is_some_and(|s| matches!(s.kind, EffectChoiceKind::OptionalBeholdType(_)))
        {
            return self.can_fund_for(base, purpose);
        }
        let Some(spec) = definition.additional_cost() else {
            return self.can_fund_for(base, purpose);
        };
        if spec.kind.variable_cost_minimum().is_some() {
            return self.variable_cost_group_fundable(
                base,
                purpose,
                spec,
                self.object_ref(card),
                &[],
                false,
            );
        }
        if matches!(
            spec.kind.payment_kind(),
            EffectChoiceKind::BeholdMany(_)
                | EffectChoiceKind::TapPermanents(_)
                | EffectChoiceKind::ExileSourceAndOtherPermanents { .. }
                | EffectChoiceKind::ExileGraveyardCards(_)
                | EffectChoiceKind::ExileHandCardsOfColor { .. }
                | EffectChoiceKind::DiscardCards(_)
                | EffectChoiceKind::DiscardXCards(Some(_))
                | EffectChoiceKind::ExileGraveyardRange { .. }
                | EffectChoiceKind::ExileGraveyardSymbols { .. }
                | EffectChoiceKind::SacrificePermanents(_)
                | EffectChoiceKind::ReturnSnowLands(_)
                | EffectChoiceKind::ReturnBasicLands(_)
                | EffectChoiceKind::ReturnLands(_)
        ) {
            return self.group_cost_fundable(base, purpose, spec, self.object_ref(card), &[]);
        }
        if forage::is_forage_cost(spec) {
            return if route == Some(ForageRoute::Black) {
                self.can_fund_for(base, purpose)
            } else {
                self.forage_cost_fundable_for(base, spec, route, purpose)
            };
        }
        self.state.objects.iter().enumerate().any(|(id, _)| {
            let object = self.object_ref(id as CardId);
            self.additional_reservation_candidate(spec, actor, self.object_ref(card), object)
                && self.can_fund_for(
                    FundingGoal {
                        reserve: Some((object, spec)),
                        ..base.clone()
                    },
                    purpose,
                )
        })
    }
    pub(super) fn cost_discount_limit(
        &self,
        kind: EffectChoiceKind,
        actor: Player,
        source: CardId,
    ) -> u32 {
        // Only actual objects in the requested zone can pay. The same
        // bound applies when projecting the simultaneous departure.
        let limit = funding::cast_cost_planning::MAX_DEPARTURES;
        if let EffectChoiceKind::ExileHandForGenericReduction(_) = kind {
            let hand = self
                .state
                .objects
                .iter()
                .enumerate()
                .filter(|(id, object)| {
                    *id != source as usize
                        && object.owner == actor
                        && object.zone == Zone::Hand
                        && object.is_card()
                })
                .count();
            return hand.min(limit) as u32;
        }
        let battlefield = self
            .state
            .objects
            .iter()
            .filter(|object| object.zone == Zone::Battlefield)
            .count();
        battlefield.min(limit) as u32
    }

    pub(super) fn group_cost_fundable(
        &self,
        goal: FundingGoal,
        purpose: mana_lots::Purpose,
        spec: AdditionalCost,
        source: ObjectRef,
        chosen: &[ObjectRef],
    ) -> bool {
        if matches!(
            spec.kind.payment_kind(),
            EffectChoiceKind::ExileGraveyardSymbols { .. }
        ) {
            return self.can_fund_symbol_cost_group(goal, purpose, spec, source, chosen);
        }
        if matches!(
            spec.kind.payment_kind(),
            EffectChoiceKind::ReturnLands(_) | EffectChoiceKind::ReturnBasicLands(_)
        ) {
            // A mana ability may spend an unselected land. Only the player's
            // chosen prefix is reserved until the cost choices are complete.
            return self.can_fund_cost_group(goal, purpose, spec, chosen);
        }
        let amount = match spec.kind.payment_kind() {
            EffectChoiceKind::ExileGraveyardCards(n) => n as usize,
            EffectChoiceKind::BeholdMany(n)
            | EffectChoiceKind::ExileSourceAndOtherPermanents { count: n, .. } => usize::from(n),
            kind @ (EffectChoiceKind::DiscardCards(_)
            | EffectChoiceKind::DiscardXCards(Some(_))) => match kind.discard_group_size() {
                Some(value) => value,
                None => return false,
            },
            EffectChoiceKind::TapPermanents(n)
            | EffectChoiceKind::SacrificePermanents(n)
            | EffectChoiceKind::ReturnSnowLands(n)
            | EffectChoiceKind::ReturnBasicLands(n)
            | EffectChoiceKind::ReturnLands(n)
            | EffectChoiceKind::ExileHandCardsOfColor { count: n, .. } => n as usize,
            _ => unreachable!("group cost"),
        };
        // One current-state witness. Only the player may try other material
        // choices. Never permute a mandatory prefix.
        if chosen.len() > amount
            || !named_exile_group_matches(self, spec.kind, chosen)
            || !discard_group_matches(self, spec.kind, chosen)
        {
            return false;
        }
        let mut group = chosen.to_vec();
        let mut used = legality_work::table(false, self.state.objects.len());
        for r in chosen {
            if std::mem::replace(&mut used[r.card as usize], true) {
                return false;
            }
        }
        for (id, taken) in used.into_iter().enumerate() {
            if group.len() == amount {
                break;
            }
            if taken {
                continue;
            }
            let r = self.object_ref(id as CardId);
            if !self.additional_reservation_candidate(spec, goal.actor, source, r)
                || matches!(spec.kind.payment_kind(), EffectChoiceKind::TapPermanents(_))
                    && tap_cost_reserves_source(&goal, r)
            {
                continue;
            }
            group.push(r);
            if !named_exile_group_matches(self, spec.kind, &group)
                || !discard_group_matches(self, spec.kind, &group)
            {
                group.pop();
            }
        }
        group.len() == amount && self.can_fund_cost_group(goal, purpose, spec, &group)
    }

    pub(super) fn different_name_sacrifice_fundable(
        &self,
        goal: FundingGoal,
        spec: AdditionalCost,
        amount: u16,
        chosen: &[ObjectRef],
    ) -> bool {
        let source = match goal.source.as_ref() {
            Some(value) => value,
            None => return false,
        }
        .0;
        let mut selected = Vec::with_capacity(usize::from(amount).min(self.state.objects.len()));
        let mut used = legality_work::table(false, self.state.objects.len());
        // Keys are parts of printed names in the fixed catalogue. The tree
        // depth is bounded independently of the number of objects in play.
        let mut names = std::collections::BTreeSet::new();
        let supplied = chosen.iter().copied().map(|r| (r, true));
        let candidates =
            (0..self.state.objects.len()).map(|i| (self.object_ref(i as CardId), false));
        for (object, fixed) in supplied.chain(candidates) {
            if selected.len() == usize::from(amount) {
                break;
            }
            let name = ability_world::CharacteristicWorld::name(self, object.card);
            let keys = name
                .split(" // ")
                .filter(|part| !part.is_empty())
                .map(crate::card_names::comparison_key);
            if std::mem::replace(&mut used[object.card as usize], true)
                || !self.additional_reservation_candidate(spec, goal.actor, source, object)
                || keys.clone().any(|part| names.contains(part))
            {
                if fixed {
                    return false;
                }
                continue;
            }
            names.extend(keys);
            selected.push(object);
        }
        selected.len() == usize::from(amount)
            && chosen.len() <= selected.len()
            && self.can_fund_sacrifice_group(goal, spec, &selected)
    }
    pub(super) fn activation_can_fund(
        &self,
        goal: FundingGoal,
        spec: Option<AdditionalCost>,
    ) -> bool {
        let Some(spec) = spec else {
            return self.can_fund(goal);
        };
        if matches!(spec.kind.payment_kind(), EffectChoiceKind::BlightCost(_)) {
            return self.preview_blight_activation(goal, spec);
        }
        if matches!(
            spec.kind,
            EffectChoiceKind::SacrificeAndDiscardCard
                | EffectChoiceKind::MillAndDiscard(_)
                | EffectChoiceKind::MillCards(_)
                | EffectChoiceKind::SacrificePermanentsAndDiscardNamed { .. }
                | EffectChoiceKind::ReturnTappedCreature
                | EffectChoiceKind::UntapCreatures(_)
                | EffectChoiceKind::ProcessExiled
        ) || spec.kind.additional_life_payment().is_some()
        {
            return self.preview_ordered_activation_cost(goal, spec, false);
        }
        if spec.kind == EffectChoiceKind::DiscardXCards(None) {
            return self.can_fund(goal); // X = 0 is a legal declaration.
        }
        if spec.kind == EffectChoiceKind::DiscardHand {
            // Mana abilities run before the whole-hand payment, so no current
            // card is reserved: even an empty resulting hand is payable.
            return self.can_fund(goal);
        }
        if spec.kind.variable_cost_minimum().is_some() {
            let source = match goal.source.as_ref() {
                Some(value) => value,
                None => return false,
            }
            .0;
            let current = self.state.announcing.as_ref().filter(|a| {
                !a.additional_paid
                    && a.item.controller == goal.actor
                    && a.item.source.is_some_and(|s| s.object == source)
                    && goal
                        .source
                        .as_ref()
                        .is_some_and(|(_, index, _, definition, ..)| {
                            a.item.kind == StackKind::ActivatedAbility { ability: *index }
                                && a.item.source.is_some_and(|s| s.card == *definition)
                        })
            });
            let selected = current
                .and_then(|a| a.additional_group.as_deref())
                .map_or(&[][..], |rows| rows.as_slice());
            return self.variable_cost_group_fundable(
                goal.clone(),
                self.funding_purpose(&goal),
                spec,
                source,
                selected,
                current.is_some_and(|a| a.additional_group_complete),
            );
        }
        if spec.kind.craft_materials().is_some() {
            return self.preview_ordered_activation_cost(goal, spec, true);
        }
        let source = match goal.source.as_ref() {
            Some(value) => value,
            None => return false,
        }
        .0;
        if spec.kind.counter_requirement(Some(source)).is_some() {
            let purpose = self.funding_purpose(&goal);
            let selected = self
                .state
                .announcing
                .as_ref()
                .filter(|a| {
                    a.item
                        .source
                        .is_some_and(|identity| identity.object == source)
                        && a.item.controller == goal.actor
                })
                .and_then(|a| a.creature_counter_cost.as_deref())
                .map_or(&[][..], |rows| rows.as_slice());
            return self.counter_cost_fundable(goal, purpose, spec, selected);
        }
        if matches!(
            spec.kind.payment_kind(),
            EffectChoiceKind::BeholdMany(_)
                | EffectChoiceKind::TapPermanents(_)
                | EffectChoiceKind::ExileSourceAndOtherPermanents { .. }
                | EffectChoiceKind::ExileGraveyardCards(_)
                | EffectChoiceKind::ExileHandCardsOfColor { .. }
                | EffectChoiceKind::DiscardCards(_)
                | EffectChoiceKind::DiscardXCards(Some(_))
                | EffectChoiceKind::ExileGraveyardRange { .. }
                | EffectChoiceKind::ExileGraveyardSymbols { .. }
                | EffectChoiceKind::SacrificePermanents(_)
                | EffectChoiceKind::ReturnSnowLands(_)
                | EffectChoiceKind::ReturnBasicLands(_)
                | EffectChoiceKind::ReturnLands(_)
        ) {
            let purpose = self.funding_purpose(&goal);
            return self.group_cost_fundable(goal, purpose, spec, source, &[]);
        }
        if let EffectChoiceKind::SacrificeDifferentNames(amount) = spec.kind.payment_kind() {
            return self.different_name_sacrifice_fundable(goal, spec, amount, &[]);
        }
        if evidence::threshold(spec).is_some() {
            return self.preview_ordered_activation_cost(goal, spec, false);
        }
        if forage::is_forage_cost(spec) {
            return self.forage_cost_fundable(goal, spec, None);
        }
        self.state.objects.iter().enumerate().any(|(id, _)| {
            let object = self.object_ref(id as CardId);
            self.additional_candidate_for_funding(spec, goal.actor, source, object)
                && self.can_fund(FundingGoal {
                    reserve: Some((object, spec)),
                    ..goal.clone()
                })
        })
    }
    pub(super) fn visit_independent_sacrifice_count_choices(
        &self,
        proposed: Option<&Action>,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> Option<bool> {
        let a = self.state.announcing.as_ref()?;
        let source = a.item.source?.object;
        let spec = a.additional_cost()?;
        let EffectChoiceKind::SacrificePermanents(amount) = spec.kind.payment_kind() else {
            return None;
        };
        let selected = a
            .additional_group
            .as_deref()
            .map_or(&[][..], |group| group.as_slice());
        // Fixed sacrifice activations with no other source payments have the
        // same completion for every legal next pick when none of the creatures
        // can affect how the mana is produced. Keep exact projection otherwise.
        let fixed = if let StackKind::ActivatedAbility { ability } = a.item.kind
            && a.cast_costs.is_none()
            && a.activation_cost_route == ActivationCostRoute::Printed
            && a.item.borrowed_slot.is_none()
            && matches!(
                spec.kind,
                EffectChoiceKind::FilteredCost { .. } | EffectChoiceKind::SacrificePermanents(_)
            ) {
            let cost = a.item.source?.card.activation(ability).cost;
            cost == ActivationCost {
                generic: cost.generic,
                colored: cost.colored,
                mana_component: cost.mana_component,
                additional: Some(spec),
                ..ActivationCost::ZERO
            } && self.sacrifice_count_group_preserves_mana(a, spec.filter)
        } else {
            false
        };
        let independent = if fixed {
            true
        } else {
            let filter = a.sacrifice_count_x_filter()?;
            let costs = a.cast_costs.as_ref()?;
            let unpaid = || {
                legality_work::rows(&costs.clauses)
                    .iter()
                    .filter(|row| !row.paid)
            };
            unpaid().all(|row| row.clause == CastCostClause::Additional)
                || (unpaid().all(|row| {
                    matches!(
                        row.clause,
                        CastCostClause::Mana | CastCostClause::Additional
                    )
                }) && self.sacrifice_count_group_preserves_mana(a, filter))
        };
        let funded = || {
            if fixed {
                self.group_cost_fundable(
                    self.funding_goal(a),
                    self.purpose_for_item(&a.item),
                    spec,
                    source,
                    selected,
                )
            } else {
                self.cast_cost_group_fundable(selected, false)
            }
        };
        if selected.len() >= amount as usize {
            return Some(false);
        }
        // The payment world does not change during this visit. Cache the
        // sacrifice prohibitions by controller and cohort across all materials.
        let query = self.characteristic_query();
        let valid = |object| {
            self.additional_candidate_in_world(
                &query,
                spec,
                a.item.controller,
                source,
                object,
                CandidatePurpose::Announcement,
            )
        };
        if let Some(action) = proposed {
            return Some(matches!(action, Action::ChooseAdditionalCost { object }
                if (object.card as usize) < self.state.objects.len()
                    && !legality_work::rows(selected).contains(object)
                    && (if independent {
                        valid(*object) && funded()
                    } else {
                        self.additional_choice_available(*object)
                    })
                    && emit(Action::ChooseAdditionalCost { object: *object })));
        }
        if independent && !funded() {
            return Some(false);
        }
        let selected = linear::IdSet::objects(selected);
        let mut projections = 0;
        Some(self.state.objects.rows().enumerate().any(|(id, object)| {
            if object.zone != Zone::Battlefield || object.controller != a.item.controller {
                return false;
            }
            let object = self.object_ref(id as CardId);
            if selected.contains(linear::identity(Some(object))) {
                return false;
            }
            let legal = if independent {
                valid(object)
            } else {
                if !self.additional_candidate_for_funding(spec, a.item.controller, source, object) {
                    return false;
                }
                if projections == MAX_COST_GROUP_PROJECTIONS {
                    legality_work::remaining_actions_manual();
                }
                projections += 1;
                self.additional_choice_available(object)
            };
            legal && emit(Action::ChooseAdditionalCost { object })
        }))
    }

    pub(super) fn visit_cast_material_choices(
        &self,
        proposed: Option<&Action>,
        emit: &mut dyn FnMut(Action) -> bool,
    ) -> Option<bool> {
        let a = self.state.announcing.as_ref()?;
        let (spec, zone, amount) = a.exact_cast_material_group()?;
        let source = a.item.source?.object;
        let costs = a.cast_costs.as_ref()?;
        let selected = a
            .additional_group
            .as_deref()
            .map_or(&[][..], |group| group.as_slice());
        if selected.len() >= amount {
            return Some(false);
        }
        // Once mana abilities are closed, tapping or discarding one of these
        // interchangeable objects does not change the locked price or pool.
        // A contributor or another unpaid material clause can still compete.
        let independent = costs.mana_closed
            && legality_work::rows(&costs.clauses)
                .iter()
                .filter(|row| !row.paid)
                .all(|row| {
                    row.clause == CastCostClause::Additional
                        || row.clause == CastCostClause::Mana
                            && a.tap_payment().is_none()
                            && !convoke::item_cost_potential(self, &a.item)
                            && !delve::item_potential(self, &a.item)
                });
        let actor = a.item.controller;
        let query = self.characteristic_query();
        let eligible = |object: ObjectRef| {
            self.state
                .objects
                .get(object.card as usize)
                .is_some_and(|live| {
                    live.zone == zone
                        && (if zone == Zone::Hand {
                            live.owner
                        } else {
                            live.controller
                        }) == actor
                        && self.additional_candidate_in_world(
                            &query,
                            spec,
                            actor,
                            source,
                            object,
                            CandidatePurpose::Announcement,
                        )
                })
        };
        if let Some(action) = proposed {
            return Some(matches!(action, Action::ChooseAdditionalCost { object }
                if eligible(*object)
                    && !legality_work::rows(selected).contains(object)
                    && (if independent {
                        self.cast_cost_group_fundable(selected, false)
                    } else {
                        self.additional_choice_available(*object)
                    })
                    && emit(Action::ChooseAdditionalCost { object: *object })));
        }
        if independent && !self.cast_cost_group_fundable(selected, false) {
            return Some(false);
        }
        let selected = linear::IdSet::objects(selected);
        let mut projections = 0;
        Some(self.state.objects.rows().enumerate().any(|(id, _)| {
            let object = self.object_ref(id as CardId);
            if selected.contains(linear::identity(Some(object))) || !eligible(object) {
                return false;
            }
            if !independent {
                if projections == MAX_COST_GROUP_PROJECTIONS {
                    legality_work::remaining_actions_manual();
                }
                projections += 1;
                if !self.additional_choice_available(object) {
                    return false;
                }
            }
            emit(Action::ChooseAdditionalCost { object })
        }))
    }

    pub(super) fn additional_choice_available(&self, object: ObjectRef) -> bool {
        #[cfg(feature = "test-support")]
        legality_work::choice_check();
        let Some(a) = self.state.announcing.as_ref() else {
            return false;
        };
        let Some(spec) = a.additional_cost() else {
            return false;
        };
        if matches!(spec.kind, EffectChoiceKind::UntapCreatures(_)) {
            // Mana and the source tap are committed. Every distinct eligible
            // object extends this group, with no further resource decisions.
            return a
                .additional_group
                .as_ref()
                .is_none_or(|group| !legality_work::rows(group).contains(&object))
                && self.additional_candidate(
                    spec,
                    a.item.controller,
                    match a.item.source {
                        Some(value) => value,
                        None => return false,
                    }
                    .object,
                    object,
                );
        }
        if spec.kind.variable_cost_minimum().is_some() {
            return self.variable_cost_candidate_available(a, spec, object);
        }
        if self.cast_costs_mana_paid() {
            if !self.additional_candidate(
                spec,
                a.item.controller,
                match a.item.source {
                    Some(value) => value,
                    None => return false,
                }
                .object,
                object,
            ) {
                return false;
            }
            if spec.kind.craft_materials().is_some()
                || matches!(
                    spec.kind.payment_kind(),
                    EffectChoiceKind::BeholdMany(_)
                        | EffectChoiceKind::TapPermanents(_)
                        | EffectChoiceKind::ExileSourceAndOtherPermanents { .. }
                        | EffectChoiceKind::ExileGraveyardCards(_)
                        | EffectChoiceKind::ExileHandCardsOfColor { .. }
                        | EffectChoiceKind::DiscardCards(_)
                        | EffectChoiceKind::DiscardXCards(Some(_))
                        | EffectChoiceKind::ExileGraveyardRange { .. }
                        | EffectChoiceKind::ExileGraveyardSymbols { .. }
                        | EffectChoiceKind::ExileCraftNonlands(_)
                        | EffectChoiceKind::SacrificeDifferentNames(_)
                        | EffectChoiceKind::SacrificePermanents(_)
                        | EffectChoiceKind::ReturnSnowLands(_)
                        | EffectChoiceKind::ReturnBasicLands(_)
                        | EffectChoiceKind::ReturnLands(_)
                )
            {
                let mut selected = a.additional_group.as_deref().cloned().unwrap_or_default();
                if legality_work::rows(&selected).contains(&object) {
                    return false;
                }
                if matches!(
                    spec.kind.payment_kind(),
                    EffectChoiceKind::SacrificeDifferentNames(_)
                ) && selected.iter().any(|r| {
                    crate::card_names::same_name(
                        self.object_name(r.card),
                        self.object_name(object.card),
                    )
                }) {
                    return false;
                }
                selected.push(object);
                return self.cast_cost_group_fundable(&selected, false);
            }
            return self.cast_cost_object_fundable(object);
        }
        if let EffectChoiceKind::SacrificeDifferentNames(amount) = spec.kind.payment_kind() {
            let mut selected = a
                .additional_group
                .as_ref()
                .map_or_else(Vec::new, |g| g.to_vec());
            if legality_work::rows(&selected).contains(&object)
                || selected.iter().any(|r| {
                    crate::card_names::same_name(
                        self.object_view(r.card).name(),
                        self.object_view(object.card).name(),
                    )
                })
                || !self.additional_reservation_candidate(
                    spec,
                    a.item.controller,
                    match a.item.source {
                        Some(value) => value,
                        None => return false,
                    }
                    .object,
                    object,
                )
            {
                return false;
            }
            selected.push(object);
            return self.different_name_sacrifice_fundable(
                self.funding_goal(a),
                spec,
                amount,
                &selected,
            );
        }
        if matches!(
            spec.kind.payment_kind(),
            EffectChoiceKind::BeholdMany(_)
                | EffectChoiceKind::TapPermanents(_)
                | EffectChoiceKind::ExileSourceAndOtherPermanents { .. }
                | EffectChoiceKind::ExileGraveyardCards(_)
                | EffectChoiceKind::ExileHandCardsOfColor { .. }
                | EffectChoiceKind::DiscardCards(_)
                | EffectChoiceKind::DiscardXCards(Some(_))
                | EffectChoiceKind::ExileGraveyardRange { .. }
                | EffectChoiceKind::ExileGraveyardSymbols { .. }
                | EffectChoiceKind::SacrificePermanents(_)
                | EffectChoiceKind::ReturnSnowLands(_)
                | EffectChoiceKind::ReturnBasicLands(_)
                | EffectChoiceKind::ReturnLands(_)
        ) {
            let mut selected = a
                .additional_group
                .as_ref()
                .map_or_else(Vec::new, |g| g.to_vec());
            if legality_work::rows(&selected).contains(&object)
                || !self.additional_reservation_candidate(
                    spec,
                    a.item.controller,
                    match a.item.source {
                        Some(value) => value,
                        None => return false,
                    }
                    .object,
                    object,
                )
                || (matches!(spec.kind.payment_kind(), EffectChoiceKind::TapPermanents(_))
                    && tap_cost_reserves_source(&self.funding_goal(a), object))
            {
                return false;
            }
            selected.push(object);
            return self.group_cost_fundable(
                self.funding_goal(a),
                self.purpose_for_item(&a.item),
                spec,
                match a.item.source {
                    Some(value) => value,
                    None => return false,
                }
                .object,
                &selected,
            );
        }
        if !self.additional_candidate_for_funding(
            spec,
            a.item.controller,
            match a.item.source {
                Some(value) => value,
                None => return false,
            }
            .object,
            object,
        ) {
            return false;
        }
        let mut goal = self.funding_goal(a);
        goal.reserve = Some((object, spec));
        self.can_fund(goal)
    }
    pub(super) fn additional_life_available(&self) -> bool {
        let Some(a) = self.state.announcing.as_ref() else {
            return false;
        };
        let Some(amount) = a
            .additional_cost()
            .and_then(|cost| cost.kind.additional_life_payment())
        else {
            return false;
        };
        if amount > 0 && self.state.players[a.item.controller.index()].life < i128::from(amount) {
            return false;
        }
        self.additional_life_route_fundable(a)
    }
    pub(super) fn choose_additional_life(&mut self) {
        let a = self.state.active_announcement_mut();
        a.additional_life = true;
        self.state.pending = Pending::PayCosts {
            player: a.item.controller,
        };
        self.resume_cast_cost_selection();
    }
    pub(super) fn choose_additional_cost(&mut self, object: ObjectRef) {
        let a = self.state.active_announcement_mut();
        if let Some(AdditionalCost {
            kind: EffectChoiceKind::UntapCreatures(amount),
            ..
        }) = a.additional_cost()
        {
            let group = a.additional_group.get_or_insert_default();
            group.push(object);
            if group.len() == usize::from(amount.get()) {
                let mut a = self
                    .state
                    .announcing
                    .take()
                    .or_rollback("active announcement");
                let ids: Vec<_> = a
                    .additional_group
                    .as_deref()
                    .or_rollback("additional cost group")
                    .iter()
                    .map(|object| object.card)
                    .collect();
                self.untap_objects(&ids, UntapCause::Effect);
                a.additional_paid = true;
                self.finish_paid_announcement(a);
            }
            return;
        }
        if a.additional_cost()
            .is_some_and(|spec| spec.kind.variable_cost_minimum().is_some())
        {
            a.additional_group.get_or_insert_default().push(object);
            return;
        }
        if let Some(materials) = a
            .additional_cost()
            .or_rollback("additional cost")
            .kind
            .craft_materials()
        {
            let group = a.additional_group.get_or_insert_default();
            group.push(object);
            if materials.maximum() != Some(group.len()) {
                return;
            }
            a.additional_group_complete = true;
            a.additional = Some(object);
            self.state.pending = Pending::PayCosts {
                player: a.item.controller,
            };
            self.resume_cast_cost_selection();
            return;
        }
        if matches!(
            a.additional_cost().or_rollback("additional cost").kind,
            EffectChoiceKind::ExileGraveyardSymbols { .. }
        ) {
            a.additional_group.get_or_insert_default().push(object);
            return;
        }
        let group_amount = match a
            .additional_cost()
            .or_rollback("additional cost")
            .kind
            .payment_kind()
        {
            EffectChoiceKind::BeholdMany(n)
            | EffectChoiceKind::ExileSourceAndOtherPermanents { count: n, .. }
            | EffectChoiceKind::SacrificeDifferentNames(n) => Some(usize::from(n)),
            EffectChoiceKind::ExileGraveyardCards(n) => Some(n as usize),
            kind @ (EffectChoiceKind::DiscardCards(_)
            | EffectChoiceKind::DiscardXCards(Some(_))) => kind.discard_group_size(),
            EffectChoiceKind::SacrificePermanents(n)
            | EffectChoiceKind::TapPermanents(n)
            | EffectChoiceKind::ReturnSnowLands(n)
            | EffectChoiceKind::ReturnBasicLands(n)
            | EffectChoiceKind::ReturnLands(n)
            | EffectChoiceKind::ExileHandCardsOfColor { count: n, .. } => Some(n as usize),
            _ => None,
        };
        if let Some(amount) = group_amount {
            let group = a.additional_group.get_or_insert_with(Box::default);
            group.push(object);
            if group.len() < amount {
                return;
            }
        }
        a.additional = Some(object);
        self.state.pending = Pending::PayCosts {
            player: a.item.controller,
        };
        self.resume_cast_cost_selection();
    }
    pub(super) fn pay_selected_creature_counters(
        &mut self,
        item: &mut SpellView,
        selected: &[(ObjectRef, CounterKind)],
    ) {
        for &(object, kind) in selected {
            self.pay_counters(object.card, &Counters::of(kind, 1));
            if matches!(item.kind, StackKind::ActivatedAbility { .. })
                && kind == CounterKind::Loyalty
            {
                item.loyalty_counters_paid = item
                    .loyalty_counters_paid
                    .checked_add(1)
                    .capacity("loyalty activation counter payment exhausted");
            }
        }
    }
    pub(super) fn capture_sacrifice_cost_cards(&self, item: &mut SpellView, events: &[ZoneChange]) {
        if !item.program().is_some_and(|(_, program)| {
            program
                .iter()
                .any(|op| matches!(op, Instruction::ScheduleStepWithTargetsAndSacrifices { .. }))
        }) {
            return;
        }
        // A single sacrifice can produce several physical cards. Follow each
        // actual result independently, even when the top component was a token.
        let payer = item.controller;
        item.set_reflexive_action_objects(
            events
                .iter()
                .filter(|event| {
                    event.sacrificed_by == Some(payer)
                        && event.moved
                        && matches!(event.destination, Zone::Graveyard | Zone::Exile)
                })
                .flat_map(ZoneChange::objects_after)
                .filter(|&object| {
                    let result = &self.state.objects[object.card as usize];
                    result.generation == object.generation
                        && result.is_card()
                        && (result.zone == Zone::Graveyard
                            || result.zone == Zone::Exile && !self.exiled_face_down(object))
                }),
        );
    }

    pub(super) fn pay_additional_cost(&mut self, a: &mut Announcement) {
        let Some(spec) = a.additional_cost() else {
            return;
        };
        if spec.kind.variable_cost_minimum().is_some() {
            self.pay_variable_additional_cost(a, spec);
            return;
        }
        if let Some(amount) = spec.kind.discard_group_size() {
            let group = a
                .additional_group
                .as_deref()
                .or_rollback("selected discard group");
            let source = a
                .item
                .source
                .or_rollback("cost has an object source")
                .object;
            assert_eq!(group.len(), amount);
            let mut used = linear::IdSet::default();
            assert!(legality_work::rows(group).iter().all(|&object| {
                used.insert(linear::identity(Some(object)))
                    && self.additional_candidate(spec, a.item.controller, source, object)
            }));
            assert!(discard_group_matches(self, spec.kind, group));
            let cards = group.iter().map(|object| object.card).collect::<Vec<_>>();
            let record_mana_value = matches!(spec.kind, EffectChoiceKind::DiscardXCards(_));
            a.item.paid_additional_cost = Some(Box::new(self.discard_cost_batch(
                &cards,
                record_mana_value,
                records_discarded_creature_types(&a.item),
            )));
            a.additional_paid = true;
            return;
        }
        if spec.kind == EffectChoiceKind::DiscardRandomCard {
            let mut cards = Vec::with_capacity(1);
            self.select_random_hand_cards(a.item.controller, 1, &mut cards);
            cards
                .first()
                .or_rollback("random discard requires a card in hand");
            a.item.paid_additional_cost = Some(Box::new(self.discard_cost_batch(
                &cards,
                false,
                records_discarded_creature_types(&a.item),
            )));
            a.additional_paid = true;
            return;
        }
        if spec.kind == EffectChoiceKind::DiscardHand {
            let hand = self
                .state
                .objects
                .iter()
                .enumerate()
                .filter_map(|(id, object)| {
                    (object.zone == Zone::Hand
                        && object.owner == a.item.controller
                        && object.is_card())
                    .then_some(id as CardId)
                })
                .collect::<Vec<_>>();
            self.discard_batch(&hand, None);
            a.additional_paid = true;
            return;
        }
        // The local announcement is outside State while an external cost commits.
        // Preserve its actual pre-departure source, not a borrowed definition.
        if matches!(a.item.kind, StackKind::ActivatedAbility { .. })
            && self.on_battlefield(
                a.item
                    .source
                    .or_rollback("cost announcement has object source")
                    .object
                    .card,
            )
            && self.object_ref(
                a.item
                    .source
                    .or_rollback("cost announcement has object source")
                    .object
                    .card,
            ) == a
                .item
                .source
                .or_rollback("cost announcement has object source")
                .object
        {
            a.item
                .source
                .as_mut()
                .or_rollback("activated ability source exists")
                .facts = DamageFacts::from_view(
                &self.object_view(
                    a.item
                        .source
                        .or_rollback("cost announcement has object source")
                        .object
                        .card,
                ),
            );
        }
        if let EffectChoiceKind::BeholdMany(amount) = spec.kind {
            let group = a
                .additional_group
                .as_deref()
                .or_rollback("selected behold group");
            assert_eq!(group.len(), usize::from(amount));
            for &object in group {
                assert!(self.additional_candidate(
                    spec,
                    a.item.controller,
                    a.item.source.or_rollback("additional cost source").object,
                    object
                ));
                if self.state.objects[object.card as usize].zone == Zone::Hand {
                    self.remember_public_hand(object);
                }
            }
            a.additional_paid = true;
            return;
        }
        if let Some(materials) = spec.kind.craft_materials() {
            let selected = a.additional_group.as_deref().map_or_else(
                || a.additional.into_iter().collect(),
                |group| group.to_vec(),
            );
            assert!(materials.accepts(selected.len()));
            let source = a.item.source.or_rollback("craft source").object;
            assert!(selected.iter().all(|&object| self.additional_candidate(
                spec,
                a.item.controller,
                source,
                object
            )));
            assert!(craft::material_group_matches(self, materials, &selected));
            let events = self.move_objects_raw(
                &selected
                    .iter()
                    .map(|object| object.card)
                    .collect::<Vec<_>>(),
                Zone::Exile,
            );
            a.item.craft_materials = Some(Box::new(
                events
                    .iter()
                    .filter(|event| event.moved && event.destination == Zone::Exile)
                    .flat_map(ZoneChange::objects_after)
                    .filter(|object| {
                        self.object_ref(object.card) == *object
                            && self.state.objects[object.card as usize].zone == Zone::Exile
                            && self.state.objects[object.card as usize].is_card()
                    })
                    .collect(),
            ));
            let craft_payer = a.ordered_craft().then_some(a.item.controller);
            self.finish_zone_events_with_craft(&events, &[], craft_payer);
            a.additional_paid = true;
            return;
        }
        if let EffectChoiceKind::ExileGraveyardSymbols { color, minimum } = spec.kind.payment_kind()
        {
            let group = a
                .additional_group
                .as_deref()
                .or_rollback("additional cost group");
            assert!(self.graveyard_symbol_total(group, color) >= u128::from(minimum));
            assert!(group.iter().all(|&r| {
                self.additional_candidate(
                    spec,
                    a.item.controller,
                    a.item
                        .source
                        .or_rollback("cost announcement has object source")
                        .object,
                    r,
                )
            }));
            let events = self.move_objects_raw(
                &group.iter().map(|r| r.card).collect::<Vec<_>>(),
                Zone::Exile,
            );
            a.item.exiled_symbol_cards = Some(Box::new(
                events
                    .iter()
                    .filter(|e| e.moved && e.destination == Zone::Exile)
                    .map(|e| e.after)
                    .collect(),
            ));
            self.finish_zone_events(&events, &[]);
            a.additional_paid = true;
            return;
        }
        if let Some(requirement) = spec
            .kind
            .counter_requirement(a.item.source.map(|source| source.object))
        {
            let selected = a
                .creature_counter_cost
                .as_ref()
                .or_rollback("creature counter cost");
            assert_eq!(selected.len(), requirement.amount as usize);
            assert!(selected.iter().all(|&(object, kind)| {
                requirement.kind.is_none_or(|expected| expected == kind)
                    && counter_cost_bearer(self, a.item.controller, object, requirement)
            }));
            if let StackKind::ActivatedAbility { ability } = a.item.kind
                && let Some(source) = a.item.source
                && activations::tap_before_single_counter_cost(source.card.activation(ability))
            {
                // The selected counter may supply the haste needed for the tap.
                self.tap_objects_as(a.item.controller, &[source.id]);
            }
            self.pay_selected_creature_counters(&mut a.item, selected);
            a.additional_paid = true;
            return;
        }
        if let Some((amount, land_filter)) = spec.kind.return_land_group() {
            let group = a
                .additional_group
                .as_deref()
                .or_rollback("selected lands for return");
            assert_eq!(group.len(), amount as usize);
            assert!(group.iter().enumerate().all(|(i, &object)| {
                !group[..i].contains(&object)
                    && land_return_candidate(self, a.item.controller, object, land_filter)
            }));
            let ids: Vec<_> = group.iter().map(|object| object.card).collect();
            let events = self.move_objects_raw(&ids, Zone::Hand);
            self.finish_zone_events(&events, &[]);
            a.additional_paid = true;
            return;
        }
        let sacrifice_count = match spec.kind.payment_kind() {
            EffectChoiceKind::SacrificeDifferentNames(amount) => Some(usize::from(amount)),
            EffectChoiceKind::SacrificePermanents(amount) => Some(amount as usize),
            _ => None,
        };
        if let Some(amount) = sacrifice_count {
            let group = a
                .additional_group
                .as_ref()
                .or_rollback("selected sacrifice group");
            assert_eq!(group.len(), amount);
            assert!(group.iter().all(|&r| {
                self.additional_candidate(
                    spec,
                    a.item.controller,
                    a.item
                        .source
                        .or_rollback("cost announcement has object source")
                        .object,
                    r,
                )
            }));
            let sacrifices: Vec<_> = group.iter().map(|r| (a.item.controller, r.card)).collect();
            let cause_spell_colors = self.instant_or_sorcery_colors(&a.item);
            if records_sacrifice_outcome(a) {
                let paid = self
                    .sacrifice_cost_outcome_and_power_caused_by(
                        &sacrifices,
                        None,
                        cause_spell_colors,
                        Some(&mut a.item),
                    )
                    .or_rollback("legal sacrifice group");
                a.item.paid_additional_cost = Some(Box::new(paid));
            } else if matches!(
                spec.kind.payment_kind(),
                EffectChoiceKind::SacrificePermanents(_)
            ) {
                assert!(
                    self.sacrifice_cost_batch_events_caused_by(&sacrifices, cause_spell_colors)
                        .is_some(),
                    "legal group sacrifice cost"
                );
            } else {
                self.sacrifice_payment_batch_caused_by(&sacrifices, cause_spell_colors);
            }
            a.additional_paid = true;
            return;
        }
        if let EffectChoiceKind::ExileHandCardsOfColor { count, .. } = spec.kind {
            let group = a
                .additional_group
                .as_deref()
                .or_rollback("selected hand exile cost");
            let source = a.item.source.or_rollback("spell source").object;
            assert_eq!(group.len(), count as usize);
            assert!(
                group
                    .iter()
                    .enumerate()
                    .all(|(i, &r)| !group[..i].contains(&r)
                        && self.additional_candidate(spec, a.item.controller, source, r))
            );
            a.item.paid_additional_cost = Some(Box::new(self.pay_exile_cost_group(a, group, None)));
            a.additional_paid = true;
            return;
        }
        let exile_count = match spec.kind.payment_kind() {
            EffectChoiceKind::ExileGraveyardCards(count) => Some(count),
            EffectChoiceKind::ExileSourceAndOtherPermanents { count, .. } => Some(u32::from(count)),
            _ => None,
        };
        if let Some(amount) = exile_count {
            let group = a
                .additional_group
                .as_ref()
                .or_rollback("selected exile group");
            let source = a
                .item
                .source
                .or_rollback("cost has an object source")
                .object;
            assert_eq!(group.len(), amount as usize);
            let mut used = linear::IdSet::default();
            assert!(legality_work::rows(group).iter().all(|&r| {
                used.insert(linear::identity(Some(r)))
                    && self.additional_candidate(spec, a.item.controller, source, r)
            }));
            assert!(named_exile_group_matches(self, spec.kind, group));
            let mut cards = group.iter().map(|r| r.card).collect::<Vec<_>>();
            if matches!(spec.kind, EffectChoiceKind::ExileSourceAndNamed { .. })
                || matches!(
                    spec.kind.payment_kind(),
                    EffectChoiceKind::ExileSourceAndOtherPermanents { .. }
                )
            {
                self.refresh_local_source_quantities(&mut a.item);
                cards.insert(0, source.card);
            }
            let events = self.move_objects_raw(&cards, Zone::Exile);
            if matches!(
                spec.kind,
                EffectChoiceKind::ExileGraveyardLinkedPositiveX(Some(_))
            ) {
                self.remember_linked_exile_events(&a.item, &events);
            }
            if matches!(
                spec.kind.payment_kind(),
                EffectChoiceKind::ExileSourceAndOtherPermanents { .. }
            ) {
                let include_source =
                    matches!(spec.kind, EffectChoiceKind::ExileSourceAndNamedArtifacts(_));
                a.item.set_reflexive_action_objects(
                    events
                        .iter()
                        .filter(|event| {
                            (include_source || event.before.id != source.card && event.was_card)
                                && event.moved
                                && event.destination == Zone::Exile
                        })
                        .flat_map(ZoneChange::objects_after),
                );
            }
            self.finish_zone_events(&events, &[]);
            a.additional_paid = true;
            return;
        }
        if let EffectChoiceKind::TapPermanents(amount) = spec.kind.payment_kind() {
            let group = a
                .additional_group
                .as_ref()
                .or_rollback("selected tap group");
            assert_eq!(group.len(), amount as usize);
            assert!(group.iter().all(|&r| {
                !tap_cost_reserves_source(&self.funding_goal(a), r)
                    && self.additional_candidate(
                        spec,
                        a.item.controller,
                        a.item
                            .source
                            .or_rollback("cost announcement has object source")
                            .object,
                        r,
                    )
            }));
            if a.item.program().is_some_and(|(_, program)| {
                program.iter().any(|instruction| {
                    instruction.reads_amount(|value| value == AmountValue::TappedCostCreaturePower)
                        || (amount == 1
                            && matches!(
                                instruction,
                                Instruction::PutCounters {
                                    subject: crate::cards::Subject::Event,
                                    ..
                                }
                            ))
                })
            }) {
                let object = group[0];
                a.item.set_event_object(EventObjectView {
                    object,
                    facts: EventObjectFacts::CreatureComparison(
                        CreatureComparisonFacts::from_view(&self.object_view(object.card)),
                    ),
                    semantic_objects: None,
                    conniver_creature: None,
                    subtype_lki: None,
                });
            }
            self.tap_objects_as(
                a.item.controller,
                &group.iter().map(|r| r.card).collect::<Vec<_>>(),
            );
            a.additional_paid = true;
            return;
        }
        if evidence::threshold(spec).is_some() {
            self.pay_cast_evidence(a);
            a.additional_paid = true;
            return;
        }
        if forage::is_forage_cost(spec) {
            let selection = a.forage.as_ref().or_rollback("forage cost selected");
            if selection.route != Some(ForageRoute::Black) {
                self.commit_forage(
                    a.item.controller,
                    selection,
                    self.instant_or_sorcery_colors(&a.item),
                );
            }
            a.additional_paid = true;
            return;
        }
        if let Some(amount) = spec.kind.additional_life_payment()
            && a.additional_life
        {
            debug_assert!(life_loss::cost_payment_allowed(
                self,
                life_loss::CostKind::item(&a.item),
                i128::from(amount),
            ));
            self.pay_life_for_item(&a.item, i128::from(amount));
            a.additional_paid = true;
            return;
        }
        let object = a.additional.or_rollback("additional cost selected");
        assert!(
            self.additional_candidate(
                spec,
                a.item.controller,
                a.item
                    .source
                    .or_rollback("cost announcement has object source")
                    .object,
                object
            ),
            "unpaid additional cost"
        );
        a.additional_paid = true;
        if object
            == a.item
                .source
                .or_rollback("cost announcement has object source")
                .object
        {
            self.refresh_local_source_counter_quantities(&mut a.item);
        }
        let spec = spec.in_zone(self.state.objects[object.card as usize].zone);
        match spec.kind.payment_kind() {
            EffectChoiceKind::ChooseControlledOrWarpedCreature
            | EffectChoiceKind::ChooseControlledOrRevealCreature
            | EffectChoiceKind::RevealCreatureCard
            | EffectChoiceKind::RevealCreatureCardWithColors(_) => {
                a.item
                    .set_event_object(self.chosen_cost_power_event(object));
            }
            EffectChoiceKind::BlightCost(amount) => {
                self.blight_counters(
                    vec![(a.item.controller, object)],
                    amount,
                    false,
                    replacements::ResumeMode::CastCosts,
                );
            }
            EffectChoiceKind::Behold | EffectChoiceKind::BeholdAndExile => {
                if self.state.objects[object.card as usize].zone == Zone::Hand {
                    self.remember_public_hand(object);
                }
                if spec.kind == EffectChoiceKind::BeholdAndExile {
                    let event = self.move_object(object.card, Zone::Exile);
                    if event.moved && event.destination == Zone::Exile {
                        a.item
                            .cast
                            .as_mut()
                            .or_rollback("behold exile spell receipt")
                            .behold_exiled = Some(event.after);
                    }
                }
            }
            EffectChoiceKind::Blight(_)
            | EffectChoiceKind::BlightXCost
            | EffectChoiceKind::Cipher { .. }
            | EffectChoiceKind::DrawChosenCreatureToxic
            | EffectChoiceKind::GrowEquippedOrControlledNamedByHand(_)
            | EffectChoiceKind::UnattachEquipmentTapBearer(_)
            | EffectChoiceKind::KeepSharedCreatureTypes
            | EffectChoiceKind::DeployFromHandOrGraveyard { .. }
            | EffectChoiceKind::DeployFromHandOrGraveyardAtMost { .. }
            | EffectChoiceKind::DeployAttachmentToSource
            | EffectChoiceKind::GraveyardPermanentFromEachPlayer { .. }
            | EffectChoiceKind::ReturnOwnGraveyardLands
            | EffectChoiceKind::ReturnGraveyardSourceFaceUpOrDown
            | EffectChoiceKind::ExileOnePerGraveyardLinked { .. }
            | EffectChoiceKind::ShuffleFromEachGraveyard
            | EffectChoiceKind::KeepGraveyardCardsThenExileOthers
            | EffectChoiceKind::ChooseCreatureForOpponentToControl
            | EffectChoiceKind::KeepCreaturesByPowerForEachPlayer(_)
            | EffectChoiceKind::KeepOneCreatureForEachPlayerThenSacrifice
            | EffectChoiceKind::KeepOneOfKindsThenSacrificeOthers(_)
            | EffectChoiceKind::SacrificeDeclaredCombatants
            | EffectChoiceKind::SacrificeCurrentCombatant
            | EffectChoiceKind::SacrificeCurrentAttacker
            | EffectChoiceKind::KeepNonlandTypesThenSacrifice { .. }
            | EffectChoiceKind::KeepNonlandThenReturnOthers
            | EffectChoiceKind::KeepCreaturesWithinTotalPower(_)
            | EffectChoiceKind::KeepUpToCreaturesThenSacrificeOthers { .. }
            | EffectChoiceKind::ExileOpposingPermanentsByEachPlayer(_)
            | EffectChoiceKind::TransformAnyControlledWithSubtypes(_)
            | EffectChoiceKind::ExileControlledPermanentsRemember
            | EffectChoiceKind::ExileOwnedControlledPermanentsRemember
            | EffectChoiceKind::ExileFromHandGraveyardOrControlledPermanent
            | EffectChoiceKind::ReturnDifferentNamedPermanents
            | EffectChoiceKind::ReturnDistinctManaValuesToHand
            | EffectChoiceKind::ReturnGraveyardTypesToHand(_)
            | EffectChoiceKind::CopyDifferentNamedPermanents
            | EffectChoiceKind::ExileControlledUntilSourceLeaves { .. }
            | EffectChoiceKind::DestroyNonbasicLandsForEachPlayer
            | EffectChoiceKind::PhaseOutControlledPermanents { .. }
            | EffectChoiceKind::ColorCounter { .. }
            | EffectChoiceKind::CounterDistribution { .. }
            | EffectChoiceKind::CounterDistributionForPlayer { .. }
            | EffectChoiceKind::CountersOnChosenPermanent { .. }
            | EffectChoiceKind::ReturnUnchosenGraveyardTargetsToHand { .. }
            | EffectChoiceKind::ExileFromHandOrControlledPermanent
            | EffectChoiceKind::CountersOnTarget { .. }
            | EffectChoiceKind::RememberedEntrantCounter(_)
            | EffectChoiceKind::DeployRevealedSearchResult { .. }
            | EffectChoiceKind::RemoveLoreForSourceCounters(_)
            | EffectChoiceKind::EquipmentRecipient
            | EffectChoiceKind::ReflexiveEquipmentRecipient { .. }
            | EffectChoiceKind::ControlledAttachmentRecipient(_)
            | EffectChoiceKind::RememberedEquipmentRecipient
            | EffectChoiceKind::EnteringAuraRecipient { .. }
            | EffectChoiceKind::AttachedEquipmentToDestroy { .. }
            | EffectChoiceKind::LinkedCreature { .. }
            | EffectChoiceKind::SacrificeAsCost
            | EffectChoiceKind::SacrificeCreatureCost { .. }
            | EffectChoiceKind::SacrificeCombatDamageDealer
            | EffectChoiceKind::SacrificeBlockingEventAttacker
            | EffectChoiceKind::SacrificeSelection
            | EffectChoiceKind::SacrificeAndCount
            | EffectChoiceKind::SacrificeColorsAndCount(_)
            | EffectChoiceKind::SacrificeElseDiscard
            | EffectChoiceKind::SacrificeSelectionForPower
            | EffectChoiceKind::SacrificeExceptAttackingAttachment
            | EffectChoiceKind::SacrificeExceptSourceAttachment
            | EffectChoiceKind::MeldPartner(_)
            | EffectChoiceKind::OwnedMeldPartner(..)
            | EffectChoiceKind::PowerDifferenceBoost
            | EffectChoiceKind::OptionalBeholdType(_)
            | EffectChoiceKind::FilteredCost { .. }
            | EffectChoiceKind::ExileGraveyardAsCostMatching(_)
            | EffectChoiceKind::ExileGraveyardCreatureForZombieCopy
            | EffectChoiceKind::SacrificeManaValue { .. }
            | EffectChoiceKind::DiscardManaValue { .. }
            | EffectChoiceKind::DiscardHand
            | EffectChoiceKind::DiscardRandomCard
            | EffectChoiceKind::DiscardCards(_)
            | EffectChoiceKind::DiscardXCards(Some(_))
            | EffectChoiceKind::DiscardOneMatchingOr { .. }
            | EffectChoiceKind::TargetAttackingReturn { .. }
            | EffectChoiceKind::AmassArmy { .. }
            | EffectChoiceKind::EmpowerJace(_)
            | EffectChoiceKind::HandToTop
            | EffectChoiceKind::BottomHand
            | EffectChoiceKind::BottomHandRememberCount
            | EffectChoiceKind::ExileCardFromAnyGraveyard
            | EffectChoiceKind::ExileCardFromAnyGraveyardRemember
            | EffectChoiceKind::ExileNoncreatureNonlandFromGraveyard { .. }
            | EffectChoiceKind::ExileCreatureAndGraveyard
            | EffectChoiceKind::ExileControlledForLinkedReturn
            | EffectChoiceKind::ExileControlledLinked
            | EffectChoiceKind::ExileBlockingOpponentLinked(_)
            | EffectChoiceKind::ExileGraveyardLinked
            | EffectChoiceKind::ExileGraveyardRememberManaValue
            | EffectChoiceKind::ExileGrantingAttachment
            | EffectChoiceKind::UnattachGrantingEquipment
            | EffectChoiceKind::GraveyardTargetForHand
            | EffectChoiceKind::ReturnRememberedCreature
            | EffectChoiceKind::ReturnCraftedCreatureAttacking
            | EffectChoiceKind::RememberPermanents { .. }
            | EffectChoiceKind::RememberPermanentsMatching(_)
            | EffectChoiceKind::RememberOpposingPermanentsWithoutKinds(_)
            | EffectChoiceKind::RememberAnyPermanents
            | EffectChoiceKind::CoverUpGraveyardCard
            | EffectChoiceKind::CoverUpSearch { .. }
            | EffectChoiceKind::ExileRevealedNonlands { .. }
            | EffectChoiceKind::NamedSearch { .. }
            | EffectChoiceKind::CopyExiledTriggerCreature
            | EffectChoiceKind::CopyOtherControlledCastTarget
            | EffectChoiceKind::CopyCastSpellToOtherCreature
            | EffectChoiceKind::CopyCastSpellToEachOtherCreature
            | EffectChoiceKind::GrantChosenGraveyardSpellCast
            | EffectChoiceKind::CopyControlledNonlegendaryPermanent { .. }
            | EffectChoiceKind::CopyRememberedExileCastFree { .. }
            | EffectChoiceKind::CopyRememberedExileCastFreeRepeated { .. }
            | EffectChoiceKind::ReturnRememberedExileToLibrary
            | EffectChoiceKind::DeployRememberedExileUnderChooser
            | EffectChoiceKind::DeployAnyRememberedExiles { .. }
            | EffectChoiceKind::ExcludeExiledCardFromCast { .. }
            | EffectChoiceKind::TransferSuspectToEventCreature
            | EffectChoiceKind::ExileFaceUpDisguiseCreatures
            | EffectChoiceKind::ExileGraveyardCreaturesReflexive { .. }
            | EffectChoiceKind::ExileSourceAndOtherPermanents { .. }
            | EffectChoiceKind::ExileGraveyardCards(_)
            | EffectChoiceKind::ExileGraveyardRange { .. }
            | EffectChoiceKind::ExileSourceAndNamed { .. }
            | EffectChoiceKind::ExileSourceAndNamedArtifacts(_)
            | EffectChoiceKind::ExileGraveyardSymbols { .. }
            | EffectChoiceKind::ExileGreatestManaValue
            | EffectChoiceKind::SacrificeGreatestManaValue
            | EffectChoiceKind::SacrificeDifferentNames(_)
            | EffectChoiceKind::SacrificePermanents(_)
            | EffectChoiceKind::SacrificeArtifactAndNonartifactCreatures
            | EffectChoiceKind::ReturnSnowLands(_)
            | EffectChoiceKind::ReturnBasicLands(_)
            | EffectChoiceKind::ReturnLands(_)
            | EffectChoiceKind::SacrificeForGenericReduction
            | EffectChoiceKind::SacrificeForGenericReductionBy(_)
            | EffectChoiceKind::TapForGenericReduction
            | EffectChoiceKind::ExileHandForGenericReduction(_)
            | EffectChoiceKind::ExileHandCardsOfColor { .. }
            | EffectChoiceKind::SacrificeSnowLand
            | EffectChoiceKind::SacrificeCreaturesExceptSubtype(_)
            | EffectChoiceKind::SacrificeRange { .. }
            | EffectChoiceKind::RemoveCreatureCounters(_)
            | EffectChoiceKind::RemoveCreatureCounter(_)
            | EffectChoiceKind::RemoveOnePermanentCounter { .. }
            | EffectChoiceKind::RemoveChosenXPermanentCounters { .. }
            | EffectChoiceKind::RemovePermanentCounters { .. }
            | EffectChoiceKind::RemoveOtherPermanentCounters { .. }
            | EffectChoiceKind::BeholdMany(_)
            | EffectChoiceKind::TapPermanents(_)
            | EffectChoiceKind::TapAnyUntappedPermanents
            | EffectChoiceKind::ExileGraveyardLinkedPositiveX(_)
            | EffectChoiceKind::DiscardXCards(None)
            | EffectChoiceKind::DiscardTwoIncludingSubtype(_)
            | EffectChoiceKind::ExileXGraveyardCards
            | EffectChoiceKind::SacrificeXPermanents
            | EffectChoiceKind::TapXPermanents
            | EffectChoiceKind::UntapLands { .. }
            | EffectChoiceKind::HandExileCopy
            | EffectChoiceKind::HandPlot { .. }
            | EffectChoiceKind::HandCreature
            | EffectChoiceKind::HandCreatureAttacking { .. }
            | EffectChoiceKind::HandCreatureHasteSacrifice { .. }
            | EffectChoiceKind::ExileFromHandLinked
            | EffectChoiceKind::ExileFromHandLinkedFaceDownLook
            | EffectChoiceKind::ExileFromHandWithPlaySurcharge(_)
            | EffectChoiceKind::HandCreatureAndLand
            | EffectChoiceKind::HandPermanent { .. }
            | EffectChoiceKind::HandLand { .. }
            | EffectChoiceKind::SaddleRider(_)
            | EffectChoiceKind::ReturnDiscardedByManaValue { .. }
            | EffectChoiceKind::BlinkControlledCreatures
            | EffectChoiceKind::CloakFromHand
            | EffectChoiceKind::TurnControlledCreatureFaceUp
            | EffectChoiceKind::SacrificeAndDiscardCard
            | EffectChoiceKind::MillAndDiscard(_)
            | EffectChoiceKind::MillCards(_)
            | EffectChoiceKind::SacrificePermanentsAndDiscardNamed { .. }
            | EffectChoiceKind::TransformPermanent(_)
            | EffectChoiceKind::AttemptTransformPermanent(_)
            | EffectChoiceKind::ReturnCombatDamageContributor
            | EffectChoiceKind::OrderTransformations(_)
            | EffectChoiceKind::OrderExiledTypeReplacements
            | EffectChoiceKind::SacrificeMatchingCardTypes(_)
            | EffectChoiceKind::SacrificeDistinctCardTypes(_)
            | EffectChoiceKind::SacrificeUnlessLoseLife { .. }
            | EffectChoiceKind::HandCreatures { .. }
            | EffectChoiceKind::ReturnToHandCounting
            | EffectChoiceKind::ReturnUpToPermanentsToHand { .. }
            | EffectChoiceKind::ReturnTargetPlayersCreatures
            | EffectChoiceKind::ReturnGreatestManaValueNonlandToHand
            | EffectChoiceKind::ExileTargetPlayersGreatestPowerCreature
            | EffectChoiceKind::ReturnToHandCountingOtherSubtype(_)
            | EffectChoiceKind::MoveFaceUpExileToGraveyard { .. }
            | EffectChoiceKind::MoveExiledAdventureToGraveyard { .. }
            | EffectChoiceKind::ProcessExiled
            | EffectChoiceKind::OrderOwnGraveyardTargetsOnTop
            | EffectChoiceKind::OrderOwnGraveyardTargetsOnBottom
            | EffectChoiceKind::DamageChosenPermanent(_)
            | EffectChoiceKind::MoveOwnedGraveyardCard { .. }
            | EffectChoiceKind::PutOwnedGraveyardCardOnTop { .. }
            | EffectChoiceKind::ExileDiscardBatchForCast
            | EffectChoiceKind::ReturnOwnedCounteredExileToHand(_)
            | EffectChoiceKind::ReturnAttachmentRecipient { .. }
            | EffectChoiceKind::GraveyardCreatures { .. }
            | EffectChoiceKind::GraveyardCreaturesOnePerManaValue { .. }
            | EffectChoiceKind::ControllerGraveyardNonlegendaryCreature { .. }
            | EffectChoiceKind::TargetGraveyardPermanentToBattlefield { .. }
            | EffectChoiceKind::ReturnGraveyardToHand { .. }
            | EffectChoiceKind::ReturnGraveyardToHandExcept { .. }
            | EffectChoiceKind::ReturnGraveyardToHandOrSubtype { .. }
            | EffectChoiceKind::ReturnGraveyardToHandMatching(_)
            | EffectChoiceKind::ReturnGraveyardToHandAsCost(_)
            | EffectChoiceKind::ReturnControllerGraveyardToHandRememberManaValue(_)
            | EffectChoiceKind::DamageAmongTargetGroup { .. }
            | EffectChoiceKind::SacrificeAmongTargetGroup(_)
            | EffectChoiceKind::ReturnUpToGraveyardToHand { .. }
            | EffectChoiceKind::ReturnManifestGraveyardToHand
            | EffectChoiceKind::LandCards { .. }
            | EffectChoiceKind::DiscardedLand { .. }
            | EffectChoiceKind::CollectEvidence(_)
            | EffectChoiceKind::CollectEvidenceForTargetManaValue
            | EffectChoiceKind::Forage
            | EffectChoiceKind::ForageOrBlack
            | EffectChoiceKind::SacrificeOrDiscard { .. }
            | EffectChoiceKind::SacrificeOrDiscardCreature
            | EffectChoiceKind::ExileControlledOrGraveyard
            | EffectChoiceKind::ExileCraftNonlands(_)
            | EffectChoiceKind::ExileCraftMaterials(_)
            | EffectChoiceKind::ExilePermanentsForTargetManaValue { .. }
            | EffectChoiceKind::DiscardOrLife(_)
            | EffectChoiceKind::SacrificeOrLife(_)
            | EffectChoiceKind::SacrificeDiscardOrLife(_)
            | EffectChoiceKind::PayLife(_)
            | EffectChoiceKind::SacrificeAttachedEquipment
            | EffectChoiceKind::SacrificeAttachedPermanent
            | EffectChoiceKind::ReturnTappedCreature
            | EffectChoiceKind::ReturnTappedPermanentToHand
            | EffectChoiceKind::UntapCreatures(_) => unreachable!(),
            EffectChoiceKind::ExileGraveyard
            | EffectChoiceKind::ExileControlled
            | EffectChoiceKind::ExileFromHand => {
                if spec.kind == EffectChoiceKind::ExileGraveyard && a.item.uses_chosen_cost_power()
                {
                    a.item
                        .set_event_object(self.graveyard_cost_power_event(object));
                }
                let exiled_mana_value = (spec.kind
                    == EffectChoiceKind::ExileGraveyardRememberManaValue)
                    .then(|| self.object_mana_value(object.card));
                let event = self.move_object_as_exile_cost(object.card, a.item.controller);
                if let Some(mana_value) = exiled_mana_value
                    && event.was_card
                    && event.moved
                    && event.destination == Zone::Exile
                {
                    a.item.set_event_object(EventObjectView {
                        object: event.after,
                        facts: EventObjectFacts::DepartureManaValue(mana_value),
                        semantic_objects: None,
                        conniver_creature: None,
                        subtype_lki: None,
                    });
                }
                if spec.kind == EffectChoiceKind::ExileGraveyard
                    && event.was_card
                    && event.moved
                    && event.destination == Zone::Exile
                    && a.item.program().is_some_and(|(_, program)| {
                        program.iter().any(|instruction| {
                            matches!(instruction, Instruction::CreateCopyOfExileCost { .. })
                        })
                    })
                {
                    a.item.set_event_object(EventObjectView {
                        object: event.after,
                        facts: EventObjectFacts::Copiable(self.copiable_recipe(event.after)),
                        semantic_objects: None,
                        conniver_creature: None,
                        subtype_lki: None,
                    });
                }
                if spec.kind == EffectChoiceKind::ExileControlledForLinkedReturn
                    && event.was_card
                    && event.moved
                    && event.destination == Zone::Exile
                {
                    let cards = event.objects_after().collect();
                    a.item.set_event_object(EventObjectView {
                        object,
                        facts: EventObjectFacts::LinkedExileCost(cards),
                        semantic_objects: None,
                        conniver_creature: None,
                        subtype_lki: None,
                    });
                }
            }
            EffectChoiceKind::Discard
            | EffectChoiceKind::DiscardNamed(_)
            | EffectChoiceKind::DiscardMatchingLegendary
            | EffectChoiceKind::DiscardLegendary => {
                let creature_types = records_discarded_creature_types(&a.item);
                if creature_types
                    || a.item.program().is_some_and(|(_, program)| {
                        program.iter().any(|instruction| {
                            matches!(instruction, Instruction::IfPaidDiscardWasNonland { .. })
                        })
                    })
                {
                    assert_eq!(self.object_ref(object.card), object);
                    let paid = self.discard_cost_batch(&[object.card], false, creature_types);
                    a.item.paid_additional_cost = (paid.count != 0).then(|| Box::new(paid));
                } else {
                    self.discard_batch(&[object.card], None);
                }
            }
            EffectChoiceKind::ReturnUnblockedAttacker => {
                let defender = self
                    .state
                    .attackers
                    .iter()
                    .find(|v| v.card == object.card)
                    .and_then(|v| v.defender);
                if let Some(cast) = &mut a.item.cast {
                    cast.sneak_defender = defender;
                } else if a.item.program().is_some_and(|(_, program)| {
                    program.contains(&Instruction::PutHandSourceAttacking)
                }) {
                    a.item.ninjutsu_defender = defender;
                }
                self.move_object(object.card, Zone::Hand);
            }
            EffectChoiceKind::ReturnToHand => {
                let event = self.move_object(object.card, Zone::Hand);
                // The payment announcement is outside the stack while this cost
                // commits. Remember the host at departure, even after a recast.
                if event.moved && a.item.source.is_some_and(|source| source.object == object) {
                    a.item.source_attachment = event.before.attached_to;
                    a.item.source_attached_player = event.before.attached_to_player;
                }
            }
            EffectChoiceKind::Sacrifice => {
                let mana_output = a.mana_output.as_mut().filter(|output| {
                    matches!(output.recipe, ManaProduction::SacrificeManaValue(_))
                });
                if mana_output.is_some()
                    || a.item.program().is_some_and(|(_, program)| {
                        program.iter().any(|instruction| match instruction {
                            Instruction::SearchSacrificedManaValue { .. }
                            | Instruction::SearchSacrificedManaValueAtMost { .. }
                            | Instruction::SearchSacrificedManaValueWithEntryCounters { .. }
                            | Instruction::SearchSacrificedCreatureTypeAndManaValue { .. }
                            | Instruction::IfSearchedCardCheaperThanSacrificed { .. } => true,
                            _ => instruction.reads_amount(|leaf| {
                                matches!(leaf, AmountValue::SacrificeCostManaValueWithBonus(_))
                            }),
                        })
                    })
                {
                    let mana_value = self.object_mana_value(object.card);
                    a.item.sacrificed_mana_value = Some(Box::new(mana_value));
                    if let Some(output) = mana_output {
                        output.recipe = output.recipe.with_sacrifice_mana_value(mana_value);
                    }
                }
                if a.item.program().is_some_and(|(_, program)| {
                    program.iter().any(Instruction::reads_sacrificed_toughness)
                }) {
                    a.item.sacrificed_toughness = Some(Box::new(self.stats(object.card).toughness));
                }
                if a.item.program().is_some_and(|(_, program)| {
                    linear::reads_amount(program, |leaf| leaf == AmountValue::SacrificeCostPower)
                }) {
                    a.item.sacrificed_power = Some(Box::new(self.stats(object.card).power));
                }
                let cause_spell_colors = self.instant_or_sorcery_colors(&a.item);
                if records_sacrifice_outcome(a) {
                    let paid = self
                        .sacrifice_cost_outcome_and_power_caused_by(
                            &[(a.item.controller, object.card)],
                            None,
                            cause_spell_colors,
                            Some(&mut a.item),
                        )
                        .or_rollback("legal sacrifice cost");
                    a.item.paid_additional_cost = Some(Box::new(paid));
                } else {
                    self.sacrifice_payment_batch_caused_by(
                        &[(a.item.controller, object.card)],
                        cause_spell_colors,
                    );
                }
            }
        }
    }
    pub(super) fn additional_cost_view(
        &self,
        viewer: Player,
        rows: &[Action],
    ) -> Option<AdditionalCostView> {
        let a = self.state.announcing.as_ref()?;
        if !self.shares_information(viewer, a.item.controller) {
            return None;
        }
        let choosing = matches!(self.state.pending, Pending::AdditionalCost { .. });
        let candidates = if choosing {
            Self::listed_objects(rows)
        } else {
            Vec::new()
        };
        if let Some(amount) = a.paying_escape() {
            return Some(AdditionalCostView {
                kind: escape::exile_cost(amount).kind,
                selected: None,
                candidates,
                paid: false,
                selected_group: a.cast_costs.as_ref()?.escape_exiles.clone(),
                creature_counter_payments: Vec::new(),
                can_finish_group: None,
            });
        }
        if let Some(clause) = a.ordered_origin_object_cost() {
            let (spec, selected) = clause.origin_object_payment()?;
            return Some(AdditionalCostView {
                kind: spec.kind,
                selected,
                candidates,
                paid: false,
                selected_group: Vec::new(),
                creature_counter_payments: Vec::new(),
                can_finish_group: None,
            });
        }
        let spec = a.additional_cost()?;
        if forage::is_forage_cost(spec) || evidence::threshold(spec).is_some() {
            return None;
        }
        Some(AdditionalCostView {
            kind: spec.kind,
            candidates,
            selected: a.additional,
            creature_counter_payments: a
                .creature_counter_cost
                .as_ref()
                .map_or_else(Vec::new, |v| v.as_ref().to_vec()),
            selected_group: a
                .additional_group
                .as_ref()
                .map_or_else(Vec::new, |v| v.as_ref().to_vec()),
            paid: a.additional_paid,
            can_finish_group: if spec.kind.variable_cost_minimum().is_some() {
                if choosing {
                    Some(rows.contains(&Action::FinishAdditionalCostGroup))
                } else {
                    self.choice_hint(|| Some(self.variable_cost_selection_complete()))
                }
            } else if spec.kind.craft_materials().is_some() {
                if choosing {
                    Some(rows.contains(&Action::FinishCraftMaterials))
                } else {
                    self.choice_hint(|| Some(self.craft_material_selection_complete()))
                }
            } else {
                None
            },
        })
    }
}
