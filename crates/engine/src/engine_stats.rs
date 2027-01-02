//! Derived layer-7 statistics: characteristic definitions, timestamped base
//! setters, additive modifiers, and final power/toughness switches.
use super::*;

/// Rare observer lists cost one pointer per game and share storage across
/// snapshots. Removal of an unrelated object must not detach a live list.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct SparseSources {
    rows: Option<SharedVec<CardId>>,
}

impl SparseSources {
    pub(super) fn as_slice(&self) -> &[CardId] {
        self.rows.as_ref().map_or(&[], SharedVec::as_slice)
    }

    fn register(&mut self, id: CardId, already_registered: bool) {
        if !already_registered || !self.as_slice().contains(&id) {
            self.rows.get_or_insert_default().push(id);
        }
    }

    pub(super) fn forget(&mut self, id: CardId) {
        if let Some(rows) = &mut self.rows
            && rows.contains(&id)
        {
            rows.retain(|&source| source != id);
            if rows.is_empty() {
                self.rows = None;
            }
        }
    }

    pub(super) fn owned_bytes(&self) -> usize {
        self.rows.as_ref().map_or(0, |rows| {
            std::mem::size_of::<Vec<CardId>>() + rows.len() * std::mem::size_of::<CardId>()
        })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn attachment_uses_greater_toughness(&self, id: CardId) -> bool {
        let applies = |fragment: &crate::cards::StaticAbilityFragment| {
            matches!(
                fragment,
                crate::cards::StaticAbilityFragment::AttachmentCombatToughnessIfGreater
            )
        };
        self.is_creature(id)
            && self.state.static_sources.iter().copied().any(|source| {
                let object = &self.state.objects[source as usize];
                self.on_battlefield(source)
                    && !self.is_creature(source)
                    && object.attached_to == Some(self.object_ref(id))
                    && self.active_rule_fragment(source, applies)
            })
    }
    /// Index printed observers. Copied and borrowed triggers are checked
    /// against live templates when a game actually has those grants.
    pub(super) fn register_entry_observer(&mut self, id: CardId) {
        let object = &self.state.objects[id as usize];
        // Restoring a temporary copy can rebuild providers while phased
        // out. Phasing in does not register them again.
        let in_play = matches!(object.zone, Zone::Battlefield | Zone::PhasedOut)
            || object.zone == Zone::Command && object.card.is_emblem();
        if (in_play || object.zone == Zone::Graveyard)
            && object.card.triggers().iter().any(|a| {
                (in_play || a.condition.origin() == Some(TargetZone::Graveyard))
                    && !matches!(a.condition, TriggerCondition::CopiedTemplate(_))
                    && entry_batch_triggers::observes_other_entry(a.condition)
            })
        {
            self.state.entry_observers.register(id, false);
        }
    }

    // Reuse sparse event indexes for explicit graveyard observers.
    pub(super) fn register_graveyard_sources(&mut self, id: CardId) {
        self.register_activation_observer(id);
        self.register_ability_target_source(id);
        self.register_entry_observer(id);
        let triggers = self.state.objects[id as usize].card.triggers();
        if triggers.iter().any(|ability| {
            ability.condition.origin() == Some(TargetZone::Graveyard)
                && matches!(
                    ability.condition.event(),
                    TriggerCondition::PermanentYouControlTurnedFaceUp
                        | TriggerCondition::ControlledPermanentTurnedFaceUpIfCreature
                        | TriggerCondition::OtherControlledCreatureTurnedFaceUp
                        | TriggerCondition::AnyPermanentTurnedFaceUp
                        | TriggerCondition::YouTurnPermanentFaceUp
                )
        }) {
            self.register_graveyard_turn_up_source(id);
        }
        if triggers.iter().any(|ability| {
            ability.condition.origin() == Some(TargetZone::Graveyard)
                && matches!(
                    ability.condition.event(),
                    TriggerCondition::SpellCast { .. }
                        | TriggerCondition::InstantSorceryCastOrCopied(_)
                        | TriggerCondition::SpellCastOrLandPlayed
                        | TriggerCondition::SpellCastOrLandPlayedBy(_)
                        | TriggerCondition::SpellCastOrLandPlayedSharingLinkedType(_)
                        | TriggerCondition::EnchantedPlayerCastsChosenName
                        | TriggerCondition::EnchantedPlayerCastsNonfirstOrCopiesSpell
                        | TriggerCondition::OpponentCastsOrActivatesChosenName
                        | TriggerCondition::OpponentCastsChosenName
                        | TriggerCondition::OpponentCastsMatchingOwnGraveyardName { .. }
                        | TriggerCondition::ModalSpellCastByYou
                        | TriggerCondition::FaceDilemma(_)
                        | TriggerCondition::FirstSpellKindOrOtherCreatureType { .. }
                )
        }) {
            self.state.cast_sources.push(id);
        }
        if triggers.iter().any(|a| {
            a.condition.origin() == Some(TargetZone::Graveyard)
                && matches!(
                    a.condition.event(),
                    TriggerCondition::AtStep { .. }
                        | TriggerCondition::AtStepWithLinkedExile { .. }
                        | TriggerCondition::DayNightChanged
                        | TriggerCondition::DungeonCompleted
                        | TriggerCondition::YouForetell
                )
        }) {
            self.state.step_sources.push(id);
        }
        if triggers.iter().any(|ability| {
            ability.condition.origin() == Some(TargetZone::Graveyard)
                && matches!(
                    ability.condition.event(),
                    TriggerCondition::Scried
                        | TriggerCondition::ScryOrSurveil
                        | TriggerCondition::Surveilled
                        | TriggerCondition::FirstSurveilThisTurn
                        | TriggerCondition::ScryToBottom
                )
        }) {
            self.state.scry_sources.register(id, false);
        }
        if triggers.iter().any(|ability| {
            ability.condition.origin() == Some(TargetZone::Graveyard)
                && matches!(
                    ability.condition.event(),
                    TriggerCondition::CardDrawn { .. }
                        | TriggerCondition::FirstCardDrawnInOwnDrawStep
                )
        }) {
            self.state.draw_sources.push(id);
        }
        if triggers.iter().any(|ability| {
            ability.condition.origin() == Some(TargetZone::Graveyard)
                && matches!(
                    ability.condition.event(),
                    TriggerCondition::LifeGained { .. }
                )
        }) {
            self.state.life_sources.push(id);
        }
        if triggers.iter().any(|a| {
            a.condition.origin() == Some(TargetZone::Graveyard)
                && matches!(
                    a.condition.event(),
                    TriggerCondition::PlayerDamaged { .. }
                        | TriggerCondition::CombatDamageToController
                        | TriggerCondition::ControlledSpellDealsDamage
                        | TriggerCondition::ControlledInstantSorceryDealsDamage
                        | TriggerCondition::ControlledInstantSorceryDamagesOpponent
                        | TriggerCondition::ControlledInstantSorceryDamagesOpponentOrBattle
                        | TriggerCondition::ControlledColorSpellOrPlaneswalkerDamagesOpponent(_)
                )
        }) {
            self.state.damage_sources.push(id);
        }
        if triggers.iter().any(|ability| {
            ability.condition.origin() == Some(TargetZone::Graveyard)
                && matches!(
                    ability.condition.event(),
                    TriggerCondition::BattlefieldDeparture(_)
                        | TriggerCondition::BattlefieldDepartureBatch(_)
                        | TriggerCondition::Sacrificed { .. }
                        | TriggerCondition::SacrificedByAny { .. }
                        | TriggerCondition::SacrificedByOpponent { .. }
                        | TriggerCondition::NontokenSacrificedOrPermanentDiscarded(_)
                        | TriggerCondition::CreatureCardLeavesOpponentGraveyard
                )
        }) {
            self.state.death_sources.push(id);
        }
        if triggers.iter().any(|ability| {
            ability.condition.origin() == Some(TargetZone::Graveyard)
                && matches!(
                    ability.condition.event(),
                    TriggerCondition::ControlledCreatureCounterPlaced(_)
                )
        }) {
            self.state.counter_sources.push(id);
        }
        if triggers.iter().any(|ability| {
            ability.condition.origin() == Some(TargetZone::Graveyard)
                && matches!(
                    ability.condition.event(),
                    TriggerCondition::AttackWith { .. }
                        | TriggerCondition::ControlledNontokenCreatureTypeAttackDeclaration(_)
                        | TriggerCondition::ControlledSubtypeAttacks { .. }
                        | TriggerCondition::ControlledSubtypeAttacksAny(_)
                )
        }) {
            self.state.attack_sources.push(id);
        }
    }
    /// Ceasing a token/card copy is not a zone change, but must release its
    /// graveyard observer indexes before the reusable object slot is occupied.
    pub(super) fn unregister_graveyard_sources(&mut self, id: CardId) {
        self.unregister_graveyard_turn_up_source(id);
        self.state.entry_observers.forget(id);
        self.forget_ability_target_source(id);
        if self.state.cast_sources.contains(&id) {
            self.state.cast_sources.retain(|&source| source != id);
        }
        if self.state.death_sources.contains(&id) {
            self.state.death_sources.retain(|&source| source != id);
        }
        if self.state.step_sources.contains(&id) {
            self.state.step_sources.retain(|&source| source != id);
        }
        self.state.scry_sources.forget(id);
        if self.state.draw_sources.contains(&id) {
            self.state.draw_sources.retain(|&source| source != id);
        }
        if self.state.life_sources.contains(&id) {
            self.state.life_sources.retain(|&source| source != id);
        }
        if self.state.damage_sources.contains(&id) {
            self.state.damage_sources.retain(|&source| source != id);
        }
        if self.state.attack_sources.contains(&id) {
            self.state.attack_sources.retain(|&source| source != id);
        }
        if self.state.counter_sources.contains(&id) {
            self.state.counter_sources.retain(|&source| source != id);
        }
    }
    pub(super) fn register_battlefield_sources(&mut self, id: CardId) {
        let object = self.object_ref(id);
        let entries = self.state.entered_this_turn.get_or_insert_default();
        if !entries.iter().any(|entry| entry.object == object) {
            entries.push(EntryTurnFact {
                object,
                controller: self.state.objects[id as usize].controller,
                zombie: false,
                equipment_or_spacecraft: false,
                creature_types: Default::default(),
            });
        }
        self.register_battlefield_providers(id);
    }
    pub(super) fn register_battlefield_providers(&mut self, id: CardId) {
        self.register_entry_observer(id);
        self.register_bound_source(id);
        self.register_expend_source(id);
        self.register_bend_source(id);
        self.register_trigger_multiplier_source(id);
        self.register_activation_observer(id);
        self.register_zone_rule_card(self.state.objects[id as usize].card);
        self.register_static_base_stats(id);
        self.register_live_static_source(id);
        self.register_ability_source(id);
        self.register_hand_size_source(id);
        if self.state.objects[id as usize].card.is_attachment_source()
            || characteristic_layers::has_equipment_form(self, id)
            || returned_auras::row(self, id).is_some()
        {
            self.state.attachment_sources.push(id);
        }
        self.register_ability_target_source(id);
        self.register_battlefield_observer_indexes(id, false);
        self.register_remaining_static_sources(id);
        if self.state.objects[id as usize]
            .card
            .static_fragments()
            .any(library_top::reveals_library_top)
        {
            self.register_continuous_library_reveal(id);
        }
    }

    pub(super) fn register_chosen_link_triggers(&mut self, id: CardId) {
        self.register_expend_source(id);
        self.register_bend_source(id);
        self.register_activation_observer(id);
        self.register_ability_target_source(id);
        self.register_battlefield_observer_indexes(id, true);
    }

    fn register_battlefield_observer_indexes(&mut self, id: CardId, already_registered: bool) {
        let card = self.state.objects[id as usize].card;
        let acquired = borrowed_activations::chosen_trigger_donor(self, id);
        let copied = copied_triggers::templates(self, id);
        let triggers = || {
            card.triggers()
                .iter()
                .chain(
                    acquired
                        .into_iter()
                        .flat_map(|grant| grant.definition.triggers())
                        .filter(|a| copied_triggers::is_donor_trigger(a)),
                )
                .chain(copied.as_ref().into_iter().flat_map(|view| {
                    view.templates()
                        .iter()
                        .filter_map(|template| template.trigger())
                }))
        };
        let register = |sources: &mut Vec<CardId>| {
            if !already_registered || !sources.contains(&id) {
                sources.push(id);
            }
        };
        if triggers().any(|a| {
            matches!(
                a.condition.event(),
                TriggerCondition::OtherCreatureCountersAdded { .. }
                    | TriggerCondition::FirstOtherControlledPermanentCountersAddedThisTurn { .. }
                    | TriggerCondition::OtherCreatureCounterPlacedByYou { .. }
                    | TriggerCondition::CounterPlacedByYou { .. }
                    | TriggerCondition::ControlledCreatureCountersPlaced { .. }
                    | TriggerCondition::ControlledCreatureCounterPlaced(_)
                    | TriggerCondition::OtherControlledCreatureCounterPlaced(_)
                    | TriggerCondition::ControlledPermanentPlusOneCountersPlaced
                    | TriggerCondition::CounterBatchOnControlledSubtype { .. }
                    | TriggerCondition::LoyaltyPlacedOnControlledPlaneswalkers
                    | TriggerCondition::CounterBatchPlacedByYou { .. }
                    | TriggerCondition::CounterPlacedByYouOnControlledSubtypes { .. }
                    | TriggerCondition::CountersPlacedOnRecipientByYou
                    | TriggerCondition::PlayerCountersReceived(_)
                    | TriggerCondition::CreatureCountersPutByYou
                    | TriggerCondition::StateCounterAtLeast { .. }
                    | TriggerCondition::StateControllerLacksLegendarySubtype(_)
                    | TriggerCondition::StateControllerLacksPermanentWithCounter(_)
            )
        }) {
            register(&mut self.state.counter_sources);
        }
        if triggers().any(|a| {
            matches!(
                a.condition.event(),
                TriggerCondition::AttachedCreatureBecomesTapped
                    | TriggerCondition::AttachedPermanentBecomesTapped
                    | TriggerCondition::ControlledCreaturesBecomeTapped
                    | TriggerCondition::ControlledPermanentBecomesTapped { .. }
                    | TriggerCondition::ControlledPermanentOfSubtypeBecomesTapped(_)
                    | TriggerCondition::ControlledPermanentsOfSubtypeTapped { .. }
                    | TriggerCondition::ControlledCreatureFirstTapOwnTurn
                    | TriggerCondition::OpponentCreatureTappedByYou { .. }
                    | TriggerCondition::OpponentCreatureTappedOutsideDeclaration
            )
        }) || card.static_fragments().any(|fragment| {
            matches!(
                fragment,
                crate::cards::StaticAbilityFragment::OtherControlledColoredCreatureTapTrigger { .. }
            )
        }) {
            register(&mut self.state.tap_sources);
        }
        if triggers().any(|a| a.condition.event() == TriggerCondition::EvidenceCollected) {
            self.register_evidence_source(id);
        }
        if triggers().any(|a| {
            matches!(
                a.condition.event(),
                TriggerCondition::CreatureExploresYou
                    | TriggerCondition::CreatureExploresCardYou { .. }
            )
        }) {
            self.register_explore_source(id);
        }
        if triggers().any(|ability| {
            matches!(
                ability.condition.event(),
                TriggerCondition::CreatureAttacksYou { .. }
                    | TriggerCondition::CreaturesAttackYou
                    | TriggerCondition::CreatureAttacksYouOrPlaneswalker
                    | TriggerCondition::NonflyingCreatureAttacksYouOrPlaneswalker
                    | TriggerCondition::EachCreatureAttacksYou
                    | TriggerCondition::OpponentAttacksYourPlaneswalkers
                    | TriggerCondition::OpponentAttacksControlledPlaneswalker
                    | TriggerCondition::CreaturesAttackYouOrPlaneswalkersAtLeast(_)
                    | TriggerCondition::PlayerAttacksWithAtLeast(_)
                    | TriggerCondition::OwnedCommanderEntersOrAttacks
                    | TriggerCondition::OpponentAttacked
                    | TriggerCondition::YouAttack
                    | TriggerCondition::AttackWith { .. }
                    | TriggerCondition::FirstAttackWithTotalPowerAtLeast(_)
                    | TriggerCondition::AttackPlayer(_)
                    | TriggerCondition::AttackPlayerExcludingSubtype(_)
                    | TriggerCondition::AttackPlayerWithPowerAtLeast(_)
                    | TriggerCondition::AttackPlayerWithEquippedCreatures
                    | TriggerCondition::AttackPlayerOrPlaneswalkerWithPowerAtMost(_)
                    | TriggerCondition::ControlledCreatureAttacksAlone
                    | TriggerCondition::SelfAttacksWithOneCompanion
                    | TriggerCondition::ControlledSubtypeAttacksAlone(_)
                    | TriggerCondition::ControlledCreatureAttacksOrBlocks
                    | TriggerCondition::ControlledCreatureAttacks
                    | TriggerCondition::ControlledCreatureAttacksOrEntersAttacking
                    | TriggerCondition::OtherControlledToxicCreatureAttacks
                    | TriggerCondition::OtherControlledCreatureAttacks
                    | TriggerCondition::ControlledNontokenCreatureTypeAttackDeclaration(_)
                    | TriggerCondition::ControlledSubtypeAttacks { .. }
                    | TriggerCondition::ControlledSubtypeAttacksAny(_)
                    | TriggerCondition::ControlledCreatureAttacksWithKeyword(_)
                    | TriggerCondition::CreatureAttacksWithKeyword { .. }
                    | TriggerCondition::ControlledCreatureAttacksWithEqualPowerToughness
                    | TriggerCondition::ControlledCreatureAttacksMatching { .. }
                    | TriggerCondition::ControlledNontokenCreatureAttacks
                    | TriggerCondition::ControlledCreatureAttacksWithPowerAtMost(_)
                    | TriggerCondition::ControlledCreatureAttacksWithCounter(_)
                    | TriggerCondition::ControlledCreatureAttacksPlayerAlone
                    | TriggerCondition::AnyCreatureBlocks
                    | TriggerCondition::OpponentCreatureBlocksSmall
                    | TriggerCondition::SourceOrEquippedCreatureBecomesBlocked
                    | TriggerCondition::EquippedCreatureBecomesBlocked
                    | TriggerCondition::EquippedCreatureBecomesBlockedByColorless
                    | TriggerCondition::EquippedCreatureBlocksOrBecomesBlocked
                    | TriggerCondition::ControlledSubtypeBecomesBlocked(_)
                    | TriggerCondition::ControlledCreatureBecomesBlocked
                    | TriggerCondition::ControlledKeywordCreatureBecomesBlocked(_)
                    | TriggerCondition::ControlledEquippedCreatureAttacks
                    | TriggerCondition::OtherControlledEquippedCreatureAttacksOrDies
                    | TriggerCondition::CreatureExertedByYou
            )
        }) {
            register(&mut self.state.attack_sources);
        }
        if triggers().any(|ability| {
            ability.condition.origin() != Some(TargetZone::Graveyard)
                && ability.condition.event() == TriggerCondition::ControlledStackItemCounteredSpell
        }) {
            register(
                self.state
                    .roles
                    .get_or_insert_default()
                    .spell_counter_sources
                    .get_or_insert_default(),
            );
        }
        if triggers()
            .any(|ability| ability.condition.event() == TriggerCondition::OpponentTakesPermanent)
        {
            register(
                self.state
                    .roles
                    .get_or_insert_default()
                    .control_change_sources
                    .get_or_insert_default(),
            );
        }
        if triggers()
            .any(|ability| ability.condition.event() == TriggerCondition::ControlledCreatureFights)
        {
            self.state
                .roles
                .get_or_insert_default()
                .fight_sources
                .register(id, already_registered);
        }
        if triggers().any(|ability| {
            ability.condition.origin() != Some(TargetZone::Graveyard)
                && matches!(
                    ability.condition.event(),
                    TriggerCondition::Scried
                        | TriggerCondition::ScryOrSurveil
                        | TriggerCondition::Surveilled
                        | TriggerCondition::FirstSurveilThisTurn
                        | TriggerCondition::ScryToBottom
                )
        }) {
            self.state.scry_sources.register(id, already_registered);
        }
        if triggers().any(|ability| {
            matches!(
                ability.condition.event(),
                TriggerCondition::BecomesRenowned { .. }
            )
        }) {
            self.state.renown_sources.register(id, already_registered);
        }
        if triggers().any(|ability| {
            ability.condition.origin() != Some(TargetZone::Graveyard)
                && ability.condition.event() == TriggerCondition::FirstInvestigateThisTurn
        }) {
            self.state
                .investigate_sources
                .register(id, already_registered);
        }
        if triggers().any(|ability| {
            ability.condition.origin() != Some(TargetZone::Graveyard)
                && matches!(
                    ability.condition.event(),
                    TriggerCondition::CardDrawn { .. }
                        | TriggerCondition::FirstCardDrawnInOwnDrawStep
                        | TriggerCondition::LibrarySearched { .. }
                        | TriggerCondition::DiscoveredYou
                )
        }) {
            register(&mut self.state.draw_sources);
        }
        if triggers().any(|ability| {
            matches!(
                ability.condition.event(),
                TriggerCondition::Discarded { .. }
                    | TriggerCondition::Cycled { .. }
                    | TriggerCondition::FirstDiscardEachTurn
                    | TriggerCondition::DiscardedKinds { .. }
                    | TriggerCondition::NontokenSacrificedOrPermanentDiscarded(_)
                    | TriggerCondition::DiscardedSubtypeOrDisturb(_)
                    | TriggerCondition::DiscardedKindsOneOrMore { .. }
                    | TriggerCondition::DiscardedExcludingKinds { .. }
                    | TriggerCondition::DiscardedOneOrMoreExcludingKinds { .. }
            )
        }) {
            self.state.discard_sources.register(id, already_registered);
        }
        if triggers().any(|ability| {
            matches!(
                ability.condition.event(),
                TriggerCondition::PlayerDamaged { .. }
                    | TriggerCondition::AttachedPlayerDamaged
                    | TriggerCondition::CreatureDealsCombatDamageToEnchantedPlayer
                    | TriggerCondition::CombatDamageToController
                    | TriggerCondition::CreatureDamaged { .. }
                    | TriggerCondition::PermanentDamaged { .. }
                    | TriggerCondition::ExcessNoncombatDamageToCreatures { .. }
                    | TriggerCondition::ExcessDamageToCreatureOrPlaneswalker { .. }
                    | TriggerCondition::SelfDamaged
                    | TriggerCondition::SelfCombatDamaged
                    | TriggerCondition::SelfDamagedAtLeast(_)
                    | TriggerCondition::SelfDamagedBySource
                    | TriggerCondition::SelfDamagedBySourceTrackController
                    | TriggerCondition::OpposingSourceDamagesYouOrControlledPermanent
                    | TriggerCondition::AttachedCreatureDamaged
                    | TriggerCondition::ControlledSpellDamagesSoleCreatureTarget
                    | TriggerCondition::ControlledSpellDealsDamage
                    | TriggerCondition::ControlledInstantSorceryDealsDamage
                    | TriggerCondition::ControlledInstantSorceryDamagesOpponent
                    | TriggerCondition::ControlledInstantSorceryDamagesOpponentOrBattle
                    | TriggerCondition::ControlledColorSpellOrPlaneswalkerDamagesOpponent(_)
                    | TriggerCondition::ControlledCombatDamageCohort(_)
                    | TriggerCondition::ControlledCreatureCombatDamagesPlaneswalker
                    | TriggerCondition::ControlledDeathtouchCreatureDamagesPlaneswalker
                    | TriggerCondition::ControlledDeathtouchCreatureDamagesPlayerOrPlaneswalker
                    | TriggerCondition::ControlledNoncombatDamageMatchesCreatureToughness
                    | TriggerCondition::SourceDealtDamage
                    | TriggerCondition::SourceDealtDamageAtLeast(_)
                    | TriggerCondition::SourceDealtDamageToCreature { .. }
                    | TriggerCondition::SourceDealtDamageToOneOrMoreCreatures
                    | TriggerCondition::SourceDealtCombatDamageToOneOrMoreBlockers
                    | TriggerCondition::SourceDealtDamageToPlaneswalker
                    | TriggerCondition::SourceDealtCombatDamage
                    | TriggerCondition::SourceDealtCombatDamageToCreature
                    | TriggerCondition::AttachedDealtDamage
                    | TriggerCondition::AttachedDealtCombatDamage
                    | TriggerCondition::AttachedDealtCombatDamageToCreature
                    | TriggerCondition::AttachedDealtCombatDamageToPlayerOrBattle
                    | TriggerCondition::AttachedDealtCombatDamageToPlayer
                    | TriggerCondition::ControlledCreatureCombatDamageOwnTurn
            )
        }) {
            register(&mut self.state.damage_sources);
        }
        if triggers().any(|ability| {
            matches!(
                ability.condition.event(),
                TriggerCondition::LifeGained { .. }
                    | TriggerCondition::SelfEntersOrYouGainLife
                    | TriggerCondition::LifeLost { .. }
                    | TriggerCondition::LifeLostExactly { .. }
                    | TriggerCondition::FirstLifeLostThisTurn
                    | TriggerCondition::LifePaid { .. }
                    | TriggerCondition::LifeGainedOrLostOwnTurn
                    | TriggerCondition::LifeGainedFromWhiteInstantSorcery
            )
        }) {
            register(&mut self.state.life_sources);
        }
        if triggers().any(|ability| {
            Self::observes_death_or_sacrifice(ability)
                || matches!(
                    ability.condition.event(),
                    TriggerCondition::PermanentCardsEnterYourGraveyard
                        | TriggerCondition::CreatureCardsEnterYourGraveyard
                        | TriggerCondition::CreatureCardsEnterAnyGraveyard
                        | TriggerCondition::CreatureCardEntersAnyGraveyardExceptFromBattlefield
                        | TriggerCondition::CardEntersGraveyard(_)
                        | TriggerCondition::LandCardEntersYourGraveyard
                        | TriggerCondition::CreatureCardEntersYourGraveyard
                        | TriggerCondition::CreatureCardEntersOpponentGraveyard
                        | TriggerCondition::LandCardsEnterYourGraveyard
                        | TriggerCondition::FirstLandCardsEnterYourGraveyard
                        | TriggerCondition::PermanentCardEntersYourGraveyardFromLibrary
                        | TriggerCondition::CardsEnterYourGraveyardFromLibrary
                        | TriggerCondition::LandCardsEnterYourGraveyardFromLibrary
                        | TriggerCondition::CreatureCardsEnterYourGraveyardFromLibrary
                        | TriggerCondition::ControlledCreaturesOrGraveyardCardsExiled
                        | TriggerCondition::CardsExiledFromBattlefieldOrGraveyard
                        | TriggerCondition::CardsPutIntoExile
                        | TriggerCondition::OtherControlledNonlandReturnedToOwnersHand
                        | TriggerCondition::NoncreaturePermanentsReturnedToHand
                        | TriggerCondition::SelfLeaves
                        | TriggerCondition::SelfBecomesUnattachedFromPermanent
                        | TriggerCondition::BattlefieldDeparture(_)
                        | TriggerCondition::BattlefieldDepartureBatch(_)
                        | TriggerCondition::CreatureDiesWithMinimumToughness { .. }
                        | TriggerCondition::CreatureBlockingSourceDies
                        | TriggerCondition::OpponentHighestPowerCreatureDies
                        | TriggerCondition::OtherControlledEquippedCreatureAttacksOrDies
                        | TriggerCondition::ChosenCreatureLeaves
                )
        }) {
            register(&mut self.state.death_sources);
        }
        if triggers().any(|ability| {
            ability.condition.origin() != Some(TargetZone::Graveyard)
                && matches!(
                    ability.condition.event(),
                    TriggerCondition::AtStep { .. }
                        | TriggerCondition::AtStepWithLinkedExile { .. }
                        | TriggerCondition::DayNightChanged
                        | TriggerCondition::DungeonCompleted
                        | TriggerCondition::YouForetell
                        | TriggerCondition::Chapter { .. }
                        | TriggerCondition::OwnUntapStepUntaps
                        | TriggerCondition::SelfBecomesUntapped
                )
        }) {
            register(&mut self.state.step_sources);
        }
        if triggers().any(|ability| {
            ability.condition.origin() != Some(TargetZone::Graveyard)
                && matches!(
                    ability.condition.event(),
                    TriggerCondition::SpellCast { .. }
                        | TriggerCondition::SpellCastUsingSourceMana(_)
                        | TriggerCondition::InstantSorceryCastOrCopied(_)
                        | TriggerCondition::SpellCastOrLandPlayed
                        | TriggerCondition::SpellCastOrLandPlayedBy(_)
                        | TriggerCondition::SpellCastOrLandPlayedSharingLinkedType(_)
                        | TriggerCondition::EnchantedPlayerCastsChosenName
                        | TriggerCondition::EnchantedPlayerCastsNonfirstOrCopiesSpell
                        | TriggerCondition::OpponentCastsOrActivatesChosenName
                        | TriggerCondition::OpponentCastsChosenName
                        | TriggerCondition::OpponentCastsMatchingOwnGraveyardName { .. }
                        | TriggerCondition::ModalSpellCastByYou
                        | TriggerCondition::FaceDilemma(_)
                        | TriggerCondition::FirstSpellKindOrOtherCreatureType { .. }
                )
        }) {
            register(&mut self.state.cast_sources);
        }
    }

    // Registration indexes printed candidates. Actual use still checks the
    // source's zone, controller, mode, and whether the ability is available.
    fn indexed_static_fragment(fragment: &crate::cards::StaticAbilityFragment) -> bool {
        use crate::cards::StaticAbilityFragment as F;

        matches!(
            fragment,
            F::ControlledInstantSorcerySplitSecond
                | F::PermanentsCantPhaseIn
                | F::ControlledInstantSorceryKeywords(_)
                | F::ControlledInstantSorcerySubtypeKeywords { .. }
                | F::ControlledInstantSorceryColorKeywords { .. }
                | F::ReplaceLifePaymentWithLibraryExile
                | F::NoSpellsOrNonmanaDuringCombat
                | F::OpponentsWhoAttackedControllerOrPlaneswalkerCannotCast
                | F::OpponentSorceryTimingOnly
                | F::OpponentNoncreatureSpellManaValueLimitedByLands
                | F::OpponentSpellMinimumManaValue(_)
                | F::OpponentSpellsMustHaveOddManaValue
                | F::ControllerCannotCastNoncreatureSpells
                | F::EmblemOpponentsCannotCastNoncreatureSpells
                | F::Storied
                | F::Ascend
                | F::StartYourEngines
                | F::ReuseExhaustBeforeFirstActivationOwnTurn
                | F::NinjutsuActivationReduction(_)
                | F::OtherControlledExhaustGenericReduction(_)
                | F::ArtifactTokenActivationReduction(_)
                | F::ControlledActivationReduction { .. }
                | F::ControllerNonmanaActivationReduction { .. }
                | F::GraveyardCreatureActivationReduction(_)
                | F::CyclingZeroManaAtHandSize(_)
                | F::BoastTwiceOnOwnTurn
                | F::BoastReductionPerControlledSubtype(_)
                | F::EquipmentAbilityTargetReduction(_)
                | F::OtherEquipActivationReduction(_)
                | F::EquipActivationReductionIf { .. }
                | F::ChosenPlaneswalkerHexproof
                | F::ChosenPlaneswalkerDamageLoyaltyFloor
                | F::LoyaltyPlaneswalkerCreature
                | F::EquipmentRecipientToughnessAtLeast(_)
                | F::ControlledLandTapManaBonus(_)
                | F::ControlledLandSubtypeTapManaBonus { .. }
                | F::ControlledCreatureTapManaBonus(_)
                | F::ControlledCreatureEntryTappedAttacking
                | F::GrantChosenLinkedCreatureAbilities
                | F::ControlledLandColorlessTapManaBonus
                | F::ControlledPermanentColorlessTapManaBonus
                | F::ControlledArtifactTokenTapManaBonus
                | F::ControlledNonlandTapManaBonus
                | F::ControlledLandProducedTypeTapManaBonus
                | F::AttachmentManaBonus(_)
                | F::BasicLandTapManaBonus(_)
                | F::LandTapManaBonus(_)
                | F::ControlledBasicLandManaMultiplier(_)
                | F::ControlledTapManaMultiplier(_)
                | F::LimitLandManaToOneColorless
                | F::DoubleDrawExceptFirst
                | F::DoubleDraw
                | F::DoubleDrawAndLoseOneLifeWithEmptyHand
                | F::ReplaceOpponentDrawExceptFirstWithOwnDraw
                | F::ScryBeforeControlledCreatureExplores
                | F::ConditionalDoubleDraw(_)
                | F::AdditionalDrawWithAtMostOneCard
                | F::AdditionalTriggers { .. }
                | F::AttachmentAttackingKeywords(..)
                | F::AttachedAttackerMustBeBlocked
                | F::AttachedAttackerMustBeBlockedByType(_)
                | F::RequireAttacksAgainstAttachedController
                | F::RequireAnAttackAgainstControllerOrPlaneswalker
                | F::AttachedCreatureAttacksEachCombat
                | F::AttachedCreatureBlocksEachCombat
                | F::AttachedCreatureCantAttackAlone
                | F::AttachedCreatureUnblockableWhileAttackingAlone
                | F::AttachedCreatureUnblockableWithPowerAtMost(_)
                | F::AttachedForbiddenBlocker(_)
                | F::AttachedCannotBeBlockedByPowerAtLeast(_)
                | F::AttachedCanBlockOnlyFlying
                | F::AttackControllerTax { .. }
                | F::AttackControllerOrPlaneswalkerTax { .. }
                | F::BlockTaxWhileAttacking(_)
                | F::SourceCombatDeclarationTax(_)
                | F::AttackReturnControlledEnchantment
                | F::OpponentNoncreatureSpellTax(_)
                | F::OpponentNoncreatureSpellTaxAtManaValue { .. }
                | F::OpponentSpellTaxDuringOwnTurn(_)
                | F::OpponentSpellKindTax { .. }
                | F::ControllerCreatureSpellTax(_)
                | F::NoncreatureSpellTax(_)
                | F::SpellTaxPerPriorCast
                | F::OpponentCannotCastLinkedNames
                | F::OpponentCannotCastChosenName
                | F::OpponentCannotCastAbilityLinkedNames(_)
                | F::OpponentNamedSpellTax(_)
                | F::NamedSpellReduction(_)
                | F::EnchantedPlayerNamedSpellTax(_)
                | F::OptionalLifeForColoredPermanent(_)
                | F::OpponentGraveyardOrExileSpellTax(_)
                | F::ExileCastForZeroOncePerTurn
                | F::CounterLimitedZeroCast(_)
                | F::SpellAlternativeManaCost(_)
                | F::SubtypeSpellAlternativeManaCost { .. }
                | F::SpellAlternativeEvidenceCost(_)
                | F::GrantGraveyardBeamMeUp
                | F::AttachedCannotBeBeamedUp
                | F::SpellCastLimit(_)
                | F::NoncreatureSpellCastLimit(_)
                | F::ControllerOwnTurnSpellCastLimit(_)
                | F::GraveyardCardsCannotBeTargeted
                | F::OpponentLandTargetingProhibited
                | F::OpponentOwnLibrarySearchProhibited
                | F::OpponentLibrarySearchTopFour
                | F::OpponentCausedDiscardAndSacrificeProhibited
                | F::OpponentCausedDiscardMayRevealToLibraryTop
                | F::GrantMadnessToOwnedVampireCreatures
                | F::OpponentGraveyardLandPlaysProhibited
                | F::ControllerLandPlaysProhibited
                | F::GraveyardPermanentEntryProhibited
                | F::GraveyardCreatureEntryProhibited
                | F::CastFromGraveyardProhibited
                | F::GraveyardActivationsProhibited
                | F::NonlandEntryFromGraveyardOrLibraryProhibited
                | F::CreatureEntryFromGraveyardOrLibraryProhibited
                | F::ExileUncastCreatureEntries
                | F::CastFromGraveyardOrLibraryProhibited
                | F::OpponentNonhandCastProhibited
                | F::AttackingSourceProhibitsDefenderCasting
                | F::ControllerHandPlayProhibited
                | F::NoncreatureGraveyardOrExileCastsProhibited
                | F::ControllerCannotCastPermanentSpells
                | F::SpellCastLimitExceptCreatureType { .. }
                | F::OpponentSpellsTargetingSourceLifeCost(_)
                | F::OpponentSpellsTargetingSourceGenericCost(_)
                | F::OpponentSpellsTargetingSourceReduction(_)
                | F::ControlledSpellsTargetingEnchantedPlayerReduction(_)
                | F::OpposingSpellTaxPerControlledKeywordCreature { .. }
                | F::ControlledPermanentTargetTax { .. }
                | F::OpponentSpellTargetBundleTax { .. }
                | F::OpponentSpellTargetingControllerOrPermanentTax(_)
                | F::OpponentTargetSubtypeBundleTax { .. }
                | F::SpellCostPerTarget { .. }
                | F::ControlledSpellsTargetingCreatureReduction(_)
                | F::ControlledInstantSorceryReductionPerTargetCreature(_)
                | F::ChosenCardTypeSpellTax(_)
                | F::NamedActivationGenericIncrease(_)
                | F::OpponentPlaneswalkerLoyaltyActivationTax(_)
                | F::PlaneswalkerLoyaltyActivationsProhibited
                | F::EnchantedPlayerNonmanaNonloyaltyActivationsProhibited
                | F::SourceManaActivationAdditionalLife(_)
                | F::NamedNonmanaActivationGenericIncrease(_)
                | F::OpponentNonmanaActivationTaxDuringOwnTurn(_)
                | F::ActivatedPermanentKindsProhibited(_)
                | F::OpponentActivatedPermanentKindsProhibited(_)
                | F::AttachedActivationsProhibited
                | F::EntryChosenPermanentActivationsProhibited
                | F::AttachedNonmanaActivationsProhibited
                | F::AttachedCannotCrewVehicles
                | F::PlotCostReduction(_)
                | F::ForetellAnyTurnWithReduction(_)
                | F::HandNonlandsGainForetell { .. }
                | F::RoomUnlockReduction(_)
                | F::ExpiringManaBecomesRed
                | F::ExpiringManaBecomesBlack
                | F::ExpiringManaBecomesColorless
                | F::PlotFromLibraryTop
                | F::TapMana { .. }
                | F::OtherControlledSubtypeTapManaActivation { .. }
                | F::ControlledArtifactFood(_)
                | F::OtherCreaturesFood(_)
                | F::ControlledArtifactActivation(_)
                | F::ControlledLandActivation(_)
                | F::GraveyardArtifactActivation(_)
                | F::GraveyardCreatureScavenge(_)
                | F::HandCreatureActivation(_)
                | F::ControlledCreatureActivation(_)
                | F::ControlledCreatureKeywordActivation { .. }
                | F::ControlledCreatureKeywordGrant { .. }
                | F::OtherControlledCreatureKeywordGrant { .. }
                | F::ControlledSubtypeActivation { .. }
                | F::SubtypeActivation { .. }
                | F::ControlledNontokenCreatureActivation(_)
                | F::ControlledFaceDownCreatureActivation(_)
                | F::ChosenBasicLandType
                | F::ChosenBasicLandTypeInAddition
                | F::ControlledLandsAllBasicTypes
                | F::AllLandsGainBasicType(_)
                | F::ControlledNontokenArtifactsAreLands
                | F::ControlledNontokenCreaturesGainLandType(_)
                | F::ControlledNonlandPermanentsAreArtifacts
                | F::NonbasicLandTypeWhileCounter { .. }
                | F::NonbasicLandsEnterTapped
                | F::OpponentNonbasicLandsEnterTapped
                | F::OpponentSnowLandsEnterTapped
                | F::CreaturesEnterTappedExceptSubtype(_)
                | F::EnchantedPlayerCreaturesEnterTapped
                | F::ControlledNonlandAllColors
                | F::SpellImprovise(_)
                | F::EntryMode(_)
                | F::SourceEntryModeActivation { .. }
                | F::SourceCelebrationCreatureForm { .. }
                | F::SpellDelve(_)
                | F::OtherSubtypeEntryCounters(_)
                | F::ControlledSubtypeEntryCounters { .. }
                | F::ControlledCreatureSubtypeEntryCounters { .. }
                | F::OtherSubtypeEntryCountersAfterOpponentLifeLoss { .. }
                | F::OtherControlledEntryCountersByManaValue { .. }
                | F::ControlledCreatureEntryCountersForLandsEntered
                | F::OtherControlledCreatureEntryCountersByStat { .. }
                | F::OtherControlledCreatureEntryCountersForTreasureMana
                | F::ControlledAdventureCreatureEntryCounter
                | F::OtherControlledNonHumanEntryCounter
                | F::OtherControlledChosenCreatureEntryCounter
                | F::ControlledLegendaryCreatureEntryCounter(_)
                | F::ControlledPlaneswalkerEntryLoyalty
                | F::ControlledPlaneswalkerLoyaltyTwice
                | F::AttacksEachCombat
                | F::AttacksEachCombatUnless(_)
                | F::ControlledAttacksRequireSubtype(_)
                | F::BlocksEachCombat
                | F::OpponentBlockersMustHaveOddManaValue
                | F::ControlledAdditionalBlocks(_)
                | F::MustBeBlockedByAll
                | F::ControlledSubtypeAttacksEachCombat(_)
                | F::OtherControlledSubtypeAttacksEachCombat(_)
                | F::ControlledCreaturesAttackEachCombat
                | F::CantAttackAlone
                | F::CanAttackOnlyAlone
                | F::Unleash
                | F::AttackRequiresDefenderEnchantment
                | F::AttackRequiresDefenderLandType(_)
                | F::CannotAttackDuringExtraTurns
                | F::CantBlockAlone
                | F::FlyingCombatRestriction
                | F::FlyingCannotAttackControllerOrPlaneswalkers
                | F::AttackersRequireFlyingOrIslandwalk
                | F::AuraEnchantedCantAttackController
                | F::CannotBeBlockedBySubtype(_)
                | F::CannotBeBlockedByCreaturesOfColor(_)
                | F::OnlyBlockedByCreaturesOfSubtype(_)
                | F::ForbiddenBlocker(_)
                | F::ControlledSubtypeCannotBeBlockedByKeyword { .. }
                | F::ControlledSubtypesBlockedOnlyByGroup(_)
                | F::ControlledSubtypeCannotBeBlockedBySubtype { .. }
                | F::SubtypeCannotBeBlockedBySubtype { .. }
                | F::ControlledPermanentsIgnoreLegendRule
                | F::ControlledSubtypeIgnoresLegendRule(_)
                | F::CannotBeBlockedIfSourcePowerAtMost(_)
                | F::CannotBeBlockedAfterHistoricCast
                | F::CannotBeBlockedByCreaturesWithLessPower
                | F::CannotBlockAttackersWithPowerAtLeast(_)
                | F::CannotBlockAttackersWithPowerAtMost(_)
                | F::CannotBeBlockedByCreaturesWithPowerAtLeast(_)
                | F::CannotBeBlockedByCreaturesWithPowerAtMost(_)
                | F::CannotBeBlockedByCreaturesWithPowerBelow(_)
                | F::MustBeBlockedByEachDefenderOrNone
                | F::AttachedAttackerMustBeBlockedByAll
                | F::CannotBeBlockedByCreaturesWithKeyword(_)
                | F::ControlledCreaturesCannotBeBlockedIfPowerOrToughnessAtMost(_)
                | F::ControlledCreaturesWithPlusOneCountersCannotBeBlocked
                | F::ControlledCreaturesWithPowerAtLeastMaxOneBlocker(_)
                | F::ControlledCreaturesCannotBeBlockedByPower { .. }
                | F::SourceConditionalWard { .. }
                | F::ConditionalWard { .. }
                | F::CounterBearingPermanentWard { .. }
                | F::ControlledPermanentWard { .. }
                | F::OwnTurnSourceAndKindCreatureWard { .. }
                | F::ControlledTransformedKeywordsAndWard { .. }
                | F::ControlledCreatureTrigger { .. }
                | F::OwnedCommanderCreatureTrigger { .. }
                | F::ControlledCreatureSubtypeEntryTrigger { .. }
                | F::ControlledCreatureSubtypeAttackTrigger { .. }
                | F::OpposingCreatureTargetTrigger { .. }
                | F::ControlledArtifactCreatureTrigger { .. }
                | F::OtherEnchantmentStepTrigger(_)
                | F::OtherControlledColoredCreatureTapTrigger { .. }
                | F::ControlledSubtypeCastTrigger { .. }
                | F::HarnessedTrigger(..)
                | F::SourceConditionalAttackTrigger { .. }
                | F::SourceConditionalDeathTrigger { .. }
                | F::PlayerHexproofIfSourceCounter { .. }
                | F::PlayerHexproof
                | F::PlayerHexproofOnYourTurn
                | F::OpponentsVentureOncePerTurn
                | F::AdditionalOwnedDungeonRoomTrigger
                | F::PlayerProtectionFromOpponents
                | F::PlayerProtectionFromChosenName
                | F::ActivateControlledCreaturesAsHaste
                | F::CantLoseGame
                | F::ReplaceGameLossWithExileAndStartingLife
                | F::CantLoseGameAndOpponentsCantWin
                | F::EmblemCantLoseGameAndOpponentsCantWinWhileControlsPlaneswalkerSubtype(_)
                | F::CantLoseFromNonpositiveLife
                | F::OpposingCreatureHexproofAndWardDisabled
                | F::IgnoreOpposingHexproof
                | F::ControlledSpellsUncounterable(_)
                | F::SpellsCastByControllerUncounterableAtLeast(_)
                | F::ControlledKeywordSpellsUncounterable(_)
                | F::StackItemsCannotBeCountered
                | F::SpellsCannotBeCountered
                | F::ControlledNoncreatureSpellsCannotBeCountered
                | F::ControlledSpellsCasualty { .. }
                | F::NoncreatureConspire
                | F::ConvokeCreatureSpells
                | F::ConvokeArtifactSpells
                | F::ConvokeNoncreatureSpells
                | F::ConvokeSpellsFromExile
                | F::SelfUntap(_)
                | F::MaySkipOwnUntap
                | F::OpponentUntapStepLimit(_)
                | F::UntapDuringOtherUntapSteps
                | F::UntapControlledCreaturesDuringOtherUntapSteps
                | F::UntapControlledCreaturesAndLandsDuringOtherUntapSteps
                | F::UntapControlledCreaturesWithPlusOneCountersDuringOtherUntapSteps
                | F::UntapControlledPermanentsDuringOtherUntapSteps
                | F::DrawDuringOtherDrawSteps
                | F::CounterProhibition(_)
                | F::PermanentCounterKindProhibition { .. }
                | F::PlayerCounterProhibition { .. }
                | F::LifeGainAdditional(_)
                | F::LifeGainDouble
                | F::OpponentLifeGainBecomesLoss
                | F::TransformOnLethalLifeLoss { .. }
                | F::OpponentLifeLossDoubleOnOwnTurn
                | F::OpponentMillAdditional(_)
                | F::FirstCoinFlipsHeads
                | F::SkipExtraTurns
                | F::NoMaximumHandSize
                | F::PlayersNoMaximumHandSize
                | F::MaximumHandSize(_)
                | F::AdjustMaximumHandSize { .. }
                | F::AdditionalLandPlays(_)
                | F::AdditionalLandPlaysForEachPlayer(_)
                | F::AdditionalArtifactOrCreatureEntryTriggers
                | F::ConditionalAdditionalLandPlays { .. }
                | F::DamageCantBePrevented
                | F::CombatDamageCantBePrevented
                | F::ControlledCreatureCombatDamageCantBePrevented
                | F::RetainDamageDuringCleanup
                | F::RetainManaColor(_)
                | F::CantGainLife
                | F::CantPayLifeForSpellsOrNonmanaAbilities
                | F::CantPayLifeOrSacrificeNonlandsForSpellsOrAbilities
                | F::OpponentsCantGainLife
                | F::EnchantedPlayerCantGainLife
                | F::LookAtOpponentFaceDownCreatures
                | F::OpponentFaceUpProhibitedOnOwnTurn
                | F::ChosenModifier(..)
                | F::ChosenTypeKeywords(..)
                | F::ChosenTypeKeywordsWithCitysBlessing(..)
                | F::EntryChosenPermanentBonus(_)
                | F::EntryChosenPermanentKeywords(_)
                | F::ProtectionFromChosenManaValueParity
                | F::ProtectionExceptChosenManaValue
                | F::AttachedAllCreatureTypes
                | F::AttachmentCombatToughnessIfGreater
                | F::AttachmentCombatToughnessWithKeyword(_)
                | F::ControlledMenaceRequiresThreeBlockers
                | F::ControlledCreaturesLethalByPower
                | F::CounterRule(..)
                | F::CreatureGroupBonus { .. }
                | F::CreatureGroupTapStateBonus { .. }
                | F::ControlledCreaturesWithCounterBonus { .. }
                | F::ControlledFaceDownCreatureBonus(_)
                | F::ControlledCreaturesWithManaValueAtMostBonus { .. }
                | F::CreatureGroupScaling { .. }
                | F::CreatureGroupRecipientScaling { .. }
                | F::ControlledCreatureBonusPerSubtype { .. }
                | F::NontokenCreatureBonusPerSameName
                | F::ControlledLegendaryCreatureBonus(_)
                | F::ControlledLegendaryCreatureBonusPerOther(_)
                | F::OtherControlledLegendaryCreatureBonus(_)
                | F::OtherControlledColorlessCreatureBonus(_)
                | F::ControlledMulticoloredCreatureBonus { .. }
                | F::ControlledLegendaryCreatureScaling { .. }
                | F::ControlledCreatureSubtype { .. }
                | F::OpposingCreatureSubtype(_)
                | F::ControlledCreatureWithCounterSubtype { .. }
                | F::ChosenCreatureSubtypeAcrossZones
                | F::AllCreatureSubtypesAcrossZones
                | F::ControlledForeignOwnedCreatureSubtype(_)
                | F::SourceOffTurnCreature
                | F::SourceNoncreatureBelowDevotion { .. }
                | F::DevotionIncrease(_)
                | F::DeathBaronLord
                | F::SaveOtherPlusOneCreatureFromDestruction
                | F::ControlledEquippedCreatureKeywords(_)
                | F::ConditionalEquippedCreatureKeywords { .. }
                | F::ControlledTappedKeywords { .. }
                | F::ControlledUntappedCreatureKeywords { .. }
                | F::ControlledOtherTappedLegendaryCreatureKeywords { .. }
                | F::OtherControlledLegendaryCreatureKeywords(_)
                | F::ControlledMulticoloredCreatureKeywords(_)
                | F::OpponentPlayerAttackerKeywords(..)
                | F::EnchantedPlayerAttackerKeywords(..)
                | F::ControlledAttackersWithoutSubtype { .. }
                | F::ControlledSubtypeUnionKeywords { .. }
                | F::ControlledEquippedSubtypeKeywords { .. }
                | F::OtherControlledSubtypeToxic { .. }
                | F::AttachmentToxic(_)
                | F::AttachmentProtectionFromSubtype(_)
                | F::AttachmentColorProtectionPreservingAuras
                | F::OtherControlledSubtypeProtection { .. }
                | F::EnchantedEquipmentGrantsBonus(_)
                | F::AttachedIntimidate
                | F::EquippedCreatureGrantsSelfKeywordsWhileUntapped(_)
                | F::ControlledToxicCreatureKeywords { .. }
                | F::GrantRiotToOtherControlledSubtype(_)
                | F::ControlledUntappedSubtypeKeywords { .. }
                | F::PlusOnePlacedKeywords { .. }
                | F::CounterKeywords(..)
                | F::OpposingCreatureKeywordProhibition(_)
                | F::ScalingModifier(_)
                | F::KeywordGrant(_)
                | F::StaticRuleGrant(_)
                | F::EntryTriggerSuppression(_)
                | F::OpponentEntryTapped(_)
                | F::ControlledEntryUntapped(_)
                | F::StaticCastRestriction(_)
                | F::Replacement(..)
                | F::CastTiming(_)
                | F::CostReduction(crate::cards::SpellReduction {
                    source_only: false,
                    ..
                })
                | F::FirstEquipZeroCost { .. }
                | F::EquipTargetReduction(_)
                | F::CantDrawCards
                | F::OpponentDrawLimit(_)
                | F::DrawLimit(_)
                | F::SkipEmptyLibraryDraws
                | F::WinInsteadOfEmptyLibraryDraw
                | F::ReplaceDrawWithTopExilePlay(_)
                | F::ReplaceDrawWithLinkedFaceDownExile
                | F::ReplaceDrawWithTopThreeChooseHandRestGraveyard
                | F::OptionalAdditionalSurveilCards(_)
                | F::ReplaceCyclingDrawWithSharedTypeCast
                | F::LinkedExileFreeCastBySubtypeUnion(_)
                | F::LinkedExileCreatureCounterCasting(_)
                | F::LinkedExilePaidCast { .. }
                | F::SourceMaxSpeedActivation(_)
                | F::SourceConditionalActivation { .. }
                | F::ControlledPlaneswalkerActivation(_)
                | F::ControlledPlaneswalkerAttackLimit
                | F::SourcePlaneswalkerAttackLimit
                | F::ControlledAttackWithoutDefender
                | F::ControlledModifiedAttackWithoutDefender
                | F::ControlledCombatDamageByGreaterToughness
                | F::ControlledCombatDamageByToughness
                | F::ControlledCombatDamageByToughnessWithKeyword(_)
                | F::ControlledCombatDamageAsUnblocked { .. }
                | F::ControlledStationWithGreaterToughness
                | F::GrantLinkedExileCreatureActivationsWithCounter(_)
                | F::PreventControlledPermanentGraveyardMove
                | F::GrantOtherPlaneswalkersSourceLoyaltyAbilities
        ) || fragment.inherits_activations()
            || crate::cards::GraveyardActivationScope::from_fragment(*fragment).is_some()
            || cast_permissions::creature_count_free_hand_cast(fragment)
            || cast_permissions::free_hand_cast(fragment)
            || cast_permissions::own_turn_free_hand_cast(fragment)
            || storm::storm_grant(fragment).is_some()
            || cast_origins::activation_mana_flexibility(fragment)
            || cast_origins::is_cast_origin_effect(fragment)
    }

    fn register_remaining_static_sources(&mut self, id: CardId) {
        let card = self.state.objects[id as usize].card;
        if card
            .replacement_effects()
            .copied()
            .any(crate::cards::ReplacementSpec::is_token_replacement)
        {
            self.state.token_replacement_sources.register(id, false);
        }
        if card.static_fragments().any(Self::indexed_static_fragment)
            || matches!(
                card.zone_replacement(),
                Some(
                    crate::cards::ZoneReplacementRule::ExileInstantSorceryCards
                        | crate::cards::ZoneReplacementRule::ExileAllCardsAndTokens
                        | crate::cards::ZoneReplacementRule::ExileControllerGraveyard
                        | crate::cards::ZoneReplacementRule::ExileControllerGraveyardCyclingCards
                        | crate::cards::ZoneReplacementRule::ExileOpponentGraveyardCards
                        | crate::cards::ZoneReplacementRule::ExileOpponentCreatureCards
                        | crate::cards::ZoneReplacementRule::ExileUncontrolledOpponentGraveyardCardsLinked
                        | crate::cards::ZoneReplacementRule::ExileOpposingCreatureDeath { .. }
                        | crate::cards::ZoneReplacementRule::ExileOpposingNontokenCreatureDeath { .. }
                        | crate::cards::ZoneReplacementRule::ExileCreatureDamagedByController
                        | crate::cards::ZoneReplacementRule::ExileCreatureDamagedBySource
                        | crate::cards::ZoneReplacementRule::ExileOpposingCreatureDeathLinked
                        | crate::cards::ZoneReplacementRule::ExileOpposingCreatureDeathPlain
                        | crate::cards::ZoneReplacementRule::ExileOpposingNontokenCreatureDeathLinked { .. }
                        | crate::cards::ZoneReplacementRule::ExileOpposingNontokenCreatureDeathCreateToken(_)
                        | crate::cards::ZoneReplacementRule::ExileOpposingNontokenCreatureDeathWithCounter(_)
                )
            )
            || copied_triggers::tap_mana_triggers(self, id).next().is_some()
        {
            self.state.static_sources.push(id);
        }
    }

    pub(super) fn creature_matches(
        &self,
        filter: CreatureFilter,
        controller: Player,
        source: ObjectRef,
        id: CardId,
    ) -> bool {
        self.characteristic_query()
            .creature_matches(filter, controller, source, id)
    }

    pub(super) fn switch_power_toughness_this_turn(&mut self, targets: &[CardId]) {
        let recipients: Vec<_> = targets
            .iter()
            .copied()
            .filter(|&id| self.on_battlefield(id))
            .map(|id| self.object_ref(id))
            .collect();
        let Some(last) = recipients.iter().map(|object| object.card as usize).max() else {
            return;
        };
        let switches = self
            .state
            .roles
            .get_or_insert_default()
            .power_toughness_switches
            .get_or_insert_default();
        let rows = &mut **switches;
        legality_work::grow_with(rows, last + 1, || None);
        for object in recipients {
            let row = &mut rows[object.card as usize];
            *row = (*row != Some(object)).then_some(object);
        }
    }

    pub(super) fn stats(&self, id: CardId) -> Stats {
        let stats = || self.characteristic_query().stats(id);
        if self
            .state
            .roles
            .as_ref()
            .is_some_and(|roles| !roles.characteristic_sources.is_empty())
        {
            ability_evaluation::during_visit(self, stats)
        } else {
            stats()
        }
    }
    // CR208.4b: characteristic definitions and setters, before modifiers/counters.

    pub(super) fn layered_stats(&self, id: CardId) -> (Stats, Stats) {
        self.characteristic_query().layered_stats(id)
    }
}
