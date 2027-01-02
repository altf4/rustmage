//! Alternative costs for independently authorized paid casting routes.
use super::*;
use crate::cards::{AwakenSpec, BlitzSpec, StaticAbilityFragment};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) const RETURN_COST: AdditionalCost = AdditionalCost {
    kind: EffectChoiceKind::ReturnTappedCreature,
    filter: SacrificeFilter::CREATURE,
};

pub(super) const BEAM_RETURN_COST: AdditionalCost = AdditionalCost {
    kind: EffectChoiceKind::ReturnToHand,
    filter: RETURN_COST.filter,
};

pub use rustmage_actions::PaidCastOrigin;

pub use rustmage_actions::WebSlingingOrigin;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellView {
    pub(super) fn awakened(&self) -> Option<&'static AwakenSpec> {
        // Copying a spell retains its casting choices. Free and externally
        // provided alternatives don't set this printed price receipt.
        let selected = self.cast?.printed_mana_alternative?;
        self.source?
            .card
            .awaken()
            .filter(|spec| spec.mana == selected)
    }

    /// A copied spell keeps its announced alternative even though no mana
    /// was spent on the copy. An equal external price has no printed receipt.
    pub(super) fn surge_payment_symbols(&self) -> Option<u32> {
        let selected = self.cast?.printed_mana_alternative?;
        self.source?
            .card
            .static_fragments()
            .find_map(|fragment| match *fragment {
                StaticAbilityFragment::Surge { mana, x_symbols } if mana == selected => {
                    Some(u32::from(x_symbols))
                }
                _ => None,
            })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PaidCastAlternative {
    Free,
    CounterLimitedZero {
        provider: ObjectRef,
        maximum: u64,
    },
    Blitz(BlitzSpec),
    Dash(ManaCost),
    Cleave(ManaCost),
    Overload(ManaCost),
    Mutate(ManaCost),
    WebSlinging(ManaCost),
    BeamMeUp(ManaCost),
    Printed(ManaCost),
    Emerge {
        mana: ManaCost,
        donor: emerge::Donor,
    },
    PrintedGraveyardExile {
        mana: ManaCost,
        kinds: u8,
    },
    Treasure(ManaCost),
    Source {
        provider: ObjectRef,
        cost: ManaCost,
        subtype: Option<&'static str>,
    },
    Evidence {
        provider: ObjectRef,
        threshold: u64,
    },
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl PaidCastAlternative {
    fn mana_base(self) -> ManaCost {
        match self {
            Self::Blitz(spec) => spec.mana,
            Self::Dash(cost)
            | Self::Cleave(cost)
            | Self::Overload(cost)
            | Self::Mutate(cost)
            | Self::WebSlinging(cost)
            | Self::BeamMeUp(cost)
            | Self::Printed(cost)
            | Self::Emerge { mana: cost, .. }
            | Self::PrintedGraveyardExile { mana: cost, .. }
            | Self::Treasure(cost)
            | Self::Source { cost, .. } => cost,
            Self::Free | Self::CounterLimitedZero { .. } | Self::Evidence { .. } => ManaCost::ZERO,
        }
    }

    fn evidence_threshold(self) -> Option<u64> {
        match self {
            Self::Evidence { threshold, .. } => Some(threshold),
            _ => None,
        }
    }

    fn set_alternative_x(self, item: &mut SpellView) {
        if let Self::Printed(cost) = self {
            item.cast
                .as_mut()
                .or_rollback("cast record")
                .printed_mana_alternative = Some(cost);
            if item.surge_payment_symbols().is_some_and(|n| n > 0) {
                return;
            }
        }
        Game::set_fixed_alternative_x(item);
    }

    pub(super) fn configure_announcement(self, announcement: &mut Announcement) {
        if matches!(self, Self::Free | Self::Dash(_)) {
            // These route identities already supply their fixed base to the cost planner.
            return;
        }
        if let Self::Blitz(spec) = self {
            if spec.life != 0 {
                announcement.add_origin_life_cost(spec.life);
            }
            return;
        }
        announcement.origin_alternative_cost = Some(self.mana_base());
        if let Self::CounterLimitedZero { provider, .. } = self {
            announcement.zero_cast_provider = Some(provider);
        }
        let cast = announcement.item.cast.as_mut().or_rollback("cast record");
        cast.treasure_mana_only = matches!(self, Self::Treasure(_));
        if let Self::PrintedGraveyardExile { mana: cost, .. } = self {
            cast.printed_mana_alternative = Some(cost);
        }
        if let Self::Emerge { mana, donor } = self {
            cast.printed_mana_alternative = Some(mana);
            announcement.add_emerge_cost(donor);
        }
        if let Self::PrintedGraveyardExile { kinds, .. } = self {
            announcement.add_origin_graveyard_exile(kinds);
        }
        if let Some(threshold) = self.evidence_threshold() {
            announcement.add_origin_evidence_cost(threshold);
        }
    }

    pub(super) fn method(self, origin: PaidCastOrigin) -> CastMethod {
        match self {
            Self::Free => CastMethod::Free,
            Self::Blitz(_) => CastMethod::Blitz,
            Self::Dash(_) => CastMethod::Dash,
            Self::Cleave(_) => CastMethod::Cleave,
            Self::Overload(_) => CastMethod::Overload,
            Self::Mutate(_) => CastMethod::Mutate,
            Self::WebSlinging(_) => CastMethod::WebSlinging,
            Self::BeamMeUp(_) => match origin {
                PaidCastOrigin::BeamMeUpGranted(provider) => CastMethod::BeamMeUpGranted(provider),
                _ => CastMethod::BeamMeUp,
            },
            Self::Source { .. }
            | Self::CounterLimitedZero { .. }
            | Self::Evidence { .. }
            | Self::Treasure(_)
            | Self::Printed(_)
            | Self::Emerge { .. }
            | Self::PrintedGraveyardExile { .. } => match origin {
                PaidCastOrigin::LinkedExileCounters { .. } => CastMethod::LinkedExileCounterCost,
                PaidCastOrigin::GraveyardAdditional => CastMethod::GraveyardAdditionalCosts,
                PaidCastOrigin::GraveyardCounters => CastMethod::GraveyardCounterCost,
                _ => CastMethod::Normal,
            },
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Default)]
pub(super) struct PaidCastTerms {
    pub counters: Option<u16>,
    pub(super) additional: Option<Card>,
    pub(super) life: Option<u32>,
    entry_counter: Option<CounterKind>,
    pub alternative: cast_permissions::OriginAlternative,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn beam_grant_sources(&self, actor: Player) -> Vec<ObjectRef> {
        if self.state.active != actor || !matches!(self.state.step, Step::Main1 | Step::Main2) {
            return Vec::new();
        }
        let mut sources = Vec::new();
        for &id in &self.state.static_sources {
            let source = &self.state.objects[id as usize];
            if source.zone != Zone::Battlefield || source.controller != actor {
                continue;
            }
            for fragment in source.card.static_fragments() {
                if matches!(fragment, StaticAbilityFragment::GrantGraveyardBeamMeUp)
                    && self.continuous_fragment_available(id, |found| std::ptr::eq(found, fragment))
                {
                    sources.push(self.object_ref(id));
                    break;
                }
            }
        }
        sources
    }

    pub(super) fn source_cast_alternatives(&self, actor: Player) -> Vec<PaidCastAlternative> {
        let mut alternatives = Vec::new();
        let used_zero_prices = std::cell::LazyCell::new(|| {
            self.state
                .used_free_hand_permissions
                .as_deref()
                .map_or_else(linear::IdSet::default, |rows| linear::IdSet::objects(rows))
        });
        for &id in legality_work::rows(&self.state.static_sources) {
            // Distinct providers are distinct permissions. Only the fixed
            // fragment list of the current card can duplicate a row.
            let start = alternatives.len();
            let source = &self.state.objects[id as usize];
            if source.zone != Zone::Battlefield || source.controller != actor {
                continue;
            }
            for fragment in source.card.static_fragments() {
                let provider = self.object_ref(id);
                let row = match *fragment {
                    StaticAbilityFragment::CounterLimitedZeroCast(counter)
                        if !used_zero_prices.contains(linear::identity(Some(provider))) =>
                    {
                        PaidCastAlternative::CounterLimitedZero {
                            provider,
                            maximum: self.counter_amounts(id).get(counter),
                        }
                    }
                    StaticAbilityFragment::SpellAlternativeManaCost(cost) => {
                        PaidCastAlternative::Source {
                            provider,
                            cost,
                            subtype: None,
                        }
                    }
                    StaticAbilityFragment::SubtypeSpellAlternativeManaCost { subtype, cost } => {
                        PaidCastAlternative::Source {
                            provider,
                            cost,
                            subtype: Some(subtype),
                        }
                    }
                    StaticAbilityFragment::SpellAlternativeEvidenceCost(threshold) => {
                        PaidCastAlternative::Evidence {
                            provider,
                            threshold,
                        }
                    }
                    _ => continue,
                };
                if !alternatives[start..].contains(&row)
                    && self.continuous_fragment_available(id, |found| std::ptr::eq(found, fragment))
                {
                    alternatives.push(row);
                }
            }
        }
        alternatives
    }

    fn web_slinging_bases(&self, actor: Player, definition: Card) -> Vec<ManaCost> {
        let mut costs: Vec<_> = definition.web_slinging_cost().into_iter().collect();
        if definition.is_legendary() && definition.colors() != 0 {
            for &id in &self.state.static_sources {
                let source = &self.state.objects[id as usize];
                if source.zone != Zone::Battlefield || source.controller != actor {
                    continue;
                }
                for fragment in source.card.static_fragments() {
                    let StaticAbilityFragment::ColoredLegendaryWebSlinging(cost) = *fragment else {
                        continue;
                    };
                    if self.continuous_fragment_available(id, |found| std::ptr::eq(found, fragment))
                    {
                        costs.push(cost);
                    }
                }
            }
        }
        linear::distinct_costs(costs)
    }

    pub(super) fn visit_paid_cast_alternatives(
        &self,
        actor: Player,
        card: CardId,
        sorcery: bool,
        cast_alternatives: &[PaidCastAlternative],
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let object = &self.state.objects[card as usize];
        if !object.is_card() || object.zone == Zone::Battlefield {
            return false;
        }
        for (face, definition) in object
            .paid_cast_faces(actor)
            .map(|face| (face, face.definition(object.card)))
        {
            let Some(definition) = definition.filter(|card| !card.is_land()) else {
                continue;
            };
            let ordinary = match object.zone {
                Zone::Hand => object.owner == actor,
                Zone::Graveyard => self.has_graveyard_cast_face(actor, card, face),
                Zone::Exile => self.can_cast_exiled_face(actor, card, face, definition),
                Zone::Library => self.can_cast_library_face(actor, card, definition),
                _ => false,
            };
            // Permission granted by a mutate ability cannot authorize another cost.
            if !ordinary
                && object.zone == Zone::Graveyard
                && object.owner == actor
                && face == CastFace::Normal
                && definition
                    .mutate_spec()
                    .is_some_and(|spec| spec.from_graveyard)
                && self.visit_paid_cast_alternative_face(
                    actor,
                    card,
                    face,
                    sorcery,
                    PaidCastOrigin::GraveyardMutate,
                    &[],
                    emit,
                )
            {
                return true;
            }
            if ordinary
                && self.visit_paid_cast_alternative_face(
                    actor,
                    card,
                    face,
                    sorcery,
                    PaidCastOrigin::Ordinary,
                    cast_alternatives,
                    emit,
                )
            {
                return true;
            }
            if face == CastFace::Normal
                && object.zone == Zone::Graveyard
                && object.owner == actor
                && definition.beam_me_up_cost().is_some()
                && self.visit_paid_cast_alternative_face(
                    actor,
                    card,
                    face,
                    sorcery,
                    PaidCastOrigin::BeamMeUp,
                    &[],
                    emit,
                )
            {
                return true;
            }
            if object.zone == Zone::Graveyard
                && object.owner == actor
                && definition.kind_mask() & 12 != 0
            {
                for provider in self.beam_grant_sources(actor) {
                    if self.visit_paid_cast_alternative_face(
                        actor,
                        card,
                        face,
                        sorcery,
                        PaidCastOrigin::BeamMeUpGranted(provider),
                        &[],
                        emit,
                    ) {
                        return true;
                    }
                }
            }
            if face == CastFace::Normal && object.zone == Zone::Graveyard && object.owner == actor {
                for (eligible, origin) in [
                    (
                        object.card.has_self_graveyard_additional_cost(),
                        PaidCastOrigin::GraveyardAdditional,
                    ),
                    (
                        object.card.graveyard_counter_cost().is_some(),
                        PaidCastOrigin::GraveyardCounters,
                    ),
                ] {
                    if eligible
                        && self.visit_paid_cast_alternative_face(
                            actor,
                            card,
                            face,
                            sorcery,
                            origin,
                            cast_alternatives,
                            emit,
                        )
                    {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub(super) fn paid_cast_terms(
        &self,
        actor: Player,
        card: CardId,
        face: CastFace,
        origin: PaidCastOrigin,
    ) -> Option<PaidCastTerms> {
        let physical = self.state.objects[card as usize].card;
        let mut terms = PaidCastTerms::default();
        match origin {
            PaidCastOrigin::Ordinary
            | PaidCastOrigin::GraveyardMutate
            | PaidCastOrigin::BeamMeUp
            | PaidCastOrigin::BeamMeUpGranted(_)
            | PaidCastOrigin::GraveyardType { .. } => {}
            PaidCastOrigin::GrantedOutsidePlay => {
                if self.state.outside_play.as_ref().is_none_or(|offer| {
                    offer.player != actor
                        || offer.source.is_some()
                        || offer.object != self.object_ref(card)
                }) {
                    return None;
                }
            }
            PaidCastOrigin::PaidResolution => terms.alternative.exact_paid_resolution_offer = true,
            PaidCastOrigin::LibraryTop { permission } => {
                terms.alternative.library_top = Some(permission);
            }
            PaidCastOrigin::GraveyardFinality => terms.entry_counter = Some(CounterKind::Finality),
            PaidCastOrigin::SourcePlay {
                source,
                kind,
                outside,
            } => {
                let object = &self.state.objects[card as usize];
                let definition = face.definition(object.card)?;
                if !self.source_play_available(actor, source, kind)
                    || object.owner != actor
                    || !object.is_card()
                    || !self.source_graveyard_play_accepts(
                        actor,
                        source,
                        kind,
                        self.object_ref(card),
                        definition,
                    )
                    || if outside {
                        object.zone != Zone::Outside
                            || self.state.outside_play.as_ref().is_none_or(|offer| {
                                offer.player != actor
                                    || offer.source != Some(source)
                                    || offer.object != self.object_ref(card)
                            })
                    } else {
                        object.zone != Zone::Graveyard
                    }
                {
                    return None;
                }
                if kind == SourcePlayKind::GraveyardArtifactCreatureFinality {
                    terms.entry_counter = Some(CounterKind::Finality);
                }
                terms.alternative.graveyard_source =
                    self.deferred_graveyard_source_play(source, kind);
            }
            PaidCastOrigin::GraveyardAdditional => terms.additional = Some(physical),
            PaidCastOrigin::GraveyardCounters => terms.counters = physical.graveyard_counter_cost(),
            PaidCastOrigin::JumpStart => {
                if !self.jump_start_face_available(actor, card, face) {
                    return None;
                }
                terms.alternative.origin_discard = true;
            }
            PaidCastOrigin::GraveyardLife {
                life,
                entry_counter,
            } => {
                terms.life = Some(life);
                terms.entry_counter = entry_counter;
            }
            PaidCastOrigin::SelfGraveyardWithCounter { object }
                if object.card == card && face == CastFace::Normal =>
            {
                terms.entry_counter = Some(self.self_graveyard_cast_entry_counter(actor, object)?);
            }
            PaidCastOrigin::LinkedExileCounters { source } => {
                terms.counters = Some(self.linked_counter_permission(actor, source, card, face)?);
            }
            PaidCastOrigin::LinkedExilePaid { object, source } if object.card == card => {
                terms.alternative.linked_exile_paid =
                    Some(self.linked_paid_permission(actor, source, object, face)?);
            }
            PaidCastOrigin::ExileAllowance { object, allowance } if object.card == card => {
                let permission = self.exile_allowance_permission(actor, object, face, allowance)?;
                if permission.life_instead_of_mana || permission.free {
                    return None;
                }
                terms.alternative.linked_exile_paid = Some(permission);
            }
            PaidCastOrigin::GraveyardPaid { object, permission } if object.card == card => {
                terms.alternative.paid_graveyard = Some(self.paid_graveyard_permission(
                    actor,
                    object,
                    face,
                    CastMethod::Normal,
                    permission,
                )?);
            }
            PaidCastOrigin::LinkedExilePaid { .. }
            | PaidCastOrigin::ExileAllowance { .. }
            | PaidCastOrigin::GraveyardPaid { .. }
            | PaidCastOrigin::SelfGraveyardWithCounter { .. } => {
                return None;
            }
            PaidCastOrigin::TaxedExile { surcharge } => {
                terms.alternative.exile_play_surcharge = surcharge.get();
            }
        }
        Some(terms)
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Origin permission and alternative cost are independent"
    )]
    pub(super) fn visit_paid_cast_alternative_face(
        &self,
        actor: Player,
        card: CardId,
        face: CastFace,
        sorcery: bool,
        origin: PaidCastOrigin,
        cast_alternatives: &[PaidCastAlternative],
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let physical = self.state.objects[card as usize].card;
        let Some(definition) = face
            .definition(physical)
            .filter(|card| !card.is_land() && !matches!(card.effect(), Effect::Unsupported))
        else {
            return false;
        };
        let offers_normal_mana = origin != PaidCastOrigin::PaidResolution
            || self
                .state
                .resolution_free_casts
                .as_ref()
                .is_some_and(|offer| {
                    offer.paid.is_some()
                        && offer.alternative_cost.is_none()
                        && !offer.discard_instead_of_mana
                });
        // CR 702.103. The permission was checked against the selected Aura
        // face. Bestow is the only alternative that can produce that face.
        if face == CastFace::Bestow {
            let Some((_, cost)) = physical.bestow() else {
                return false;
            };
            let Some(terms) = self.paid_cast_terms(actor, card, face, origin) else {
                return false;
            };
            return offers_normal_mana
                && self.permitted_cast_with_alternative(
                    actor,
                    card,
                    PaidCastAlternative::Printed(cost).method(origin),
                    face,
                    sorcery,
                    false,
                    terms.counters,
                    terms.additional,
                    terms.life,
                    false,
                    cast_permissions::OriginAlternative {
                        mana_base: Some(cost),
                        printed_mana_alternative: true,
                        ..terms.alternative
                    },
                )
                && emit(Action::AnnouncePrintedManaAlternative {
                    object: self.object_ref(card),
                    face,
                    cost,
                    flash_surcharge: false,
                    origin,
                });
        }
        if offers_normal_mana
            && emerge::printed_cost(definition).is_some()
            && !matches!(
                origin,
                PaidCastOrigin::BeamMeUp
                    | PaidCastOrigin::BeamMeUpGranted(_)
                    | PaidCastOrigin::GraveyardMutate
            )
            && let Some(terms) = self.paid_cast_terms(actor, card, face, origin)
            && self.visit_emerge_alternatives(
                actor, card, face, sorcery, origin, definition, terms, emit,
            )
        {
            return true;
        }
        let allow_program_alternative = !matches!(
            origin,
            PaidCastOrigin::BeamMeUp
                | PaidCastOrigin::BeamMeUpGranted(_)
                | PaidCastOrigin::LibraryTop { .. }
        ) && (origin != PaidCastOrigin::GraveyardAdditional
            || physical.self_graveyard_alternative_mana().is_none())
            && offers_normal_mana;
        let cleave = definition.cleave().filter(|_| allow_program_alternative);
        let overload = definition.overload().filter(|_| allow_program_alternative);
        // Ordinary, linked exile and library permissions already offer their
        // own Blitz actions. These routes must carry the granting permission
        // through payment, including additional costs and entry counters.
        let blitz = (matches!(
            origin,
            PaidCastOrigin::PaidResolution
                | PaidCastOrigin::GraveyardType { .. }
                | PaidCastOrigin::SourcePlay { .. }
                | PaidCastOrigin::GraveyardPaid { .. }
                | PaidCastOrigin::GraveyardFinality
                | PaidCastOrigin::GraveyardLife { .. }
                | PaidCastOrigin::TaxedExile { .. }
                | PaidCastOrigin::LinkedExileCounters { .. }
        ) && face == CastFace::Normal
            && offers_normal_mana)
            .then(|| definition.blitz_spec())
            .flatten();
        let dash = if offers_normal_mana
            && !matches!(
                origin,
                PaidCastOrigin::BeamMeUp
                    | PaidCastOrigin::BeamMeUpGranted(_)
                    | PaidCastOrigin::GraveyardMutate
            )
            && (origin != PaidCastOrigin::GraveyardAdditional
                || physical.self_graveyard_alternative_mana().is_none())
        {
            definition.dash_cost()
        } else {
            None
        };
        let beam = (origin == PaidCastOrigin::BeamMeUp)
            .then(|| definition.beam_me_up_cost())
            .flatten();
        if origin == PaidCastOrigin::BeamMeUp && beam.is_none() {
            return false;
        }
        let granted_beam = matches!(origin, PaidCastOrigin::BeamMeUpGranted(_));
        let web = if beam.is_none() && !granted_beam {
            self.web_slinging_bases(actor, definition)
        } else {
            Vec::new()
        };
        let mut intrinsic = Vec::new();
        if offers_normal_mana && let Some(spec) = definition.awaken() {
            intrinsic.push(PaidCastAlternative::Printed(spec.mana));
        }
        if offers_normal_mana
            && !matches!(
                origin,
                PaidCastOrigin::BeamMeUp | PaidCastOrigin::BeamMeUpGranted(_)
            )
            && (origin != PaidCastOrigin::GraveyardAdditional
                || physical.self_graveyard_alternative_mana().is_none())
            && let Some(spec) = definition.mutate_spec()
        {
            intrinsic.extend(spec.costs.iter().copied().map(PaidCastAlternative::Mutate));
        }
        for fragment in definition.static_fragments() {
            let choice = match *fragment {
                StaticAbilityFragment::SelfTreasureManaAlternative(cost) => {
                    PaidCastAlternative::Treasure(cost)
                }
                StaticAbilityFragment::SelfAlternativeManaAndGraveyardExile { mana, kinds }
                    if offers_normal_mana =>
                {
                    PaidCastAlternative::PrintedGraveyardExile { mana, kinds }
                }
                StaticAbilityFragment::SelfAlternativeRevealHand {
                    mana,
                    excluded_kinds,
                } if offers_normal_mana
                    && ability_evaluation::hand_kinds(self, actor) & excluded_kinds == 0 =>
                {
                    PaidCastAlternative::Printed(mana)
                }
                StaticAbilityFragment::SelfAlternativeWithPayment { mana, guard, .. }
                    if offers_normal_mana
                        && self.step_guard(*guard, actor, self.object_ref(card), false) =>
                {
                    PaidCastAlternative::Printed(mana)
                }
                StaticAbilityFragment::Surge { mana, .. }
                    if offers_normal_mana
                        && self.state.players[actor.index()].spells_cast_this_turn != 0 =>
                {
                    PaidCastAlternative::Printed(mana)
                }
                StaticAbilityFragment::SelfAlternativeManaCost(cost)
                | StaticAbilityFragment::SelfAlternativeManaAndTapPermanents {
                    mana: cost, ..
                } if offers_normal_mana => PaidCastAlternative::Printed(cost),
                _ => continue,
            };
            if !legality_work::rows(&intrinsic).contains(&choice) {
                intrinsic.push(choice);
            }
        }
        // These permissions have their own receipts and cannot use the ordinary
        // free action. Other origins offer a dedicated action or mandate a cost.
        if matches!(
            origin,
            PaidCastOrigin::ExileAllowance { .. }
                | PaidCastOrigin::LinkedExilePaid { .. }
                | PaidCastOrigin::LinkedExileCounters { .. }
                | PaidCastOrigin::GraveyardFinality
                | PaidCastOrigin::SourcePlay { .. }
                | PaidCastOrigin::GrantedOutsidePlay
        ) && self.turn_or_filtered_free_cast_available(actor, card, definition)
        {
            intrinsic.push(PaidCastAlternative::Free);
        }
        if beam.is_none()
            && !granted_beam
            && web.is_empty()
            && blitz.is_none()
            && dash.is_none()
            && cleave.is_none()
            && overload.is_none()
            && intrinsic.is_empty()
            && cast_alternatives.is_empty()
        {
            return false;
        }
        let Some(terms) = self.paid_cast_terms(actor, card, face, origin) else {
            return false;
        };
        let choices: Vec<_> = if let Some(cost) = beam {
            vec![PaidCastAlternative::BeamMeUp(cost)]
        } else if granted_beam {
            let Some(printed) =
                crate::cards::mana_symbols::printed_cost(definition.info().mana_cost)
            else {
                return false;
            };
            printed
                .options
                .into_iter()
                .map(PaidCastAlternative::BeamMeUp)
                .collect()
        } else {
            let mut choices: Vec<_> = web
                .into_iter()
                .map(PaidCastAlternative::WebSlinging)
                .chain(blitz.map(PaidCastAlternative::Blitz))
                .chain(dash.map(PaidCastAlternative::Dash))
                .chain(cleave.map(|spec| PaidCastAlternative::Cleave(spec.mana)))
                .chain(overload.map(|spec| PaidCastAlternative::Overload(spec.mana)))
                .chain(intrinsic)
                .collect();
            if offers_normal_mana {
                // source_cast_alternatives groups rows by provider.
                let mut last = None;
                let mut start = choices.len();
                for &choice in legality_work::rows(cast_alternatives) {
                    let provider = match choice {
                        PaidCastAlternative::Evidence { provider, .. }
                        | PaidCastAlternative::CounterLimitedZero { provider, .. }
                        | PaidCastAlternative::Source { provider, .. } => provider,
                        _ => unreachable!("only source cast permissions are collected here"),
                    };
                    if last != Some(provider) {
                        start = choices.len();
                        last = Some(provider);
                    }
                    let choice = match choice {
                        PaidCastAlternative::CounterLimitedZero { maximum, .. }
                            if definition.fixed_mana_value() > maximum =>
                        {
                            continue;
                        }
                        PaidCastAlternative::Source {
                            provider,
                            cost,
                            subtype: Some(subtype),
                        } => {
                            if !self.proposed_spell_has_subtype(
                                actor,
                                self.object_ref(card),
                                definition,
                                subtype,
                            ) {
                                continue;
                            }
                            PaidCastAlternative::Source {
                                provider,
                                cost,
                                subtype: None,
                            }
                        }
                        other => other,
                    };
                    if !legality_work::rows(&choices[start..]).contains(&choice) {
                        choices.push(choice);
                    }
                }
            }
            choices
        };
        for choice in choices {
            if origin == PaidCastOrigin::GraveyardMutate
                && !matches!(choice, PaidCastAlternative::Mutate(_))
            {
                continue;
            }
            let method = choice.method(origin);
            let cost = choice.mana_base();
            for flash_surcharge in [false, true] {
                if flash_surcharge
                    && (origin == PaidCastOrigin::PaidResolution
                        || definition.flash_surcharge().is_none())
                {
                    continue;
                }
                if self.permitted_cast_with_alternative(
                    actor,
                    card,
                    method,
                    face,
                    sorcery,
                    flash_surcharge,
                    terms.counters,
                    terms.additional,
                    terms.life,
                    method == CastMethod::Free
                        && self.state.objects[card as usize].zone == Zone::Exile,
                    cast_permissions::OriginAlternative {
                        mana_base: (!matches!(
                            method,
                            CastMethod::Blitz | CastMethod::Dash | CastMethod::Free
                        ))
                        .then_some(cost),
                        treasure_mana_only: matches!(choice, PaidCastAlternative::Treasure(_)),
                        printed_mana_alternative: matches!(
                            choice,
                            PaidCastAlternative::Printed(_)
                                | PaidCastAlternative::PrintedGraveyardExile { .. }
                        ),
                        evidence_threshold: choice.evidence_threshold(),
                        graveyard_exile: match choice {
                            PaidCastAlternative::PrintedGraveyardExile { kinds, .. } => Some(kinds),
                            _ => None,
                        },
                        exact_paid_resolution_offer: terms.alternative.exact_paid_resolution_offer
                            && method != CastMethod::WebSlinging,
                        ..terms.alternative
                    },
                ) && emit(match choice {
                    PaidCastAlternative::Free => Action::AnnounceFreeWithOrigin {
                        object: self.object_ref(card),
                        face,
                        flash_surcharge,
                        origin,
                    },
                    PaidCastAlternative::Blitz(_) => match origin {
                        PaidCastOrigin::PaidResolution => Action::AnnounceBlitz {
                            object: self.object_ref(card),
                        },
                        PaidCastOrigin::GraveyardPaid { object, permission } => {
                            Action::AnnounceGraveyardPaid {
                                object,
                                permission,
                                face,
                                method,
                                flash_surcharge,
                            }
                        }
                        _ => Action::AnnounceBlitzWithOrigin {
                            object: self.object_ref(card),
                            origin,
                            flash_surcharge,
                        },
                    },
                    PaidCastAlternative::Dash(_) => Action::AnnounceDash {
                        object: self.object_ref(card),
                        face,
                        origin,
                        flash_surcharge,
                    },
                    PaidCastAlternative::Cleave(_) => Action::AnnounceCleave {
                        card,
                        face,
                        flash_surcharge,
                        origin,
                    },
                    PaidCastAlternative::Overload(_) => Action::AnnounceOverload {
                        card,
                        face,
                        flash_surcharge,
                        origin,
                    },
                    PaidCastAlternative::Mutate(cost) => Action::AnnounceMutate {
                        card,
                        face,
                        cost,
                        flash_surcharge,
                        origin,
                    },
                    PaidCastAlternative::WebSlinging(_) => Action::AnnounceWebSlinging {
                        card,
                        face,
                        cost,
                        flash_surcharge,
                        origin,
                    },
                    PaidCastAlternative::BeamMeUp(_) => Action::AnnounceBeamMeUp {
                        card,
                        face,
                        cost,
                        flash_surcharge,
                        provider: match origin {
                            PaidCastOrigin::BeamMeUpGranted(provider) => Some(provider),
                            _ => None,
                        },
                    },
                    PaidCastAlternative::CounterLimitedZero { provider, .. } => {
                        Action::AnnounceCounterLimitedZeroCast {
                            object: self.object_ref(card),
                            provider,
                            face,
                            flash_surcharge,
                            origin,
                        }
                    }
                    PaidCastAlternative::Source { provider, .. } => {
                        Action::AnnounceCastWithManaAlternative {
                            object: self.object_ref(card),
                            provider,
                            face,
                            cost,
                            flash_surcharge,
                            origin,
                        }
                    }
                    PaidCastAlternative::Evidence {
                        provider,
                        threshold,
                    } => Action::AnnounceCastWithEvidenceAlternative {
                        object: self.object_ref(card),
                        provider,
                        face,
                        threshold,
                        flash_surcharge,
                        origin,
                    },
                    PaidCastAlternative::PrintedGraveyardExile { kinds, .. } => {
                        Action::AnnouncePrintedManaAndGraveyardExile {
                            object: self.object_ref(card),
                            face,
                            cost,
                            kinds,
                            flash_surcharge,
                            origin,
                        }
                    }
                    PaidCastAlternative::Emerge { .. } => {
                        unreachable!("emerge has exact material offers")
                    }
                    PaidCastAlternative::Printed(_) => Action::AnnouncePrintedManaAlternative {
                        object: self.object_ref(card),
                        face,
                        cost,
                        flash_surcharge,
                        origin,
                    },
                    PaidCastAlternative::Treasure(_) => {
                        Action::AnnounceCastWithTreasureAlternative {
                            object: self.object_ref(card),
                            face,
                            cost,
                            flash_surcharge,
                            origin,
                        }
                    }
                }) {
                    return true;
                }
            }
        }
        false
    }

    pub(super) fn start_paid_cast_alternative(
        &mut self,
        actor: Player,
        card: CardId,
        face: CastFace,
        choice: PaidCastAlternative,
        flash_surcharge: bool,
        origin: PaidCastOrigin,
    ) {
        let method = choice.method(origin);
        if origin == PaidCastOrigin::PaidResolution {
            self.cast_during_resolution_configured(
                actor,
                self.object_ref(card),
                face,
                Some(method),
                Some(choice),
                |game, item| {
                    if method != CastMethod::WebSlinging {
                        game.configure_paid_resolution_offer(item);
                        choice.set_alternative_x(item);
                    }
                },
            );
            return;
        }

        let terms = self
            .paid_cast_terms(actor, card, face, origin)
            .or_rollback("selected independent casting permission");
        if let PaidCastOrigin::GraveyardType {
            permission,
            permanent_type,
        } = origin
        {
            self.consume_graveyard_type(permission, permanent_type);
        }
        if origin == PaidCastOrigin::GrantedOutsidePlay {
            assert_eq!(card, self.commit_outside_source_play());
        }
        if let PaidCastOrigin::SourcePlay {
            source,
            kind,
            outside,
        } = origin
        {
            if outside {
                assert_eq!(card, self.commit_outside_source_play());
            } else if !kind.consumed_on_cast_commit() {
                self.use_source_play(actor, source, kind);
            }
        }
        let mut item = self.cast_item(actor, card, [0; 6]);
        self.set_cast_face(&mut item, face);
        item.cast.as_mut().or_rollback("cast record").method = method;
        item.cast
            .as_mut()
            .or_rollback("cast record")
            .flash_surcharge = flash_surcharge;
        if matches!(
            method,
            CastMethod::BeamMeUp | CastMethod::BeamMeUpGranted(_)
        ) || origin == PaidCastOrigin::JumpStart
        {
            self.state.objects[card as usize].flashback = true;
        }
        if !matches!(method, CastMethod::BeamMeUpGranted(_)) {
            choice.set_alternative_x(&mut item);
        }
        if method == CastMethod::Free && item.cast.or_rollback("cast record").origin == Zone::Exile
        {
            Self::configure_exile_free_cast(&mut item, flash_surcharge);
        }
        if terms.alternative.linked_exile_paid.is_some()
            || matches!(origin, PaidCastOrigin::LinkedExileCounters { .. })
        {
            self.select_linked_paid_cast(&mut item, terms.alternative.linked_exile_paid);
        }
        if let Some(permission) = terms.alternative.paid_graveyard {
            self.apply_paid_graveyard_spell_types(&mut item, permission);
        }
        if terms.alternative.exile_play_surcharge != 0 {
            Self::configure_taxed_exile_cast(&mut item, terms.alternative.exile_play_surcharge);
        }
        if (terms.counters.is_some() || terms.alternative.exile_play_surcharge != 0)
            && let Some(data) = &mut self.state.linked_choices
        {
            data.play_approvals.retain(|row| row.0 != item.id);
        }
        if origin == PaidCastOrigin::Ordinary
            && !matches!(choice, PaidCastAlternative::WebSlinging(_))
            && item.cast.or_rollback("cast record").origin == Zone::Exile
        {
            self.select_ordinary_paid_exile_cast(item.id);
        }
        if let Some(kind) = terms.entry_counter {
            self.record_cast_entry_counters(
                item.source.or_rollback("object source").object,
                kind,
                1,
            );
        }
        self.open_payment_announcement_configured(
            item,
            Counters::default(),
            None,
            terms.counters,
            |announcement| {
                choice.configure_announcement(announcement);
                if let Some(play) = terms.alternative.graveyard_source {
                    announcement.limited_cast_permission =
                        Some(Box::new(LimitedCastPermission::GraveyardSource(play)));
                }
                if let Some(permission) = terms.alternative.library_top {
                    announcement.limited_cast_permission =
                        Some(Box::new(LimitedCastPermission::LibraryTop(permission)));
                }
                if let Some(permission) = terms.alternative.linked_exile_paid {
                    announcement.limited_cast_permission =
                        Some(Box::new(LimitedCastPermission::LinkedExilePaid(permission)));
                }
                if let Some(permission) = terms.alternative.paid_graveyard {
                    announcement.set_paid_graveyard_cast_permission(permission);
                }
                announcement.origin_additional_cost = terms.additional;
                if let Some(life) = terms.life {
                    announcement.add_origin_life_cost(life);
                }
                if terms.alternative.origin_discard {
                    announcement.add_origin_discard_cost();
                }
            },
        );
    }

    pub(super) fn set_fixed_alternative_x(item: &mut SpellView) {
        if item.cast.is_some_and(|cast| cast.face == CastFace::Bestow) {
            return;
        }
        let card = item.source.or_rollback("object source").card;
        if item
            .cast
            .is_some_and(|cast| cast.method == CastMethod::Cleave)
            && card.cleave().is_some_and(|spec| spec.x_symbols > 0)
        {
            return;
        }
        if card.x_symbols() > 0 {
            item.x = Some(0);
        }
    }

    pub(super) fn configure_web_slinging(item: &mut SpellView) {
        item.cast.as_mut().or_rollback("cast record").method = CastMethod::WebSlinging;
        Self::set_fixed_alternative_x(item);
    }

    pub(super) fn pay_web_slinging_return(&mut self, object: ObjectRef) {
        let mana_value = self.object_mana_value(object.card);
        let announcement = self.state.active_announcement_mut();
        let costs = announcement
            .cast_costs
            .as_mut()
            .or_rollback("declared costs");
        let index = usize::from(costs.active.take().or_rollback("active"));
        costs.clauses[index].clause = CastCostClause::WebSlingingReturn(Some(object));
        costs.clauses[index].paid = true;
        announcement
            .item
            .cast
            .as_mut()
            .or_rollback("cast record")
            .web_slinging_return_mana_value = Some(mana_value);
        self.state.pending = Pending::CastCosts {
            player: announcement.item.controller,
        };
        self.move_object(object.card, Zone::Hand);
        if self.state.entry_batch.is_none() && self.state.replacements.is_none() {
            self.finish_announcement();
        }
    }

    pub(super) fn pay_beam_me_up_return(&mut self, object: ObjectRef) {
        let announcement = self.state.active_announcement_mut();
        let costs = announcement
            .cast_costs
            .as_mut()
            .or_rollback("declared costs");
        let index = usize::from(costs.active.take().or_rollback("active"));
        let provider = match costs.clauses[index].clause {
            CastCostClause::BeamMeUpReturn(_, provider) => provider,
            _ => unreachable!("selected Beam Me Up return clause"),
        };
        costs.clauses[index].clause = CastCostClause::BeamMeUpReturn(Some(object), provider);
        costs.clauses[index].paid = true;
        self.state.pending = Pending::CastCosts {
            player: announcement.item.controller,
        };
        self.move_object(object.card, Zone::Hand);
        if self.state.entry_batch.is_none() && self.state.replacements.is_none() {
            self.finish_announcement();
        }
    }
}
