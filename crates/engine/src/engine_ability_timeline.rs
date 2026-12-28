//! Sparse, owned chronology for effects that must survive later ability removal.
use super::*;
use crate::cards::StaticAbilityFragment;
use ability_world::CharacteristicWorld;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct AbilitySourceTimestampView {
    pub source: ObjectRef,
    pub timestamp: u64,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum KeywordEffectOrigin {
    Resolution {
        source: ObjectRef,
    },
    ResolutionToxic {
        source: ObjectRef,
        amount: u32,
    },
    /// Source-independent loss of exactly the recorded keyword mask until cleanup.
    ResolutionRemoval {
        source: ObjectRef,
    },
    ResolutionRemovalUntilNextTurn {
        source: ObjectRef,
        controller: Player,
    },
    ResolutionUntilNextTurn {
        source: ObjectRef,
        controller: Player,
    },
    /// This external haste effect ends permanently on the first actual control loss.
    SuspendHaste {
        controller: Player,
    },
    Suspected,
    Riot,
    Counter {
        kind: CounterKind,
    },
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct KeywordEffectView {
    pub recipient: ObjectRef,
    pub origin: KeywordEffectOrigin,
    pub keywords: Keywords,
    /// Direct combat rules created by resolution, independent of granted abilities.
    pub rules: Keywords,
    pub timestamp: u64,
    pub expires_turn: Option<u32>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl roles::RoleState {
    /// CR 400.7a preserves effects that modify a spell's characteristics on entry.
    pub(super) fn continue_stack_characteristics(
        &mut self,
        before: &ObjectView,
        after: ObjectRef,
        destination: Zone,
    ) {
        let becomes_permanent = destination == Zone::Battlefield
            && PermanentType::ALL
                .into_iter()
                .any(|kind| before.kinds & kind.mask() != 0);
        self.keyword_effects.retain_mut(|row| {
            if row.recipient != before.reference {
                return true;
            }
            row.recipient = after;
            becomes_permanent
        });
        self.animations.retain_mut(|row| {
            if row.object != before.reference {
                return true;
            }
            row.object = after;
            becomes_permanent
        });
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) trait CardLayers {
    fn has_layer6_provider(self) -> bool;
}

impl CardLayers for Card {
    fn has_layer6_provider(self) -> bool {
        self.role().is_some()
            || self.impending_spec().is_some()
            || self.static_ability_groups().iter().any(|group| {
                group.fragments.iter().any(|fragment| {
                    matches!(
                        fragment,
                        StaticAbilityFragment::BorrowGraveyardActivations(..)
                            | StaticAbilityFragment::BorrowAllGraveyardLandActivations
                            | StaticAbilityFragment::InheritControlledCreatureActivations
                            | StaticAbilityFragment::InheritLibraryTopActivations(_)
                            | StaticAbilityFragment::GrantOtherPlaneswalkersSourceLoyaltyAbilities
                            | StaticAbilityFragment::InheritOtherPlaneswalkerLoyaltyAbilities
                            | StaticAbilityFragment::InheritOpposingCreatureActivationsWithAnyColor
                            | StaticAbilityFragment::InheritChosenPermanentNonloyaltyActivationsWithAnyColor
                            | StaticAbilityFragment::GrantLinkedExileCreatureActivationsWithCounter(_)
                            | StaticAbilityFragment::LinkedExileKeywords(_)
                        | StaticAbilityFragment::AttachedLinkedExileKeywords(_)
                            | StaticAbilityFragment::RemoveAttachedAbilities | StaticAbilityFragment::RemoveLiveAbilities(_)
                            | StaticAbilityFragment::BlankOpposingNamedLands
                            | StaticAbilityFragment::LandsLoseNonmanaAbilities
                            | StaticAbilityFragment::LoyaltyPlaneswalkerCreature
                            | StaticAbilityFragment::RemoveAttachedKeywords(_)
                            | StaticAbilityFragment::RemoveAttachedKeywordsIf { .. }
                            | StaticAbilityFragment::ControlAttached
                            | StaticAbilityFragment::AttachedCharacteristics(..)
                            | StaticAbilityFragment::AttachedCreatureBase(..)
                            | StaticAbilityFragment::AttachedChosenColor
                            | StaticAbilityFragment::AttachmentManaBonus(..)
                            | StaticAbilityFragment::SourceCounterSubtype { .. }
                            | StaticAbilityFragment::SourceCounterCreature { .. }
                            | StaticAbilityFragment::SourceAdditionalCreature { .. }
                            | StaticAbilityFragment::SourceAdditionalCardTypes(_)
                            | StaticAbilityFragment::SourceArtifactCreatureWhileControlNamed { .. }
                            | StaticAbilityFragment::SourceCelebrationCreatureForm { .. }
                            | StaticAbilityFragment::SourceOffTurnCreature
                            | StaticAbilityFragment::SourceNoncreatureBelowDevotion { .. }
                            | StaticAbilityFragment::ControlledCreatureSubtype { .. }
                            | StaticAbilityFragment::ControlledCreatureWithCounterSubtype { .. }
                            | StaticAbilityFragment::ChosenCreatureSubtypeAcrossZones
                            | StaticAbilityFragment::AllCreatureSubtypesAcrossZones
                            | StaticAbilityFragment::ControlledForeignOwnedCreatureSubtype(_)
                            | StaticAbilityFragment::AttachedAllCreatureTypes
                            | StaticAbilityFragment::SourceTappedCreatureTypes(_) | StaticAbilityFragment::SourceControllerTurnCreatureTypes(_)
                            | StaticAbilityFragment::SourceGraveyardAllTypes { .. }
                            | StaticAbilityFragment::SourceConditionalKeywords { .. }
                            | StaticAbilityFragment::SourceCounterKeywords { .. }
                            | StaticAbilityFragment::SourcePlusOnePlacedKeywords(..)
                            | StaticAbilityFragment::PlusOnePlacedKeywords { .. }
                            | StaticAbilityFragment::ChosenCreatureType
                            | StaticAbilityFragment::ChosenTypeKeywords(..)
                            | StaticAbilityFragment::ChosenTypeKeywordsWithCitysBlessing(..)
                            | StaticAbilityFragment::EntryChosenPermanentKeywords(_)
                            | StaticAbilityFragment::ProtectionFromChosenManaValueParity
                            | StaticAbilityFragment::ProtectionExceptChosenManaValue
                            | StaticAbilityFragment::ChosenBasicLandType
                            | StaticAbilityFragment::ChosenBasicLandTypeInAddition
                            | StaticAbilityFragment::ControlledLandsAllBasicTypes
                            | StaticAbilityFragment::ControlledNontokenArtifactsAreLands
                            | StaticAbilityFragment::ControlledNontokenCreaturesGainLandType(_)
                            | StaticAbilityFragment::ControlledNonlandPermanentsAreArtifacts
                            | StaticAbilityFragment::NonbasicLandTypeWhileCounter { .. }
                            | StaticAbilityFragment::ControlledNonlandAllColors
                            | StaticAbilityFragment::AttachedSubtype(..)
                            | StaticAbilityFragment::AttachedLegendary
                            | StaticAbilityFragment::KeywordGrant(..)
                            | StaticAbilityFragment::ControlledPermanentKeywords { .. }
                            | StaticAbilityFragment::ControlledPermanentKeywordsOnYourTurn { .. }
                            | StaticAbilityFragment::ControlledPermanentAllKindsKeywords { .. }
                            | StaticAbilityFragment::ControlledPermanentAllKindsKeywordsAtSourceCounters { .. }
                            | StaticAbilityFragment::ControlledOtherCounteredCreatureKeywords(..)
                            | StaticAbilityFragment::ControlledEquippedCreatureKeywords(_)
                            | StaticAbilityFragment::ConditionalEquippedCreatureKeywords { .. }
                            | StaticAbilityFragment::ControlledTappedKeywords { .. } | StaticAbilityFragment::ControlledUntappedCreatureKeywords { .. }
                            | StaticAbilityFragment::ControlledOtherTappedLegendaryCreatureKeywords { .. }
                            | StaticAbilityFragment::OtherControlledLegendaryCreatureKeywords(_)
                            | StaticAbilityFragment::ControlledMulticoloredCreatureKeywords(_)
                            | StaticAbilityFragment::OpponentPlayerAttackerKeywords(..) | StaticAbilityFragment::EnchantedPlayerAttackerKeywords(..)
                            | StaticAbilityFragment::SourceMaxSpeedActivation(..)
                            | StaticAbilityFragment::SourceConditionalActivation {..}
                            | StaticAbilityFragment::SourceEntryModeActivation { .. }
                            | StaticAbilityFragment::ChosenPlaneswalkerHexproof
                            | StaticAbilityFragment::ControlledPlaneswalkerActivation(..)
                            | StaticAbilityFragment::ControlledArtifactFood(_)
                            | StaticAbilityFragment::OtherCreaturesFood(_)
                            | StaticAbilityFragment::ControlledArtifactActivation(_)
                            | StaticAbilityFragment::ControlledLandActivation(_)
                            | StaticAbilityFragment::GraveyardArtifactActivation(_)
                            | StaticAbilityFragment::HandCreatureActivation(_)
                            | StaticAbilityFragment::ControlledCreatureActivation(_)
                        | StaticAbilityFragment::ControlledCreatureKeywordActivation { .. }
                        | StaticAbilityFragment::ControlledCreatureKeywordGrant { .. }
                        | StaticAbilityFragment::OtherControlledCreatureKeywordGrant { .. }
                            | StaticAbilityFragment::ControlledSubtypeActivation { .. }
                            | StaticAbilityFragment::SubtypeActivation { .. }
                            | StaticAbilityFragment::ControlledNontokenCreatureActivation(_)
                            | StaticAbilityFragment::ControlledFaceDownCreatureActivation(_)
                            | StaticAbilityFragment::ControlledPermanentTargetTax { .. }
                        | StaticAbilityFragment::ControlledPlaneswalkerAttackLimit
                            | StaticAbilityFragment::ControlledSubtypeKeywords { .. }
                            | StaticAbilityFragment::ControlledKindAndSubtypeKeywords { .. }
                            | StaticAbilityFragment::ControlledSubtypeUnionKeywords { .. }
                            | StaticAbilityFragment::ControlledAttackersWithoutSubtype { .. }
                            | StaticAbilityFragment::ControlledEquippedSubtypeKeywords { .. }
                            | StaticAbilityFragment::OtherControlledSubtypeToxic { .. }
                            | StaticAbilityFragment::AttachmentToxic(_)
                            | StaticAbilityFragment::AttachmentProtectionFromSubtype(_)
                            | StaticAbilityFragment::OtherControlledSubtypeProtection { .. }
                            | StaticAbilityFragment::ControlledToxicCreatureKeywords { .. }
                            | StaticAbilityFragment::GrantRiotToOtherControlledSubtype(_)
                            | StaticAbilityFragment::ControlledUntappedSubtypeKeywords { .. }
                            | StaticAbilityFragment::AttachmentKeywords(..)
                            | StaticAbilityFragment::AttachmentConditionalBonus { .. }
                            | StaticAbilityFragment::EnchantedEquipmentGrantsBonus(_)
                            | StaticAbilityFragment::EquippedCreatureGrantsSelfKeywordsWhileUntapped(_)
                            | StaticAbilityFragment::AttachmentEntryTurnKeywords(..)
                            | StaticAbilityFragment::AttachmentAttackingKeywords(..)
                            | StaticAbilityFragment::AdditionalTriggers {
                                scope: crate::cards::AdditionalTriggerScope::EquippedCreatureAndOwnedEmblemDeath,
                                ..
                            }
                            | StaticAbilityFragment::AttachedTurnKeywords(..)
                            | StaticAbilityFragment::AttachmentTurnChoiceKeywords { .. }
                            | StaticAbilityFragment::HarnessedTrigger(..)
                            | StaticAbilityFragment::SourceConditionalAttackTrigger { .. }
                            | StaticAbilityFragment::SourceConditionalDeathTrigger { .. }
                            | StaticAbilityFragment::SourceConditionalWard { .. }
                            | StaticAbilityFragment::ConditionalWard { .. }
                            | StaticAbilityFragment::CounterBearingPermanentWard { .. }
                            | StaticAbilityFragment::ControlledPermanentWard { .. }
                            | StaticAbilityFragment::OwnTurnSourceAndKindCreatureWard { .. }
                            | StaticAbilityFragment::ControlledTransformedKeywordsAndWard { .. }
                            | StaticAbilityFragment::ControlledCreatureTrigger { .. }
                            | StaticAbilityFragment::OwnedCommanderCreatureTrigger { .. }
                            | StaticAbilityFragment::ControlledArtifactCreatureTrigger { .. }
                            | StaticAbilityFragment::OtherEnchantmentStepTrigger(_)
                            | StaticAbilityFragment::OtherControlledColoredCreatureTapTrigger { .. }
                            | StaticAbilityFragment::ControlledSubtypeCastTrigger { .. }
                            | StaticAbilityFragment::AttachmentTrigger(..)
                            | StaticAbilityFragment::AttachmentConditionalTrigger { .. }
                            | StaticAbilityFragment::AttachmentLookAtLibraryTop
                            | StaticAbilityFragment::AttachmentActivation { .. }
                            | StaticAbilityFragment::AttachmentConditionalActivation { .. }
                            | StaticAbilityFragment::AttachmentManaActivation(_)
                            | StaticAbilityFragment::AttachmentMana(..)
                            | StaticAbilityFragment::AttachmentCreatureMana(..)
                            | StaticAbilityFragment::AttachmentLandMana(..)
                            | StaticAbilityFragment::AttachmentSacrificeMana(..)
                            | StaticAbilityFragment::LandMana { .. }
                            | StaticAbilityFragment::ControlledPermanentTapMana { .. }
                            | StaticAbilityFragment::ControlledCounteredCreatureTapMana { .. }
                            | StaticAbilityFragment::ConditionalControlledPermanentTapMana { .. }
                            | StaticAbilityFragment::SourceConditionalTapMana { .. }
                            | StaticAbilityFragment::ControlledTokenTapMana { .. }
                            | StaticAbilityFragment::ControlledSubtypeTapMana { .. }
                            | StaticAbilityFragment::ControlledKindOrSubtypeTapMana { .. } | StaticAbilityFragment::ControlledKindAndSubtypeTapMana { .. }
                            | StaticAbilityFragment::OtherControlledSubtypeTapManaActivation { .. }
                            | StaticAbilityFragment::OtherControlledLegendaryCreatureTapMana(_)
                            | StaticAbilityFragment::OtherControlledPermanentTapMana(_)
                            | StaticAbilityFragment::CounterKeyword(..)
                            | StaticAbilityFragment::CounterKeywordOther(..)
                            | StaticAbilityFragment::CounterKeywordOwnTurn(..)
                            | StaticAbilityFragment::DeathBaronLord
                            | StaticAbilityFragment::LiveKeywords(..)
                    )
                })
            })
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn register_ability_source(&mut self, id: CardId) {
        if !self.state.objects[id as usize].card.has_layer6_provider() {
            return;
        }
        let source = self.object_ref(id);
        if self
            .state
            .roles
            .as_ref()
            .is_some_and(|r| r.ability_timestamps.iter().any(|row| row.source == source))
        {
            return;
        }
        let timestamp = self.static_source_timestamp(source);
        if self.state.objects[id as usize]
            .card
            .static_ability_groups()
            .iter()
            .any(|group| {
                group.fragments.iter().any(|fragment| {
                    matches!(
                        fragment,
                        StaticAbilityFragment::RemoveAttachedAbilities
                            | StaticAbilityFragment::RemoveLiveAbilities(_)
                            | StaticAbilityFragment::BlankOpposingNamedLands
                            | StaticAbilityFragment::LandsLoseNonmanaAbilities
                            | StaticAbilityFragment::LoyaltyPlaneswalkerCreature
                    )
                })
            })
        {
            self.state
                .roles
                .get_or_insert_with(Default::default)
                .ability_removal_sources
                .push(source);
        }
        if self.state.objects[id as usize]
            .card
            .static_ability_groups()
            .iter()
            .any(|group| {
                group.fragments.iter().any(|fragment| {
                    matches!(
                        fragment,
                        StaticAbilityFragment::AttachedCharacteristics(..)
                            | StaticAbilityFragment::AttachedCreatureBase(..)
                            | StaticAbilityFragment::LoyaltyPlaneswalkerCreature
                            | StaticAbilityFragment::AttachedChosenColor
                            | StaticAbilityFragment::ControlledArtifactFood(_)
                            | StaticAbilityFragment::OtherCreaturesFood(_)
                            | StaticAbilityFragment::ControlledLandsAllBasicTypes
                            | StaticAbilityFragment::ControlledNontokenArtifactsAreLands
                            | StaticAbilityFragment::ControlledNontokenCreaturesGainLandType(_)
                            | StaticAbilityFragment::ControlledNonlandPermanentsAreArtifacts
                            | StaticAbilityFragment::NonbasicLandTypeWhileCounter { .. }
                            | StaticAbilityFragment::ControlledNonlandAllColors
                    )
                })
            })
        {
            self.state
                .roles
                .get_or_insert_with(Default::default)
                .characteristic_sources
                .push(source);
        }
        self.state
            .roles
            .get_or_insert_with(Default::default)
            .ability_timestamps
            .push(AbilitySourceTimestampView { source, timestamp });
    }
    pub(super) fn forget_ability_source(&mut self, reference: ObjectRef) {
        self.forget_source_linked_effects(reference);
        if let Some(r) = &mut self.state.roles {
            r.resolved_ability_modifications
                .retain(|row| row.recipient != reference);
        }
        if let Some(state) = &mut self.state.roles {
            state
                .ability_timestamps
                .retain(|row| row.source != reference);
            state
                .ability_removal_sources
                .retain(|&source| source != reference);
            state
                .characteristic_sources
                .retain(|&source| source != reference);
            state.keyword_effects.retain(|row| {
                row.recipient != reference || row.rules.contains(Keywords::PREVENT_COMBAT_TO)
            });
        }
    }
    /// A temporary grant applies to this spell and follows its actual stack-to-battlefield move.
    pub(super) fn grant_stack_keywords(&mut self, spell: ObjectRef, keywords: Keywords) {
        self.grant_stack_keywords_expiring(spell, keywords, Some(self.state.turn));
    }
    pub(super) fn grant_stack_keywords_expiring(
        &mut self,
        spell: ObjectRef,
        keywords: Keywords,
        expires_turn: Option<u32>,
    ) {
        assert_eq!(self.object_ref(spell.card), spell);
        assert_eq!(self.state.objects[spell.card as usize].zone, Zone::Stack);
        if keywords == Keywords::NONE {
            return;
        }
        let timestamp = self.next_role_timestamp();
        self.state
            .roles
            .as_mut()
            .or_rollback("active roles")
            .keyword_effects
            .push(KeywordEffectView {
                recipient: spell,
                origin: KeywordEffectOrigin::Resolution { source: spell },
                keywords,
                rules: Keywords::NONE,
                timestamp,
                expires_turn,
            });
    }
    pub(super) fn continue_stack_characteristics(
        &mut self,
        before: &ObjectView,
        after: ObjectRef,
        destination: Zone,
    ) {
        if let Some(state) = &mut self.state.roles {
            state.continue_stack_characteristics(before, after, destination);
        }
    }
    pub(super) fn grant_keyword_effects(
        &mut self,
        ids: &[CardId],
        source: ObjectRef,
        keywords: Keywords,
    ) {
        let rules = keywords.resolution_rules();
        self.record_keyword_grants(
            ids,
            source,
            keywords.without(rules),
            rules,
            Some(self.state.turn),
        );
    }
    pub(super) fn grant_source_keywords_from_controlled_creatures(
        &mut self,
        item: &SpellView,
        allowed: Keywords,
    ) {
        let Some(source) = item.source.filter(|source| {
            self.on_battlefield(source.id) && self.object_ref(source.id) == source.object
        }) else {
            return;
        };
        let found = ability_evaluation::during_visit(self, || {
            let query = self.characteristic_query();
            let qualified = allowed
                .intersection(Keywords::HEXPROOF_ABILITIES)
                .without(Keywords::HEXPROOF);
            let mut found = Keywords::NONE;
            for (id, object) in self.state.objects.iter().enumerate() {
                legality_work::relation_reads(1);
                let id = id as CardId;
                if object.zone == Zone::Battlefield
                    && object.controller == item.controller
                    && query.kinds(id) & 1 != 0
                {
                    found = found.union(query.keywords(id).intersection(allowed));
                    let missing = qualified.without(found);
                    if missing != Keywords::NONE {
                        found = found.union(query.printed_qualified_hexproof_keywords(id, missing));
                    }
                    if found.contains(allowed) {
                        break;
                    }
                }
            }
            found
        });
        if found != Keywords::NONE {
            self.grant_keyword_effects(&[source.id], source.object, found);
        }
    }

    pub(super) fn grant_keyword_effects_for_incarnation(
        &mut self,
        ids: &[CardId],
        source: ObjectRef,
        keywords: Keywords,
    ) {
        let rules = keywords.resolution_rules();
        self.record_keyword_grants(ids, source, keywords.without(rules), rules, None);
    }
    pub(super) fn grant_keyword_abilities(
        &mut self,
        ids: &[CardId],
        source: ObjectRef,
        keywords: Keywords,
    ) {
        self.record_keyword_grants(ids, source, keywords, Keywords::NONE, Some(self.state.turn));
    }
    pub(super) fn use_toughness_for_combat_assignment(
        &mut self,
        ids: &[CardId],
        source: ObjectRef,
    ) {
        self.record_keyword_grants(
            ids,
            source,
            Keywords::NONE,
            Keywords::COMBAT_DAMAGE_BY_TOUGHNESS,
            Some(self.state.turn),
        );
    }
    fn record_keyword_grants(
        &mut self,
        ids: &[CardId],
        source: ObjectRef,
        keywords: Keywords,
        rules: Keywords,
        expires_turn: Option<u32>,
    ) {
        let granted = keywords.union(rules);
        if ids.is_empty() || granted == Keywords::NONE {
            return;
        }
        // One instruction is one effect, including every simultaneous recipient.
        let timestamp = self.next_role_timestamp();
        self.record_keyword_grants_at(ids, source, keywords, rules, timestamp, expires_turn);
    }
    pub(super) fn record_keyword_grants_at(
        &mut self,
        ids: &[CardId],
        source: ObjectRef,
        keywords: Keywords,
        rules: Keywords,
        timestamp: u64,
        expires_turn: Option<u32>,
    ) {
        let granted = keywords.union(rules);
        if granted == Keywords::NONE {
            return;
        }
        for &id in ids {
            let recipient = self.object_ref(id);
            let object = &mut self.state.objects[id as usize];
            object.gained_keywords = object.gained_keywords.union(granted);
            self.state
                .roles
                .as_mut()
                .or_rollback("active roles")
                .keyword_effects
                .push(KeywordEffectView {
                    recipient,
                    origin: KeywordEffectOrigin::Resolution { source },
                    keywords,
                    rules,
                    timestamp,
                    expires_turn,
                });
        }
    }
    pub(super) fn grant_toxic_to_other_controlled_toxic_creatures(
        &mut self,
        item: &SpellView,
        amount: u32,
        duration: crate::cards::AnimationDuration,
    ) {
        let source = item.source.or_rollback("toxic grant source").object;
        let query = self.characteristic_query();
        let ids: Vec<_> = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(index, object)| {
                let id = index as CardId;
                (object.zone == Zone::Battlefield
                    && object.controller == item.controller
                    && self.object_ref(id) != source
                    && query.kinds(id) & 1 != 0
                    && query.toxic_value(id) != 0)
                    .then_some(id)
            })
            .collect();
        self.grant_toxic(&ids, source, amount, duration);
    }

    pub(super) fn grant_toxic(
        &mut self,
        ids: &[CardId],
        source: ObjectRef,
        amount: u32,
        duration: crate::cards::AnimationDuration,
    ) {
        if ids.is_empty() || amount == 0 {
            return;
        }
        let timestamp = self.next_role_timestamp();
        for &id in ids {
            let recipient = self.object_ref(id);
            self.state
                .roles
                .as_mut()
                .or_rollback("active roles")
                .keyword_effects
                .push(KeywordEffectView {
                    recipient,
                    origin: KeywordEffectOrigin::ResolutionToxic { source, amount },
                    keywords: Keywords::NONE,
                    rules: Keywords::NONE,
                    timestamp,
                    expires_turn: (duration == crate::cards::AnimationDuration::EndOfTurn)
                        .then_some(self.state.turn),
                });
        }
    }
    pub(super) fn grant_keywords_until_next_turn(
        &mut self,
        ids: &[CardId],
        source: ObjectRef,
        controller: Player,
        keywords: Keywords,
    ) {
        self.grant_keyword_effects(ids, source, keywords);
        if ids.is_empty() || keywords == Keywords::NONE {
            return;
        }
        let rows = &mut self
            .state
            .roles
            .as_mut()
            .or_rollback("active roles")
            .keyword_effects;
        let start = rows.len() - ids.len();
        for row in &mut rows[start..] {
            row.origin = KeywordEffectOrigin::ResolutionUntilNextTurn { source, controller };
            row.expires_turn = None;
        }
    }
    pub(super) fn expire_next_turn_keywords(&mut self, player: Player) {
        if let Some(state) = &mut self.state.roles {
            state.keyword_effects.retain(|row| {
                !matches!(
                    row.origin,
                    KeywordEffectOrigin::ResolutionUntilNextTurn { controller, .. }
                        | KeywordEffectOrigin::ResolutionRemovalUntilNextTurn { controller, .. }
                        if controller == player
                )
            });
        }
    }
    pub(super) fn keyword_subjects(&self, item: &SpellView, subject: Subject) -> Vec<CardId> {
        match subject {
            Subject::Entering => self.entering_subject(item).into_iter().collect(),
            Subject::Attached => {
                if let Some(event) = &item.attachment_trigger {
                    // CR 608.2k follows the untargeted attack/block recipient even
                    // after it stops being a creature or the attachment moves.
                    let object = event.recipient;
                    (self.on_battlefield(object.card) && self.object_ref(object.card) == object)
                        .then_some(object.card)
                        .into_iter()
                        .collect()
                } else {
                    // "Enchanted creature" still identifies the last exact permanent
                    // if it ceased to be a creature and the Aura fell off.
                    self.attached_permanent(item).into_iter().collect()
                }
            }
            Subject::Source => item
                .source
                .filter(|source| {
                    self.on_battlefield(source.id) && self.object_ref(source.id) == source.object
                })
                .map(|source| source.id)
                .into_iter()
                .collect(),
            Subject::Targets => item
                .targets
                .iter()
                .filter(|bound| self.same_target_object(**bound))
                .filter_map(|bound| match bound.target {
                    Target::Card(id) => Some(id),
                    _ => None,
                })
                .collect(),
        }
    }
    pub(super) fn record_suspect_keywords(&mut self, recipient: ObjectRef) {
        let timestamp = self.next_role_timestamp();
        self.state
            .roles
            .as_mut()
            .or_rollback("active roles")
            .keyword_effects
            .push(KeywordEffectView {
                recipient,
                origin: KeywordEffectOrigin::Suspected,
                keywords: Keywords::MENACE.union(Keywords::CANT_BLOCK),
                rules: Keywords::NONE,
                timestamp,
                expires_turn: None,
            });
    }
    pub(super) fn forget_suspect_keywords(&mut self, recipient: ObjectRef) {
        if let Some(state) = &mut self.state.roles {
            state.keyword_effects.retain(|row| {
                row.recipient != recipient || row.origin != KeywordEffectOrigin::Suspected
            });
        }
    }
    pub(super) fn expire_keyword_effects(&mut self) {
        if let Some(state) = &mut self.state.roles {
            state
                .keyword_effects
                .retain(|row| row.expires_turn.is_none());
        }
    }
}
