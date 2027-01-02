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
        use StaticAbilityFragment::*;
        self.role().is_some()
            || self.impending_spec().is_some()
            || self.static_fragments().any(|fragment| {
                ability_evaluation::grant_recipients(fragment).is_some()
                    || matches!(
                        fragment,
                        BorrowGraveyardActivations(..)
                            | BorrowAllGraveyardLandActivations
                            | InheritControlledCreatureActivations
                            | InheritLibraryTopActivations(_)
                            | GrantOtherPlaneswalkersSourceLoyaltyAbilities
                            | InheritOtherPlaneswalkerLoyaltyAbilities
                            | InheritOpposingCreatureActivationsWithAnyColor
                            | InheritChosenPermanentNonloyaltyActivationsWithAnyColor
                            | OpposingCreatureKeywordProhibition(_)
                            | RemoveAttachedAbilities
                            | RemoveLiveAbilities(_)
                            | BlankOpposingNamedLands
                            | LandsLoseNonmanaAbilities
                            | LoyaltyPlaneswalkerCreature
                            | RemoveAttachedKeywords(_)
                            | RemoveAttachedKeywordsIf { .. }
                            | ControlAttached
                            | AttachedCharacteristics(..)
                            | AttachedCreatureBase(..)
                            | AttachedChosenColor
                            | AttachmentManaBonus(..)
                            | SourceAdditionalCardTypes(_)
                            | OtherNonAuraEnchantmentsBecomeCreatures { .. }
                            | SourceArtifactCreatureWhileControlNamed { .. }
                            | SourceOffTurnCreature
                            | SourceNoncreatureBelowDevotion { .. }
                            | ControlledCreatureSubtype { .. }
                            | OpposingCreatureSubtype(_)
                            | ControlledCreatureWithCounterSubtype { .. }
                            | ChosenCreatureSubtypeAcrossZones
                            | AllCreatureSubtypesAcrossZones
                            | ControlledForeignOwnedCreatureSubtype(_)
                            | AttachedAllCreatureTypes
                            | SourceTappedCreatureTypes(_)
                            | SourceControllerTurnCreatureTypes(_)
                            | SourceGraveyardAllTypes { .. }
                            | ChosenCreatureType
                            | ProtectionExceptChosenManaValue
                            | ChosenBasicLandType
                            | ChosenBasicLandTypeInAddition
                            | ControlledLandsAllBasicTypes
                            | AttachedLandAllBasicTypes
                            | AllLandsGainBasicType(_)
                            | ControlledNontokenArtifactsAreLands
                            | ControlledNontokenCreaturesGainLandType(_)
                            | ControlledNonlandPermanentsAreArtifacts
                            | NonbasicLandTypeWhileCounter { .. }
                            | ControlledNonlandAllColors
                            | AttachedSubtype(..)
                            | AttachedLegendary
                    )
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
            .static_fragments()
            .any(|fragment| {
                matches!(
                    fragment,
                    StaticAbilityFragment::RemoveAttachedAbilities
                        | StaticAbilityFragment::RemoveLiveAbilities(_)
                        | StaticAbilityFragment::BlankOpposingNamedLands
                        | StaticAbilityFragment::LandsLoseNonmanaAbilities
                        | StaticAbilityFragment::LoyaltyPlaneswalkerCreature
                )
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
            .static_fragments()
            .any(|fragment| {
                matches!(
                    fragment,
                    StaticAbilityFragment::AttachedCharacteristics(..)
                        | StaticAbilityFragment::AttachedCreatureBase(..)
                        | StaticAbilityFragment::LoyaltyPlaneswalkerCreature
                        | StaticAbilityFragment::AttachedChosenColor
                        | StaticAbilityFragment::ControlledArtifactFood(_)
                        | StaticAbilityFragment::OtherCreaturesFood(_)
                        | StaticAbilityFragment::ControlledLandsAllBasicTypes
                        | StaticAbilityFragment::AttachedLandAllBasicTypes
                        | StaticAbilityFragment::AllLandsGainBasicType(_)
                        | StaticAbilityFragment::OtherNonAuraEnchantmentsBecomeCreatures { .. }
                        | StaticAbilityFragment::ControlledNontokenArtifactsAreLands
                        | StaticAbilityFragment::ControlledNontokenCreaturesGainLandType(_)
                        | StaticAbilityFragment::ControlledNonlandPermanentsAreArtifacts
                        | StaticAbilityFragment::NonbasicLandTypeWhileCounter { .. }
                        | StaticAbilityFragment::ControlledNonlandAllColors
                )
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
    pub(super) fn prevent_damaged_creatures_blocking(&mut self, item: &SpellView) {
        let Some(source) = item.source else { return };
        let recipients = self
            .state
            .resolving
            .as_mut()
            .and_then(|resolution| resolution.facts.as_mut())
            .and_then(|facts| facts.damage.as_mut())
            .and_then(|damage| damage.permanents.take())
            .unwrap_or_default();
        let recipients = recipients
            .into_iter()
            .filter(|object| {
                self.object_ref(object.card) == *object
                    && self.on_battlefield(object.card)
                    && self.is_creature(object.card)
            })
            .map(|object| object.card)
            .collect::<Vec<_>>();
        self.grant_keyword_effects(&recipients, source.object, Keywords::CANT_BLOCK);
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
    pub(super) fn grant_keywords_from_controlled_creatures(
        &mut self,
        item: &SpellView,
        allowed: Keywords,
        share: bool,
    ) {
        let Some(source) = item.source.filter(|source| {
            share || (self.on_battlefield(source.id) && self.object_ref(source.id) == source.object)
        }) else {
            return;
        };
        // Read the complete cohort before granting anything. A team grant still
        // needs later recipients even after every allowed ability has been found.
        let mut recipients = Vec::new();
        let found = ability_evaluation::during_visit(self, || {
            let query = self.characteristic_query();
            let mut found = Keywords::NONE;
            for (id, object) in self.state.objects.iter().enumerate() {
                legality_work::relation_reads(1);
                let id = id as CardId;
                if object.zone == Zone::Battlefield
                    && object.controller == item.controller
                    && query.kinds(id) & 1 != 0
                {
                    if share {
                        recipients.push(id);
                        if found.contains(allowed) {
                            continue;
                        }
                    }
                    found = found.union(query.keywords(id).intersection(allowed));
                    if !share && found.contains(allowed) {
                        break;
                    }
                }
            }
            found
        });
        if found != Keywords::NONE {
            let ids = if share {
                recipients.as_slice()
            } else {
                std::slice::from_ref(&source.id)
            };
            self.grant_keyword_effects(ids, source.object, found);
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
        let prohibitions = ability_evaluation::KeywordProhibitions::for_grant(self, keywords);
        for &id in ids {
            let keywords = prohibitions.allowed(id, keywords);
            let granted = keywords.union(rules);
            if granted == Keywords::NONE {
                continue;
            }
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
        if ids.is_empty() || keywords == Keywords::NONE {
            return;
        }
        // A prohibition may suppress only a subset of these grants.
        let start = self
            .state
            .roles
            .as_ref()
            .map_or(0, |roles| roles.keyword_effects.len());
        self.grant_keyword_effects(ids, source, keywords);
        let rows = &mut self
            .state
            .roles
            .as_mut()
            .or_rollback("active roles")
            .keyword_effects;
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
    /// Resolve an untargeted subject or a single target without allocating.
    /// Only the same incarnation of a permanent can be affected.
    pub(super) fn single_permanent_subject(
        &self,
        item: &SpellView,
        subject: Subject,
    ) -> Option<CardId> {
        match subject {
            Subject::Entering => self.entering_subject(item),
            Subject::Event | Subject::DamageDealer | Subject::DamageRecipient => {
                let object = item.event_subject(subject)?;
                (self.on_battlefield(object.card) && self.object_ref(object.card) == object)
                    .then_some(object.card)
            }
            Subject::Attached => {
                // CR 608.2k follows the event recipient even after detachment.
                if let Some(event) = &item.attachment_trigger {
                    let object = event.recipient;
                    (self.on_battlefield(object.card) && self.object_ref(object.card) == object)
                        .then_some(object.card)
                } else {
                    // An Aura that has left play can still identify the last enchanted permanent.
                    self.attached_permanent(item)
                }
            }
            Subject::Source => item
                .source
                .filter(|source| {
                    self.on_battlefield(source.id) && self.object_ref(source.id) == source.object
                })
                .map(|source| source.id),
            Subject::Targets => match item.targets.as_slice() {
                [bound] => self.subject_target(*bound),
                _ => None,
            },
        }
    }

    pub(super) fn subject_target(&self, bound: BoundTarget) -> Option<CardId> {
        match bound.target {
            Target::Card(id) if self.same_target_object(bound) => Some(id),
            _ => None,
        }
    }

    fn subject_ids<'a>(
        &'a self,
        item: &'a SpellView,
        subject: Subject,
    ) -> impl Iterator<Item = CardId> + 'a {
        let (single, targets) = if subject == Subject::Targets {
            (None, item.targets.as_slice())
        } else {
            (self.single_permanent_subject(item, subject), &[][..])
        };
        single.into_iter().chain(
            targets
                .iter()
                .filter_map(|bound| self.subject_target(*bound)),
        )
    }

    pub(super) fn permanent_subjects(&self, item: &SpellView, subject: Subject) -> Vec<CardId> {
        self.subject_ids(item, subject).collect()
    }

    /// Roles and base stats use a creature as the recipient of an attachment.
    pub(super) fn characteristic_subjects(
        &self,
        item: &SpellView,
        subject: Subject,
    ) -> Vec<ObjectRef> {
        self.subject_ids(item, subject)
            .filter(|&id| subject != Subject::Attached || self.is_creature(id))
            .map(|id| self.object_ref(id))
            .collect()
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
