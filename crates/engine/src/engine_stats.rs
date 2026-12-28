//! Derived layer-7 statistics: characteristic definitions, timestamped base
//! setters, additive modifiers, and final power/toughness switches.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn attachment_uses_greater_toughness(&self, id: CardId) -> bool {
        self.is_creature(id) && self.state.static_sources.iter().copied().any(|source| {
            self.on_battlefield(source)
                && !self.is_creature(source)
                && self.state.objects[source as usize].attached_to == Some(self.object_ref(id))
                && self.state.objects[source as usize].card.static_ability_groups().iter().any(|group| group.fragments.iter().any(|fragment| matches!(fragment, crate::cards::StaticAbilityFragment::AttachmentCombatToughnessIfGreater)))
                && self.continuous_fragment_available(source, |fragment| matches!(fragment, crate::cards::StaticAbilityFragment::AttachmentCombatToughnessIfGreater))
        })
    }
    // Reuse sparse event indexes for explicit graveyard observers.
    pub(super) fn register_graveyard_sources(&mut self, id: CardId) {
        self.register_activation_observer(id);
        self.register_ability_target_source(id);
        let triggers = self.state.objects[id as usize].card.triggers();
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
                    TriggerCondition::ScryOrSurveil
                        | TriggerCondition::Surveilled
                        | TriggerCondition::FirstSurveilThisTurn
                        | TriggerCondition::ScryToBottom
                )
        }) {
            self.state.scry_sources.push(id);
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
                        | TriggerCondition::ControlledInstantSorceryDamagesOpponentOrBattle
                )
        }) {
            self.state.damage_sources.push(id);
        }
        if triggers.iter().any(|ability| {
            ability.condition.origin() == Some(TargetZone::Graveyard)
                && matches!(
                    ability.condition.event(),
                    TriggerCondition::CreatureDies { .. }
                        | TriggerCondition::Sacrificed { .. }
                        | TriggerCondition::SacrificedByAny { .. }
                        | TriggerCondition::SacrificedByOpponent { .. }
                        | TriggerCondition::NontokenSacrificedOrPermanentDiscarded(_)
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
                    TriggerCondition::ControlledSubtypeAttackDeclaration(_)
                        | TriggerCondition::CreaturesAttackDeclared { .. }
                        | TriggerCondition::ControlledSubtypeAttackAtLeast { .. }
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
        if self.state.scry_sources.contains(&id) {
            self.state.scry_sources.retain(|&source| source != id);
        }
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
        if self.state.objects[id as usize].card.reveals_library_top() {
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
                    | TriggerCondition::CounterBatchOnControlledSubtype { .. }
                    | TriggerCondition::LoyaltyPlacedOnControlledPlaneswalkers
                    | TriggerCondition::CounterBatchPlacedByYou { .. }
                    | TriggerCondition::CounterPlacedByYouOnControlledSubtypes { .. }
                    | TriggerCondition::CountersPlacedOnRecipientByYou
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
        }) || card.static_ability_groups().iter().any(|group| {
            group.fragments.iter().any(|fragment| matches!(fragment,
                crate::cards::StaticAbilityFragment::OtherControlledColoredCreatureTapTrigger { .. }))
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
                    | TriggerCondition::OpponentAttacksYourPlaneswalkers
                    | TriggerCondition::OpponentAttacksControlledPlaneswalker
                    | TriggerCondition::CreaturesAttackYouOrPlaneswalkersAtLeast(_)
                    | TriggerCondition::PlayerAttacksWithAtLeast(_)
                    | TriggerCondition::OwnedCommanderEntersOrAttacks
                    | TriggerCondition::OpponentAttacked
                    | TriggerCondition::AttackDeclared { .. }
                    | TriggerCondition::CreaturesAttackDeclared { .. }
                    | TriggerCondition::FirstAttackWithTotalPowerAtLeast(_)
                    | TriggerCondition::AttackPlayer(_)
                    | TriggerCondition::AttackPlayerExcludingSubtype(_)
                    | TriggerCondition::AttackPlayerWithPowerAtLeast(_)
                    | TriggerCondition::AttackPlayerWithEquippedCreatures
                    | TriggerCondition::AttackPlayerOrPlaneswalkerWithPowerAtMost(_)
                    | TriggerCondition::ControlledCounteredCreaturesAttackDeclaration
                    | TriggerCondition::ControlledCreatureAttacksAlone
                    | TriggerCondition::ControlledAttackWithExactly(_)
                    | TriggerCondition::ControlledAttackWithAtLeastExceptPlaneswalkerSubtype { .. }
                    | TriggerCondition::SelfAttacksWithOneCompanion
                    | TriggerCondition::ControlledSubtypeAttacksAlone(_)
                    | TriggerCondition::ControlledCreatureAttacksOrBlocks
                    | TriggerCondition::ControlledCreatureAttacks
                    | TriggerCondition::ControlledCreatureAttacksOrEntersAttacking
                    | TriggerCondition::OtherControlledToxicCreatureAttacks
                    | TriggerCondition::OtherControlledCreatureAttacks
                    | TriggerCondition::ControlledSuspectedCreaturesAttack
                    | TriggerCondition::ControlledSubtypeAttackDeclaration(_)
                    | TriggerCondition::ControlledNontokenCreatureTypeAttackDeclaration(_)
                    | TriggerCondition::ControlledSubtypeAttacks { .. }
                    | TriggerCondition::ControlledSubtypeAttacksAny(_)
                    | TriggerCondition::ControlledSubtypeAttackAtLeast { .. }
                    | TriggerCondition::ControlledCreatureAttacksWithKeyword(_)
                    | TriggerCondition::CreatureAttacksWithKeyword { .. }
                    | TriggerCondition::ControlledCreatureAttacksWithEqualPowerToughness
                    | TriggerCondition::ControlledCreatureAttacksMatching { .. }
                    | TriggerCondition::ControlledCreatureAttacksWithPowerAtMost(_)
                    | TriggerCondition::ControlledCreatureWithKeywordAttackDeclaration(_)
                    | TriggerCondition::ControlledCreatureWithKeywordAttackDeclarationAtLeast { .. }
            | TriggerCondition::ControlledCreatureWithAnyKeywordAttackDeclarationAtLeast { .. }
                    | TriggerCondition::ControlledCreatureAttacksWithCounter(_)
                    | TriggerCondition::ControlledCreatureAttacksPlayerAlone
                    | TriggerCondition::OpponentCreatureBlocksSmall
                    | TriggerCondition::SourceOrEquippedCreatureBecomesBlocked
                    | TriggerCondition::EquippedCreatureBecomesBlocked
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
        if triggers().any(|ability| {
            ability.condition.origin() != Some(TargetZone::Graveyard)
                && matches!(
                    ability.condition.event(),
                    TriggerCondition::ScryOrSurveil
                        | TriggerCondition::Surveilled
                        | TriggerCondition::FirstSurveilThisTurn
                        | TriggerCondition::ScryToBottom
                )
        }) {
            register(&mut self.state.scry_sources);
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
                    | TriggerCondition::DiscardedOneOrMoreExcludingKinds { .. }
            )
        }) {
            register(&mut self.state.discard_sources);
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
                    | TriggerCondition::SelfDamagedAtLeast(_)
                    | TriggerCondition::SelfDamagedBySource
                    | TriggerCondition::SelfDamagedBySourceTrackController
                    | TriggerCondition::OpposingSourceDamagesYouOrControlledPermanent
                    | TriggerCondition::AttachedCreatureDamaged
                    | TriggerCondition::ControlledSpellDamagesSoleCreatureTarget
                    | TriggerCondition::ControlledSpellDealsDamage
                    | TriggerCondition::ControlledInstantSorceryDamagesOpponentOrBattle
                    | TriggerCondition::ControlledCombatDamageCohort(_)
                    | TriggerCondition::ControlledCreatureCombatDamagePlayerCohort
                    | TriggerCondition::ControlledCreatureCombatDamageOpponentCohort
                    | TriggerCondition::ControlledSubtypeCombatDamagePlayerCohort(_)
                    | TriggerCondition::ControlledSubtypeCombatDamagePlayerPerSource(_)
                    | TriggerCondition::ControlledCreatureCombatDamagesPlaneswalker
                    | TriggerCondition::ControlledDeathtouchCreatureDamagesPlaneswalker
                    | TriggerCondition::ControlledDeathtouchCreatureDamagesPlayerOrPlaneswalker
                    | TriggerCondition::ControlledNoncombatDamageMatchesCreatureToughness
                    | TriggerCondition::SourceDealtDamage
                    | TriggerCondition::SourceDealtDamageAtLeast(_)
                    | TriggerCondition::SourceDealtDamageToCreatureSubtype(_)
                    | TriggerCondition::SourceDealtDamageToCreature { .. }
                    | TriggerCondition::SourceDealtDamageToPlaneswalker
                    | TriggerCondition::SourceDealtDamageToOpponent
                    | TriggerCondition::SourceDealtCombatDamage
                    | TriggerCondition::SourceDealtCombatDamageToCreature
                    | TriggerCondition::AttachedDealtCombatDamage
                    | TriggerCondition::AttachedDealtCombatDamageToCreature
                    | TriggerCondition::AttachedDealtCombatDamageToPlayer
                    | TriggerCondition::AttachedDealtCombatDamageToPlayerOrBattle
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
            matches!(
                ability.condition.event(),
                TriggerCondition::PermanentCardsEnterYourGraveyard
                    | TriggerCondition::CreatureCardsEnterYourGraveyard
                    | TriggerCondition::CreatureCardsEnterAnyGraveyard
                    | TriggerCondition::CreatureCardEntersAnyGraveyardExceptFromBattlefield
                    | TriggerCondition::CardEntersGraveyard(_)
                    | TriggerCondition::LandCardEntersYourGraveyard
                    | TriggerCondition::CreatureCardEntersYourGraveyard
                    | TriggerCondition::LandCardsEnterYourGraveyard
                    | TriggerCondition::CreatureDiesOrCreatureCardEntersGraveyardFromLibrary
                    | TriggerCondition::PermanentCardEntersYourGraveyardFromLibrary
                    | TriggerCondition::CardsEnterYourGraveyardFromLibrary
                    | TriggerCondition::LandCardsEnterYourGraveyardFromLibrary
                    | TriggerCondition::ControlledCreaturesOrGraveyardCardsExiled
                    | TriggerCondition::CardsExiledFromBattlefieldOrGraveyard
                    | TriggerCondition::CardsPutIntoExile
                    | TriggerCondition::OtherControlledNonlandReturnedToOwnersHand
                    | TriggerCondition::NoncreaturePermanentsReturnedToHand
                    | TriggerCondition::DamagedCreatureDies
                    | TriggerCondition::SelfDies
                    | TriggerCondition::SelfDiesWithPowerAtLeast(_)
                    | TriggerCondition::SelfNontokenDies
                    | TriggerCondition::SelfCreatureDies
                    | TriggerCondition::SelfLeaves
                    | TriggerCondition::SelfBecomesUnattachedFromPermanent
                    | TriggerCondition::PermanentLeaves(_)
                    | TriggerCondition::BattlefieldDeparture(_)
                    | TriggerCondition::BattlefieldDepartureBatch(_)
                    | TriggerCondition::CreatureBlockingSourceDies
                    | TriggerCondition::OpponentHighestPowerCreatureDies
                    | TriggerCondition::SelfOrControlledPermanentDies(_)
                    | TriggerCondition::OtherControlledEquippedCreatureAttacksOrDies
                    | TriggerCondition::ChosenCreatureLeaves
                    | TriggerCondition::ReturnDeath(_)
                    | TriggerCondition::SelfEntersOrOtherControlledNontokenSubtypeDies(_)
                    | TriggerCondition::SelfEntersOrDies
                    | TriggerCondition::CreatureDies { .. }
                    | TriggerCondition::CreatureDiesWithCounters { .. }
                    | TriggerCondition::CreatureDiesWithCounter { .. }
                    | TriggerCondition::OtherControlledPermanentWithSubtypeDies { .. }
                    | TriggerCondition::OtherControlledNontokenPermanentWithSubtypeDies(_)
                    | TriggerCondition::ControlledPermanentWithSubtypeDies(_)
                    | TriggerCondition::ControlledPermanentWithSubtypeDiesAny(_)
                    | TriggerCondition::SelfOrOtherControlledSubtypesDie(_)
                    | TriggerCondition::SelfOrOtherControlledSubtypeDies(_)
                    | TriggerCondition::SelfOrOtherControlledNontokenSubtypeDies(_)
                    | TriggerCondition::ControlledLegendaryCreatureDies
                    | TriggerCondition::OtherControlledLegendaryCreatureDies
                    | TriggerCondition::OtherControlledMulticoloredCreatureDies
                    | TriggerCondition::AttachedCreatureDies
                    | TriggerCondition::PermanentToGraveyard { .. }
                    | TriggerCondition::CreatureDiesWithPowerGreaterThanSource
                    | TriggerCondition::OtherControlledCreatureEntersOrDiesIfGreaterPower
                    | TriggerCondition::CreatureDiesWithMaximumStat { .. }
                    | TriggerCondition::CreatureDiesWithMaximumToughness { .. }
                    | TriggerCondition::CreatureDiesBatch { .. }
                    | TriggerCondition::PermanentDiesBatch { .. }
                    | TriggerCondition::CreatureDiesFiltered { .. }
                    | TriggerCondition::CreatureDiesAttackState { .. }
                    | TriggerCondition::FoodsSacrificed
                    | TriggerCondition::Sacrificed { .. }
                    | TriggerCondition::SacrificedByOpponent { .. }
                    | TriggerCondition::NontokenSacrificedOrPermanentDiscarded(_)
                    | TriggerCondition::SacrificedByAny { .. }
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
                        | TriggerCondition::ModalSpellCastByYou
                        | TriggerCondition::FaceDilemma(_)
                        | TriggerCondition::FirstSpellKindOrOtherCreatureType { .. }
                )
        }) {
            register(&mut self.state.cast_sources);
        }
    }

    fn register_remaining_static_sources(&mut self, id: CardId) {
        if self.state.objects[id as usize]
            .card
            .static_ability_groups()
            .iter()
            .any(|group| {
                group.fragments.iter().any(|fragment| {
                    matches!(
                        fragment,
                        crate::cards::StaticAbilityFragment::ControlledInstantSorcerySplitSecond
                            | crate::cards::StaticAbilityFragment::PermanentsCantPhaseIn
                            | crate::cards::StaticAbilityFragment::ControlledInstantSorceryKeywords(_)
                            | crate::cards::StaticAbilityFragment::ControlledInstantSorcerySubtypeKeywords { .. }
                            | crate::cards::StaticAbilityFragment::ControlledInstantSorceryColorKeywords { .. }
                            | crate::cards::StaticAbilityFragment::ReplaceLifePaymentWithLibraryExile
                            | crate::cards::StaticAbilityFragment::NoSpellsOrNonmanaDuringCombat
                            | crate::cards::StaticAbilityFragment::OpponentsWhoAttackedControllerOrPlaneswalkerCannotCast
                            | crate::cards::StaticAbilityFragment::OpponentSorceryTimingOnly
                            | crate::cards::StaticAbilityFragment::OpponentNoncreatureSpellManaValueLimitedByLands
                            | crate::cards::StaticAbilityFragment::ControllerCannotCastNoncreatureSpells
                            | crate::cards::StaticAbilityFragment::Storied
                            | crate::cards::StaticAbilityFragment::Ascend
                            | crate::cards::StaticAbilityFragment::StartYourEngines
                            | crate::cards::StaticAbilityFragment::ReuseExhaustBeforeFirstActivationOwnTurn
                            | crate::cards::StaticAbilityFragment::NinjutsuActivationReduction(_) | crate::cards::StaticAbilityFragment::OtherControlledExhaustGenericReduction(_)
                            | crate::cards::StaticAbilityFragment::ArtifactTokenActivationReduction(_)
                            | crate::cards::StaticAbilityFragment::ControlledActivationReduction { .. }
                            | crate::cards::StaticAbilityFragment::ControllerNonmanaActivationReduction { .. }
                            | crate::cards::StaticAbilityFragment::GraveyardCreatureActivationReduction(_)
                            | crate::cards::StaticAbilityFragment::CyclingZeroManaAtHandSize(_)
                            | crate::cards::StaticAbilityFragment::BoastTwiceOnOwnTurn
                            | crate::cards::StaticAbilityFragment::BoastReductionPerControlledSubtype(_)
                            | crate::cards::StaticAbilityFragment::EquipmentAbilityTargetReduction(_)
                            | crate::cards::StaticAbilityFragment::OtherEquipActivationReduction(_)
                            | crate::cards::StaticAbilityFragment::EquipActivationReductionIf { .. }
                            | crate::cards::StaticAbilityFragment::ChosenPlaneswalkerHexproof
                            | crate::cards::StaticAbilityFragment::ChosenPlaneswalkerDamageLoyaltyFloor
                            | crate::cards::StaticAbilityFragment::LoyaltyPlaneswalkerCreature
                            | crate::cards::StaticAbilityFragment::ControlledLandTapManaBonus(_)
                            | crate::cards::StaticAbilityFragment::ControlledLandSubtypeTapManaBonus { .. }
                            | crate::cards::StaticAbilityFragment::ControlledCreatureTapManaBonus(_)
                            | crate::cards::StaticAbilityFragment::ControlledCreatureEntryTappedAttacking
                            | crate::cards::StaticAbilityFragment::GrantChosenLinkedCreatureAbilities
                            | crate::cards::StaticAbilityFragment::ControlledLandColorlessTapManaBonus
                            | crate::cards::StaticAbilityFragment::ControlledPermanentColorlessTapManaBonus
                            | crate::cards::StaticAbilityFragment::ControlledArtifactTokenTapManaBonus
                            | crate::cards::StaticAbilityFragment::ControlledNonlandTapManaBonus
                            | crate::cards::StaticAbilityFragment::ControlledLandProducedTypeTapManaBonus
                            | crate::cards::StaticAbilityFragment::AttachmentManaBonus(_)
                            | crate::cards::StaticAbilityFragment::BasicLandTapManaBonus(_)
                            | crate::cards::StaticAbilityFragment::ControlledBasicLandManaMultiplier(_)
                            | crate::cards::StaticAbilityFragment::ControlledTapManaMultiplier(_)
                            | crate::cards::StaticAbilityFragment::LimitLandManaToOneColorless
                            | crate::cards::StaticAbilityFragment::DoubleDrawExceptFirst
                            | crate::cards::StaticAbilityFragment::DoubleDraw
                            | crate::cards::StaticAbilityFragment::ScryBeforeControlledCreatureExplores
                            | crate::cards::StaticAbilityFragment::ConditionalDoubleDraw(_)
                            | crate::cards::StaticAbilityFragment::AdditionalDrawWithAtMostOneCard
                            | crate::cards::StaticAbilityFragment::AdditionalTriggers { .. }
                            | crate::cards::StaticAbilityFragment::AttachmentAttackingKeywords(..)
                            | crate::cards::StaticAbilityFragment::AttachedAttackerMustBeBlocked
                            | crate::cards::StaticAbilityFragment::RequireAttacksAgainstAttachedController
                            | crate::cards::StaticAbilityFragment::RequireAnAttackAgainstControllerOrPlaneswalker
                            | crate::cards::StaticAbilityFragment::AttachedCreatureAttacksEachCombat
                            | crate::cards::StaticAbilityFragment::AttachedCreatureUnblockable
                            | crate::cards::StaticAbilityFragment::AttachedCreatureUnblockableWhileAttackingAlone
                            | crate::cards::StaticAbilityFragment::AttachedCreatureUnblockableWithPowerAtMost(_)
                            | crate::cards::StaticAbilityFragment::AttachedForbiddenBlocker(_)
                            | crate::cards::StaticAbilityFragment::AttackControllerTax { .. }
                            | crate::cards::StaticAbilityFragment::AttackControllerOrPlaneswalkerTax { .. }
                            | crate::cards::StaticAbilityFragment::BlockTaxWhileAttacking(_)
                            | crate::cards::StaticAbilityFragment::OpponentNoncreatureSpellTax(_)
                            | crate::cards::StaticAbilityFragment::OpponentNoncreatureSpellTaxAtManaValue { .. }
                            | crate::cards::StaticAbilityFragment::OpponentSpellTaxDuringOwnTurn(_)
                            | crate::cards::StaticAbilityFragment::OpponentSpellKindTax { .. }
                            | crate::cards::StaticAbilityFragment::NoncreatureSpellTax(_)
                            | crate::cards::StaticAbilityFragment::SpellTaxPerPriorCast
                            | crate::cards::StaticAbilityFragment::OpponentCannotCastLinkedNames
                            | crate::cards::StaticAbilityFragment::OpponentCannotCastChosenName
                            | crate::cards::StaticAbilityFragment::OpponentCannotCastAbilityLinkedNames(_)
                            | crate::cards::StaticAbilityFragment::OpponentNamedSpellTax(_)
                            | crate::cards::StaticAbilityFragment::EnchantedPlayerNamedSpellTax(_)
                            | crate::cards::StaticAbilityFragment::OptionalLifeForColoredPermanent(_)
                            | crate::cards::StaticAbilityFragment::OpponentGraveyardOrExileSpellTax(_)
                            | crate::cards::StaticAbilityFragment::ExileCastForZeroOncePerTurn
                            | crate::cards::StaticAbilityFragment::CounterLimitedZeroCast(_)
                            | crate::cards::StaticAbilityFragment::SpellAlternativeManaCost(_)
                            | crate::cards::StaticAbilityFragment::SubtypeSpellAlternativeManaCost { .. }
                            | crate::cards::StaticAbilityFragment::SpellAlternativeEvidenceCost(_)
                            | crate::cards::StaticAbilityFragment::GrantGraveyardBeamMeUp
                            | crate::cards::StaticAbilityFragment::AttachedCannotBeBeamedUp
                            | crate::cards::StaticAbilityFragment::SpellCastLimit(_)
                            | crate::cards::StaticAbilityFragment::NoncreatureSpellCastLimit(_)
                            | crate::cards::StaticAbilityFragment::ControllerOwnTurnSpellCastLimit(_)
                            | crate::cards::StaticAbilityFragment::GraveyardCardsCannotBeTargeted
                            | crate::cards::StaticAbilityFragment::OpponentLandTargetingProhibited
                            | crate::cards::StaticAbilityFragment::OpponentOwnLibrarySearchProhibited
                            | crate::cards::StaticAbilityFragment::OpponentLibrarySearchTopFour
                            | crate::cards::StaticAbilityFragment::OpponentCausedDiscardAndSacrificeProhibited
                            | crate::cards::StaticAbilityFragment::OpponentGraveyardLandPlaysProhibited
                            | crate::cards::StaticAbilityFragment::GraveyardPermanentEntryProhibited
                            | crate::cards::StaticAbilityFragment::GraveyardCreatureEntryProhibited
                            | crate::cards::StaticAbilityFragment::CastFromGraveyardProhibited
                            | crate::cards::StaticAbilityFragment::GraveyardActivationsProhibited
                            | crate::cards::StaticAbilityFragment::NonlandEntryFromGraveyardOrLibraryProhibited
                            | crate::cards::StaticAbilityFragment::CreatureEntryFromGraveyardOrLibraryProhibited
                            | crate::cards::StaticAbilityFragment::ExileUncastCreatureEntries
                            | crate::cards::StaticAbilityFragment::CastFromGraveyardOrLibraryProhibited
                            | crate::cards::StaticAbilityFragment::OpponentNonhandCastProhibited
                            | crate::cards::StaticAbilityFragment::ControllerHandPlayProhibited
                            | crate::cards::StaticAbilityFragment::NoncreatureGraveyardOrExileCastsProhibited
                            | crate::cards::StaticAbilityFragment::ControllerCannotCastPermanentSpells
                            | crate::cards::StaticAbilityFragment::SpellCastLimitExceptCreatureType { .. }
                            | crate::cards::StaticAbilityFragment::OpponentSpellsTargetingSourceLifeCost(_)
                            | crate::cards::StaticAbilityFragment::OpponentSpellsTargetingSourceGenericCost(_)
                            | crate::cards::StaticAbilityFragment::OpposingSpellTaxPerControlledKeywordCreature { .. }
                            | crate::cards::StaticAbilityFragment::ControlledPermanentTargetTax { .. }
                            | crate::cards::StaticAbilityFragment::OpponentSpellTargetBundleTax { .. }
                            | crate::cards::StaticAbilityFragment::OpponentTargetSubtypeBundleTax { .. }
                            | crate::cards::StaticAbilityFragment::SpellCostPerTarget { .. }
                            | crate::cards::StaticAbilityFragment::ControlledSpellsTargetingCreatureReduction(_)
                            | crate::cards::StaticAbilityFragment::ChosenCardTypeSpellTax(_)
                            | crate::cards::StaticAbilityFragment::NamedActivationGenericIncrease(_)
                            | crate::cards::StaticAbilityFragment::OpponentPlaneswalkerLoyaltyActivationTax(_)
                            | crate::cards::StaticAbilityFragment::PlaneswalkerLoyaltyActivationsProhibited
                            | crate::cards::StaticAbilityFragment::EnchantedPlayerNonmanaNonloyaltyActivationsProhibited
                            | crate::cards::StaticAbilityFragment::SourceManaActivationAdditionalLife(_)
                            | crate::cards::StaticAbilityFragment::NamedNonmanaActivationGenericIncrease(_)
                            | crate::cards::StaticAbilityFragment::OpponentNonmanaActivationTaxDuringOwnTurn(_)
                            | crate::cards::StaticAbilityFragment::ActivatedPermanentKindsProhibited(_)
                            | crate::cards::StaticAbilityFragment::OpponentActivatedPermanentKindsProhibited(_)
                            | crate::cards::StaticAbilityFragment::AttachedActivationsProhibited
                            | crate::cards::StaticAbilityFragment::EntryChosenPermanentActivationsProhibited
                            | crate::cards::StaticAbilityFragment::AttachedNonmanaActivationsProhibited
                            | crate::cards::StaticAbilityFragment::AttachedCannotCrewVehicles
                            | crate::cards::StaticAbilityFragment::PlotCostReduction(_)
                            | crate::cards::StaticAbilityFragment::ForetellAnyTurnWithReduction(_)
                            | crate::cards::StaticAbilityFragment::HandNonlandsGainForetell { .. }
                            | crate::cards::StaticAbilityFragment::RoomUnlockReduction(_)
                            | crate::cards::StaticAbilityFragment::ExpiringManaBecomesRed
                            | crate::cards::StaticAbilityFragment::ExpiringManaBecomesBlack
                            | crate::cards::StaticAbilityFragment::PlotFromLibraryTop
                            | crate::cards::StaticAbilityFragment::LandMana { .. }
                            | crate::cards::StaticAbilityFragment::ControlledPermanentTapMana { .. }
                            | crate::cards::StaticAbilityFragment::ControlledCounteredCreatureTapMana { .. }
                            | crate::cards::StaticAbilityFragment::ConditionalControlledPermanentTapMana { .. }
                            | crate::cards::StaticAbilityFragment::SourceConditionalTapMana { .. }
                            | crate::cards::StaticAbilityFragment::ControlledTokenTapMana { .. }
                            | crate::cards::StaticAbilityFragment::ControlledSubtypeTapMana { .. }
                            | crate::cards::StaticAbilityFragment::ControlledKindOrSubtypeTapMana { .. } | crate::cards::StaticAbilityFragment::ControlledKindAndSubtypeTapMana { .. }
                            | crate::cards::StaticAbilityFragment::OtherControlledSubtypeTapManaActivation { .. }
                            | crate::cards::StaticAbilityFragment::ControlledArtifactFood(_)
                            | crate::cards::StaticAbilityFragment::OtherCreaturesFood(_)
                            | crate::cards::StaticAbilityFragment::ControlledArtifactActivation(_)
                            | crate::cards::StaticAbilityFragment::ControlledLandActivation(_)
                            | crate::cards::StaticAbilityFragment::GraveyardArtifactActivation(_)
                            | crate::cards::StaticAbilityFragment::HandCreatureActivation(_)
                            | crate::cards::StaticAbilityFragment::ControlledCreatureActivation(_)
                        | crate::cards::StaticAbilityFragment::ControlledCreatureKeywordActivation { .. }
                        | crate::cards::StaticAbilityFragment::ControlledCreatureKeywordGrant { .. }
                        | crate::cards::StaticAbilityFragment::OtherControlledCreatureKeywordGrant { .. }
                            | crate::cards::StaticAbilityFragment::ControlledSubtypeActivation { .. }
                            | crate::cards::StaticAbilityFragment::SubtypeActivation { .. }
                            | crate::cards::StaticAbilityFragment::ControlledNontokenCreatureActivation(_)
                            | crate::cards::StaticAbilityFragment::ControlledFaceDownCreatureActivation(_)
                        | crate::cards::StaticAbilityFragment::OtherControlledLegendaryCreatureTapMana(_)
                        | crate::cards::StaticAbilityFragment::OtherControlledPermanentTapMana(_)
                            | crate::cards::StaticAbilityFragment::ChosenBasicLandType
                            | crate::cards::StaticAbilityFragment::ChosenBasicLandTypeInAddition
                            | crate::cards::StaticAbilityFragment::ControlledLandsAllBasicTypes
                            | crate::cards::StaticAbilityFragment::ControlledNontokenArtifactsAreLands
                            | crate::cards::StaticAbilityFragment::ControlledNontokenCreaturesGainLandType(_)
                            | crate::cards::StaticAbilityFragment::ControlledNonlandPermanentsAreArtifacts
                            | crate::cards::StaticAbilityFragment::NonbasicLandTypeWhileCounter { .. }
                            | crate::cards::StaticAbilityFragment::NonbasicLandsEnterTapped
                            | crate::cards::StaticAbilityFragment::OpponentNonbasicLandsEnterTapped
                            | crate::cards::StaticAbilityFragment::OpponentSnowLandsEnterTapped
                            | crate::cards::StaticAbilityFragment::CreaturesEnterTappedExceptSubtype(_)
                            | crate::cards::StaticAbilityFragment::EnchantedPlayerCreaturesEnterTapped
                            | crate::cards::StaticAbilityFragment::ControlledNonlandAllColors
                            | crate::cards::StaticAbilityFragment::SpellImprovise(_)
                            | crate::cards::StaticAbilityFragment::EntryMode(_)
                            | crate::cards::StaticAbilityFragment::SourceEntryModeActivation { .. }
                            | crate::cards::StaticAbilityFragment::SourceCelebrationCreatureForm { .. }
                            | crate::cards::StaticAbilityFragment::SpellDelve(_)
                            | crate::cards::StaticAbilityFragment::OtherSubtypeEntryCounters(_)
                                    | crate::cards::StaticAbilityFragment::ControlledSubtypeEntryCounters { .. } | crate::cards::StaticAbilityFragment::ControlledCreatureSubtypeEntryCounters { .. } | crate::cards::StaticAbilityFragment::OtherSubtypeEntryCountersAfterOpponentLifeLoss { .. }
                            | crate::cards::StaticAbilityFragment::OtherControlledEntryCountersByManaValue { .. }
                            | crate::cards::StaticAbilityFragment::ControlledCreatureEntryCountersForLandsEntered
                            | crate::cards::StaticAbilityFragment::OtherControlledCreatureEntryCountersByStat { .. }
                            | crate::cards::StaticAbilityFragment::OtherControlledCreatureEntryCountersForTreasureMana
                            | crate::cards::StaticAbilityFragment::ControlledAdventureCreatureEntryCounter
                            | crate::cards::StaticAbilityFragment::OtherControlledNonHumanEntryCounter
                            | crate::cards::StaticAbilityFragment::OtherControlledChosenCreatureEntryCounter
                            | crate::cards::StaticAbilityFragment::ControlledLegendaryCreatureEntryCounter(_)
                            | crate::cards::StaticAbilityFragment::ControlledPlaneswalkerLoyaltyTwice
                            | crate::cards::StaticAbilityFragment::AttacksEachCombat
                            | crate::cards::StaticAbilityFragment::AttacksEachCombatUnless(_)
                            | crate::cards::StaticAbilityFragment::ControlledAttacksRequireSubtype(_)
                            | crate::cards::StaticAbilityFragment::BlocksEachCombat
                            | crate::cards::StaticAbilityFragment::MustBeBlockedByAll
                            | crate::cards::StaticAbilityFragment::ControlledSubtypeAttacksEachCombat(_)
                            | crate::cards::StaticAbilityFragment::ControlledCreaturesAttackEachCombat
                            | crate::cards::StaticAbilityFragment::CantAttackOrBlockAlone
                            | crate::cards::StaticAbilityFragment::CantAttackAlone
                            | crate::cards::StaticAbilityFragment::CantBlockAlone
                            | crate::cards::StaticAbilityFragment::FlyingCombatRestriction
                            | crate::cards::StaticAbilityFragment::FlyingCannotAttackControllerOrPlaneswalkers
                            | crate::cards::StaticAbilityFragment::AuraEnchantedCantAttackController
                            | crate::cards::StaticAbilityFragment::CannotBeBlockedBySubtype(_)
                            | crate::cards::StaticAbilityFragment::CannotBeBlockedByCreaturesOfColor(_)
                            | crate::cards::StaticAbilityFragment::OnlyBlockedByCreaturesOfSubtype(_)
                            | crate::cards::StaticAbilityFragment::ForbiddenBlocker(_)
                            | crate::cards::StaticAbilityFragment::ControlledSubtypeCannotBeBlockedByKeyword { .. }
                            | crate::cards::StaticAbilityFragment::ControlledSubtypesBlockedOnlyByGroup(_)
                            | crate::cards::StaticAbilityFragment::ControlledSubtypeCannotBeBlockedBySubtype { .. }
                            | crate::cards::StaticAbilityFragment::SubtypeCannotBeBlockedBySubtype { .. }
                            | crate::cards::StaticAbilityFragment::ControlledPermanentsIgnoreLegendRule
                            | crate::cards::StaticAbilityFragment::ControlledSubtypeIgnoresLegendRule(_)
                            | crate::cards::StaticAbilityFragment::CannotBeBlockedIfSourcePowerAtMost(_)
                            | crate::cards::StaticAbilityFragment::CannotBeBlockedAfterHistoricCast
                            | crate::cards::StaticAbilityFragment::CannotBeBlockedByCreaturesWithLessPower
                            | crate::cards::StaticAbilityFragment::CannotBeBlockedByCreaturesWithPowerAtLeast(_)
                            | crate::cards::StaticAbilityFragment::CannotBeBlockedByCreaturesWithPowerAtMost(_)
                            | crate::cards::StaticAbilityFragment::CannotBeBlockedByCreaturesWithKeyword(_)
                            | crate::cards::StaticAbilityFragment::ControlledCreaturesCannotBeBlockedIfPowerOrToughnessAtMost(_)
                            | crate::cards::StaticAbilityFragment::ControlledCreaturesWithPlusOneCountersCannotBeBlocked
                            | crate::cards::StaticAbilityFragment::ControlledCreaturesWithPowerAtLeastMaxOneBlocker(_)
                            | crate::cards::StaticAbilityFragment::ControlledCreaturesCannotBeBlockedByPower { .. }
                            | crate::cards::StaticAbilityFragment::SourceConditionalWard { .. }
                            | crate::cards::StaticAbilityFragment::ConditionalWard { .. }
                            | crate::cards::StaticAbilityFragment::CounterBearingPermanentWard { .. }
                            | crate::cards::StaticAbilityFragment::ControlledPermanentWard { .. }
                            | crate::cards::StaticAbilityFragment::OwnTurnSourceAndKindCreatureWard { .. }
                            | crate::cards::StaticAbilityFragment::ControlledTransformedKeywordsAndWard { .. }
                            | crate::cards::StaticAbilityFragment::ControlledCreatureTrigger { .. }
                            | crate::cards::StaticAbilityFragment::OwnedCommanderCreatureTrigger { .. }
                            | crate::cards::StaticAbilityFragment::ControlledArtifactCreatureTrigger { .. }
                            | crate::cards::StaticAbilityFragment::OtherEnchantmentStepTrigger(_)
                            | crate::cards::StaticAbilityFragment::OtherControlledColoredCreatureTapTrigger { .. }
                            | crate::cards::StaticAbilityFragment::ControlledSubtypeCastTrigger { .. }
                            | crate::cards::StaticAbilityFragment::HarnessedTrigger(..)
                            | crate::cards::StaticAbilityFragment::SourceConditionalAttackTrigger { .. }
                            | crate::cards::StaticAbilityFragment::SourceConditionalDeathTrigger { .. }
                            | crate::cards::StaticAbilityFragment::PlayerHexproofIfSourceCounter { .. }
                            | crate::cards::StaticAbilityFragment::PlayerHexproof
                            | crate::cards::StaticAbilityFragment::PlayerHexproofOnYourTurn
                            | crate::cards::StaticAbilityFragment::OpponentsVentureOncePerTurn
                            | crate::cards::StaticAbilityFragment::AdditionalOwnedDungeonRoomTrigger
                            | crate::cards::StaticAbilityFragment::PlayerProtectionFromOpponents
                            | crate::cards::StaticAbilityFragment::PlayerProtectionFromChosenName
                            | crate::cards::StaticAbilityFragment::ActivateControlledCreaturesAsHaste
                            | crate::cards::StaticAbilityFragment::CantLoseGame
                            | crate::cards::StaticAbilityFragment::ReplaceGameLossWithExileAndStartingLife
                            | crate::cards::StaticAbilityFragment::CantLoseGameAndOpponentsCantWin
                            | crate::cards::StaticAbilityFragment::EmblemCantLoseGameAndOpponentsCantWinWhileControlsPlaneswalkerSubtype(_)
                            | crate::cards::StaticAbilityFragment::CantLoseFromNonpositiveLife
                            | crate::cards::StaticAbilityFragment::OpposingCreatureHexproofAndWardDisabled
                            | crate::cards::StaticAbilityFragment::IgnoreOpposingHexproof
                            | crate::cards::StaticAbilityFragment::ControlledSpellsUncounterable(_)
                            | crate::cards::StaticAbilityFragment::SpellsCastByControllerUncounterableAtLeast(_)
                            | crate::cards::StaticAbilityFragment::ControlledKeywordSpellsUncounterable(_)
                            | crate::cards::StaticAbilityFragment::StackItemsCannotBeCountered
                            | crate::cards::StaticAbilityFragment::SpellsCannotBeCountered
                            | crate::cards::StaticAbilityFragment::ControlledNoncreatureSpellsCannotBeCountered
                            | crate::cards::StaticAbilityFragment::ControlledSpellsCasualty { .. }
                            | crate::cards::StaticAbilityFragment::NoncreatureConspire
                            | crate::cards::StaticAbilityFragment::ConvokeCreatureSpells
                            | crate::cards::StaticAbilityFragment::ConvokeNoncreatureSpells
                            | crate::cards::StaticAbilityFragment::ConvokeSpellsFromExile
                            | crate::cards::StaticAbilityFragment::SelfUntap(_)
                            | crate::cards::StaticAbilityFragment::MaySkipOwnUntap
                            | crate::cards::StaticAbilityFragment::UntapDuringOtherUntapSteps
                            | crate::cards::StaticAbilityFragment::UntapControlledCreaturesDuringOtherUntapSteps
                            | crate::cards::StaticAbilityFragment::UntapControlledPermanentsDuringOtherUntapSteps
                            | crate::cards::StaticAbilityFragment::DrawDuringOtherDrawSteps
                            | crate::cards::StaticAbilityFragment::CounterProhibition(_)
                            | crate::cards::StaticAbilityFragment::PermanentCounterKindProhibition { .. }
                            | crate::cards::StaticAbilityFragment::PlayerCounterProhibition { .. }
                            | crate::cards::StaticAbilityFragment::LifeGainAdditional(_)
                            | crate::cards::StaticAbilityFragment::LifeGainDouble
                            | crate::cards::StaticAbilityFragment::TransformOnLethalLifeLoss { .. }
                            | crate::cards::StaticAbilityFragment::OpponentLifeLossDoubleOnOwnTurn
                            | crate::cards::StaticAbilityFragment::OpponentMillAdditional(_)
                            | crate::cards::StaticAbilityFragment::FirstCoinFlipsHeads
                            | crate::cards::StaticAbilityFragment::NoMaximumHandSize
                            | crate::cards::StaticAbilityFragment::PlayersNoMaximumHandSize
                            | crate::cards::StaticAbilityFragment::MaximumHandSize(_)
                            | crate::cards::StaticAbilityFragment::AdjustMaximumHandSize { .. }
                            | crate::cards::StaticAbilityFragment::AdditionalLandPlays(_)
                            | crate::cards::StaticAbilityFragment::ConditionalAdditionalLandPlays { .. }
                            | crate::cards::StaticAbilityFragment::DamageCantBePrevented
                            | crate::cards::StaticAbilityFragment::CombatDamageCantBePrevented
                            | crate::cards::StaticAbilityFragment::ControlledCreatureCombatDamageCantBePrevented
                            | crate::cards::StaticAbilityFragment::RetainDamageDuringCleanup
                            | crate::cards::StaticAbilityFragment::RetainManaColor(_)
                            | crate::cards::StaticAbilityFragment::CantGainLife
                            | crate::cards::StaticAbilityFragment::CantPayLifeForSpellsOrNonmanaAbilities
                            | crate::cards::StaticAbilityFragment::CantPayLifeOrSacrificeNonlandsForSpellsOrAbilities
                            | crate::cards::StaticAbilityFragment::OpponentsCantGainLife
                            | crate::cards::StaticAbilityFragment::EnchantedPlayerCantGainLife
                            | crate::cards::StaticAbilityFragment::LookAtOpponentFaceDownCreatures
                            | crate::cards::StaticAbilityFragment::OpponentFaceUpProhibitedOnOwnTurn
                            | crate::cards::StaticAbilityFragment::ChosenModifier(..)
                            | crate::cards::StaticAbilityFragment::ChosenTypeKeywords(..)
                            | crate::cards::StaticAbilityFragment::ChosenTypeKeywordsWithCitysBlessing(..)
                            | crate::cards::StaticAbilityFragment::EntryChosenPermanentBonus(_)
                            | crate::cards::StaticAbilityFragment::EntryChosenPermanentKeywords(_)
                            | crate::cards::StaticAbilityFragment::ProtectionFromChosenManaValueParity
                            | crate::cards::StaticAbilityFragment::ProtectionExceptChosenManaValue
                            | crate::cards::StaticAbilityFragment::ControlledCreatureScaling { .. }
                            | crate::cards::StaticAbilityFragment::ControlledCreatureRecipientScaling { .. }
                            | crate::cards::StaticAbilityFragment::AttachedAllCreatureTypes
                            | crate::cards::StaticAbilityFragment::AttachmentCombatToughnessIfGreater
                            | crate::cards::StaticAbilityFragment::AttachmentCombatToughnessWithKeyword(_)
                            | crate::cards::StaticAbilityFragment::ControlledMenaceRequiresThreeBlockers
                            | crate::cards::StaticAbilityFragment::ControlledCreaturesLethalByPower
                            | crate::cards::StaticAbilityFragment::CreatureCounterScaling { .. }
                            | crate::cards::StaticAbilityFragment::SourceCounterBonus { .. }
                            | crate::cards::StaticAbilityFragment::SourceGraveyardBonus { .. }
                            | crate::cards::StaticAbilityFragment::ConditionalCreatureModifier { .. }
                            | crate::cards::StaticAbilityFragment::ControlledCreatureCounterRule { .. }
                            | crate::cards::StaticAbilityFragment::CreatureGroupBonus { .. } | crate::cards::StaticAbilityFragment::CreatureGroupTapStateBonus { .. }
                            | crate::cards::StaticAbilityFragment::ControlledCreaturesWithCounterBonus { .. }
                            | crate::cards::StaticAbilityFragment::ControlledCreaturesWithManaValueAtMostBonus { .. }
                            | crate::cards::StaticAbilityFragment::ControlledCreatureKindBonus { .. }
                            | crate::cards::StaticAbilityFragment::CreatureGroupScaling { .. }
                            | crate::cards::StaticAbilityFragment::ControlledCreatureBonusPerSubtype { .. }
                            | crate::cards::StaticAbilityFragment::NontokenCreatureBonusPerSameName
                            | crate::cards::StaticAbilityFragment::ControlledLegendaryCreatureBonus(_)
                            | crate::cards::StaticAbilityFragment::OtherControlledLegendaryCreatureBonus(_)
                            | crate::cards::StaticAbilityFragment::ControlledMulticoloredCreatureBonus { .. }
                            | crate::cards::StaticAbilityFragment::ControlledLegendaryCreatureScaling { .. }
                            | crate::cards::StaticAbilityFragment::ControlledCreatureSubtype { .. } | crate::cards::StaticAbilityFragment::ControlledCreatureWithCounterSubtype { .. }
                            | crate::cards::StaticAbilityFragment::ChosenCreatureSubtypeAcrossZones
                            | crate::cards::StaticAbilityFragment::AllCreatureSubtypesAcrossZones
                            | crate::cards::StaticAbilityFragment::ControlledForeignOwnedCreatureSubtype(_)
                            | crate::cards::StaticAbilityFragment::SourceOffTurnCreature
                            | crate::cards::StaticAbilityFragment::SourceNoncreatureBelowDevotion { .. }
                            | crate::cards::StaticAbilityFragment::DevotionIncrease(_)
                            | crate::cards::StaticAbilityFragment::DeathBaronLord
                            | crate::cards::StaticAbilityFragment::ControlledPermanentKeywords { .. }
                            | crate::cards::StaticAbilityFragment::ControlledPermanentKeywordsOnYourTurn { .. }
                            | crate::cards::StaticAbilityFragment::ControlledPermanentAllKindsKeywords { .. }
                            | crate::cards::StaticAbilityFragment::ControlledPermanentAllKindsKeywordsAtSourceCounters { .. }
                            | crate::cards::StaticAbilityFragment::ControlledOtherCounteredCreatureKeywords(..)
                            | crate::cards::StaticAbilityFragment::SaveOtherPlusOneCreatureFromDestruction
                            | crate::cards::StaticAbilityFragment::ControlledEquippedCreatureKeywords(_)
                            | crate::cards::StaticAbilityFragment::ConditionalEquippedCreatureKeywords { .. }
                            | crate::cards::StaticAbilityFragment::ControlledTappedKeywords { .. } | crate::cards::StaticAbilityFragment::ControlledUntappedCreatureKeywords { .. }
                            | crate::cards::StaticAbilityFragment::ControlledOtherTappedLegendaryCreatureKeywords { .. }
                            | crate::cards::StaticAbilityFragment::OtherControlledLegendaryCreatureKeywords(_)
                            | crate::cards::StaticAbilityFragment::ControlledMulticoloredCreatureKeywords(_)
                            | crate::cards::StaticAbilityFragment::OpponentPlayerAttackerKeywords(..) | crate::cards::StaticAbilityFragment::EnchantedPlayerAttackerKeywords(..)
                            | crate::cards::StaticAbilityFragment::ControlledSubtypeKeywords { .. }
                            | crate::cards::StaticAbilityFragment::ControlledAttackersWithoutSubtype { .. }
                            | crate::cards::StaticAbilityFragment::ControlledSubtypeKeywordsOnYourTurn { .. }
                            | crate::cards::StaticAbilityFragment::ControlledKindAndSubtypeKeywords { .. }
                        | crate::cards::StaticAbilityFragment::ControlledSubtypeUnionKeywords { .. }
                            | crate::cards::StaticAbilityFragment::ControlledEquippedSubtypeKeywords { .. }
                            | crate::cards::StaticAbilityFragment::OtherControlledSubtypeToxic { .. }
                            | crate::cards::StaticAbilityFragment::AttachmentToxic(_)
                            | crate::cards::StaticAbilityFragment::AttachmentProtectionFromSubtype(_)
                            | crate::cards::StaticAbilityFragment::OtherControlledSubtypeProtection { .. }
                            | crate::cards::StaticAbilityFragment::EnchantedEquipmentGrantsBonus(_)
                            | crate::cards::StaticAbilityFragment::EquippedCreatureGrantsSelfKeywordsWhileUntapped(_)
                            | crate::cards::StaticAbilityFragment::ControlledToxicCreatureKeywords { .. }
                            | crate::cards::StaticAbilityFragment::GrantRiotToOtherControlledSubtype(_)
                            | crate::cards::StaticAbilityFragment::ControlledUntappedSubtypeKeywords { .. }
                            | crate::cards::StaticAbilityFragment::PlusOnePlacedKeywords { .. }
                            | crate::cards::StaticAbilityFragment::CounterKeywordOwnTurn(..)
                            | crate::cards::StaticAbilityFragment::CounterKeywordOther(..)
                    )
                })
            })
            || matches!(
                self.state.objects[id as usize].card.zone_replacement(),
                Some(
                    crate::cards::ZoneReplacementRule::ExileInstantSorceryCards
                        | crate::cards::ZoneReplacementRule::ExileAllCardsAndTokens
                        | crate::cards::ZoneReplacementRule::ExileControllerGraveyard
                        | crate::cards::ZoneReplacementRule::ExileControllerGraveyardCyclingCards
                        | crate::cards::ZoneReplacementRule::ExileOpponentGraveyardCards
                        | crate::cards::ZoneReplacementRule::ExileUncontrolledOpponentGraveyardCardsLinked
                        | crate::cards::ZoneReplacementRule::ExileOpposingCreatureDeath { .. }
                        | crate::cards::ZoneReplacementRule::ExileOpposingNontokenCreatureDeath { .. }
                        | crate::cards::ZoneReplacementRule::ExileCreatureDamagedByController
                        | crate::cards::ZoneReplacementRule::ExileCreatureDamagedBySource
                        | crate::cards::ZoneReplacementRule::ExileOpposingCreatureDeathLinked
                        | crate::cards::ZoneReplacementRule::ExileOpposingCreatureDeathPlain
                        | crate::cards::ZoneReplacementRule::ExileOpposingNontokenCreatureDeathLinked { .. }
                        | crate::cards::ZoneReplacementRule::ExileOpposingNontokenCreatureDeathWithCounter(_)
                )
            )
            || !self.state.objects[id as usize]
                .card
                .replacement_effects()
                .is_empty()
            || !self.state.objects[id as usize]
                .card
                .enchanted_modifiers()
                .is_empty()
            || !self.state.objects[id as usize]
                .card
                .static_modifiers()
                .is_empty()
            || !self.state.objects[id as usize]
                .card
                .keyword_grants()
                .is_empty()
            || !self.state.objects[id as usize]
                .card
                .counter_keyword_grants()
                .is_empty()
            || !self.state.objects[id as usize]
                .card
                .scaling_modifiers()
                .is_empty()
            || self.state.objects[id as usize]
                .card
                .cost_reductions()
                .iter()
                .any(|rule| !rule.source_only)
            || self.state.objects[id as usize]
                .card
                .entry_trigger_suppression()
                != 0
            || self.state.objects[id as usize].card.opponent_entry_tapped() != 0
            || self.state.objects[id as usize]
                .card
                .controlled_entry_untapped()
                != 0
            || self.state.objects[id as usize]
                .card
                .static_cast_restriction()
                != 0
            || !self.state.objects[id as usize]
                .card
                .cast_timing_grants()
                .is_empty()
            || self.state.objects[id as usize].card.static_ability_groups().iter().any(|group| group.fragments.iter().any(|fragment| matches!(fragment, crate::cards::StaticAbilityFragment::FirstEquipZeroCost { .. } | crate::cards::StaticAbilityFragment::EquipTargetReduction(_) | crate::cards::StaticAbilityFragment::CantDrawCards | crate::cards::StaticAbilityFragment::OpponentDrawLimit(_) | crate::cards::StaticAbilityFragment::SkipEmptyLibraryDraws | crate::cards::StaticAbilityFragment::WinInsteadOfEmptyLibraryDraw | crate::cards::StaticAbilityFragment::ReplaceDrawWithTopExilePlay(_) | crate::cards::StaticAbilityFragment::ReplaceDrawWithLinkedFaceDownExile | crate::cards::StaticAbilityFragment::ReplaceDrawWithTopThreeChooseHandRestGraveyard | crate::cards::StaticAbilityFragment::OptionalAdditionalSurveilCards(_) | crate::cards::StaticAbilityFragment::ReplaceCyclingDrawWithSharedTypeCast | crate::cards::StaticAbilityFragment::LinkedExileFreeCastBySubtypeUnion(_) | crate::cards::StaticAbilityFragment::LinkedExileCreatureCounterCasting(_) | crate::cards::StaticAbilityFragment::LinkedExilePaidCast { .. })))
            || zone_replacements::card_provides_prevention(self.state.objects[id as usize].card)
            || self.state.objects[id as usize].card.graveyard_activation_scope().is_some()
            || self.state.objects[id as usize].card.inherits_activations()
            || self.state.objects[id as usize].card.grants_other_walkers_loyalty()
            || self.state.objects[id as usize].card.static_ability_groups().iter().any(|group| group.fragments.iter().any(|fragment| matches!(fragment, crate::cards::StaticAbilityFragment::SourceMaxSpeedActivation(_) | crate::cards::StaticAbilityFragment::SourceConditionalActivation { .. } | crate::cards::StaticAbilityFragment::ControlledPlaneswalkerActivation(_) | crate::cards::StaticAbilityFragment::ControlledPlaneswalkerAttackLimit | crate::cards::StaticAbilityFragment::SourcePlaneswalkerAttackLimit)))
            || self.state.objects[id as usize].card.static_ability_groups().iter().any(|group|
                group.fragments.iter().any(|fragment| matches!(fragment,
                    crate::cards::StaticAbilityFragment::ControlledAttackWithoutDefender
                    | crate::cards::StaticAbilityFragment::ControlledModifiedAttackWithoutDefender
                    | crate::cards::StaticAbilityFragment::ControlledCombatDamageByGreaterToughness
                    | crate::cards::StaticAbilityFragment::ControlledCombatDamageByToughness
                    | crate::cards::StaticAbilityFragment::ControlledCombatDamageByToughnessWithKeyword(_)
                    | crate::cards::StaticAbilityFragment::ControlledCombatDamageAsUnblocked { .. }
                    | crate::cards::StaticAbilityFragment::ControlledStationWithGreaterToughness
                    | crate::cards::StaticAbilityFragment::GrantLinkedExileCreatureActivationsWithCounter(_))))
            || copied_triggers::tap_mana_triggers(self, id).next().is_some()
            || self.state.objects[id as usize].card.has_creature_count_free_hand_cast()
            || self.state.objects[id as usize].card.has_free_hand_cast()
            || self.state.objects[id as usize].card.has_storm_grant()
            || self.state.objects[id as usize].card.has_activation_mana_flexibility()
            || self.state.objects[id as usize]
                .card
                .has_own_turn_free_hand_cast()
            || self.state.objects[id as usize]
                .card
                .has_cast_origin_abilities()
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
        self.characteristic_query().stats(id)
    }
    // CR208.4b: characteristic definitions and setters, before modifiers/counters.

    pub(super) fn layered_stats(&self, id: CardId) -> (Stats, Stats) {
        self.characteristic_query().layered_stats(id)
    }
}
