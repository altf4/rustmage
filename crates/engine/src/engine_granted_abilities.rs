//! Event-qualified ability grants reuse immutable programs and owned packets.
use super::ability_world::CharacteristicWorld;
use super::characteristic_query::CharacteristicQuery;
use super::*;
use crate::cards::{StaticAbilityFragment, TriggeredAbility};
use std::rc::Rc;

// Trigger dispatch accepts both printed and acquired template slots. Owned
// packets always retain the original index in their immutable definition.
pub(super) const ACQUIRED_TRIGGER_INDEX: usize = u16::MAX as usize + 1;
pub(super) const COPIED_TRIGGER_INDEX: usize = 2 * ACQUIRED_TRIGGER_INDEX;

/// A single cast or copy can queue many abilities on the same permanent.
/// Keep one immutable view and the exact surviving slot through dispatch.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone)]
pub(super) struct SpellTriggerSource {
    pub(super) source: Rc<ObjectView>,
    pub(super) grant: Option<AttachmentTriggerView>,
    ability: Option<usize>,
    slot: Option<usize>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellTriggerSource {
    pub(super) fn templates(
        &self,
    ) -> impl Iterator<Item = (usize, &'static TriggeredAbility)> + '_ {
        self.source
            .trigger_templates_from(self.grant.as_ref())
            .filter(move |(index, _)| self.ability.is_none_or(|exact| *index == exact))
    }

    pub(super) fn queue(&self, game: &mut Game, index: usize) -> bool {
        game.queue_trigger_with_batch_guards(
            &self.source,
            index,
            self.grant.map(Box::new),
            self.slot,
            None,
        )
    }
}

/// Fragment positions distinguish grants from the same printed line. The
/// queue checks the full provider identity against the frozen recipient.
fn cast_grant_key(source: CardId, line: u16, fragment: u16, ability: u16) -> u128 {
    (u128::from(source) << 48)
        | (u128::from(line) << 32)
        | (u128::from(fragment) << 16)
        | u128::from(ability)
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum CastRecipients {
    Creatures { nontoken: bool },
    ArtifactCreatures,
    Subtype(&'static str),
}

struct CastRecipient {
    source: Rc<ObjectView>,
    // Without layer-six effects the printed fragments are authoritative.
    slots: Option<linear::IdIndex>,
}

impl CastRecipient {
    fn freeze(world: &CharacteristicQuery<'_>, id: CardId, origin: Option<u64>) -> Self {
        let slots = world.visible_ability_grants(id).map(|grants| {
            let mut slots = linear::IdIndex::default();
            for (slot, grant) in grants.enumerate() {
                legality_work::charge(1);
                if let (
                    ability_order::GrantedAbilityKind::TriggeredTemplate(ability),
                    Some((line, fragment)),
                ) = (grant.kind, grant.fragment)
                {
                    slots.insert(
                        cast_grant_key(grant.source.card, line, fragment, ability),
                        slot,
                    );
                }
            }
            slots
        });
        Self {
            source: Rc::new(world.object_view_with_provided_origin(id, origin)),
            slots,
        }
    }
}

/// A declaration freezes its post-tap sources before any attack trigger is
/// queued. Keep the exact grant slots and observer positions in that pass.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Default)]
pub(super) struct DeclaredAttackViews {
    pub(super) sources: Vec<ObjectView>,
    pub(super) positions: linear::IdIndex,
    grants: Vec<AttackGrant>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
struct AttackGrant {
    attacker: usize,
    slot: usize,
    ability: usize,
    event: Box<AttachmentTriggerView>,
    extra: usize,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn trigger_templates(
    printed: Card,
    acquired: Option<Card>,
    copied: Option<CopiedTriggersView>,
) -> impl Iterator<Item = (usize, &'static TriggeredAbility)> {
    printed
        .triggers()
        .iter()
        .enumerate()
        .filter(|(_, ability)| !matches!(ability.condition, TriggerCondition::CopiedTemplate(_)))
        .chain(
            acquired
                .into_iter()
                .flat_map(|card| card.triggers().iter().enumerate())
                .filter(|(_, ability)| copied_triggers::is_donor_trigger(ability))
                .map(|(index, ability)| (ACQUIRED_TRIGGER_INDEX + index, ability)),
        )
        .chain(
            copied
                .into_iter()
                .flat_map(|view| view.slots())
                .filter_map(|(slot, template)| {
                    template
                        .trigger()
                        .map(|trigger| (COPIED_TRIGGER_INDEX + slot, trigger))
                }),
        )
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl ObjectView {
    /// Decode a dispatch slot to the definition, original ability and donor cohort.
    pub(super) fn trigger_template_identity(
        &self,
        index: usize,
    ) -> Option<(Card, u16, Option<u64>)> {
        if let Some(slot) = index.checked_sub(COPIED_TRIGGER_INDEX) {
            let template = self.copied_triggers.as_ref()?.templates().get(slot)?;
            Some((template.definition, template.ability, Some(template.cohort)))
        } else if let Some(slot) = index.checked_sub(ACQUIRED_TRIGGER_INDEX) {
            let grant = self.acquired_triggers.as_ref()?;
            Some((
                grant.definition,
                u16::try_from(slot).ok()?,
                Some(grant.cohort),
            ))
        } else {
            Some((self.card, u16::try_from(index).ok()?, None))
        }
    }

    pub(super) fn trigger_link_cohort(&self, index: usize) -> Option<u64> {
        self.trigger_template_identity(index)
            .and_then(|(_, _, cohort)| cohort)
    }

    pub(super) fn trigger_templates(
        &self,
    ) -> impl Iterator<Item = (usize, &'static TriggeredAbility)> + use<> {
        self.trigger_templates_from(None)
    }

    pub(super) fn trigger_templates_from(
        &self,
        grant: Option<&AttachmentTriggerView>,
    ) -> impl Iterator<Item = (usize, &'static TriggeredAbility)> + use<> {
        let grant = grant.filter(|event| event.granted);
        let slot = grant
            .and_then(|event| event.static_origin)
            .map(|origin| usize::from(origin.ability));
        match grant {
            Some(grant) => trigger_templates(grant.granting_card, None, None),
            None => trigger_templates(
                self.card,
                self.acquired_triggers
                    .as_ref()
                    .map(|grant| grant.definition),
                self.copied_triggers.clone(),
            ),
        }
        .filter(move |(index, _)| slot.is_none_or(|slot| *index == slot))
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// Cheap event-source prefilter. The trigger-time view checks ability removal.
    pub(super) fn has_trigger(
        &self,
        id: CardId,
        matches: impl Fn(&TriggeredAbility) -> bool,
    ) -> bool {
        self.state.objects[id as usize]
            .card
            .triggers()
            .iter()
            .any(|ability| {
                !matches!(ability.condition, TriggerCondition::CopiedTemplate(_))
                    && matches(ability)
            })
            || copied_triggers::templates(self, id).is_some_and(|view| {
                view.templates()
                    .iter()
                    .filter_map(|template| template.trigger())
                    .any(&matches)
            })
            || borrowed_activations::chosen_trigger_donor(self, id).is_some_and(|grant| {
                grant
                    .definition
                    .triggers()
                    .iter()
                    .any(|ability| copied_triggers::is_donor_trigger(ability) && matches(ability))
            })
    }
    pub(super) fn attachment_recipient(&self, grantor: CardId) -> Option<ObjectRef> {
        let giver = self.state.objects.get(grantor as usize)?;
        let recipient = giver.attached_to?;
        (giver.zone == Zone::Battlefield
            && !self.is_creature(grantor)
            && self.on_battlefield(recipient.card)
            && self.object_ref(recipient.card) == recipient
            && if ability_world::CharacteristicWorld::is_aura(self, grantor) {
                self.battlefield_aura_can_enchant(grantor, recipient)
            } else {
                equipment::can_attach(self, self.object_ref(grantor), recipient)
            })
        .then_some(recipient)
    }
    /// Resolve every grant of an exact slot against the post-event battlefield.
    pub(super) fn attachment_trigger_source(
        &self,
        provider: &ObjectView,
        index: usize,
    ) -> Option<(ObjectView, Vec<AttachmentTriggerView>)> {
        let recipient = provider.attached_to?;
        let world = self.characteristic_query();
        if !self.live_attachment_grants_trigger(&world, provider, recipient) {
            return None;
        }
        Self::attachment_trigger_at(&world, provider, recipient, index)
    }

    pub(super) fn live_attachment_grants_trigger(
        &self,
        world: &CharacteristicQuery<'_>,
        provider: &ObjectView,
        recipient: ObjectRef,
    ) -> bool {
        if world.is_aura(provider.id) {
            world.attached_trigger_recipient(provider.reference, recipient)
        } else {
            self.attachment_recipient(provider.id) == Some(recipient)
        }
    }

    /// Look back at the active grant just before a simultaneous departure.
    /// The current attachment can still exist when a state-based action is
    /// about to remove it for protection or another enchantment restriction.
    pub(super) fn departure_attachment_trigger_source(
        world: &CharacteristicQuery<'_>,
        provider: &ObjectView,
        index: usize,
    ) -> Option<(ObjectView, Vec<AttachmentTriggerView>)> {
        let recipient = provider.attached_to?;
        if !world.attached_trigger_recipient(provider.reference, recipient) {
            return None;
        }
        Self::attachment_trigger_at(world, provider, recipient, index)
    }

    fn attachment_trigger_at(
        world: &CharacteristicQuery<'_>,
        provider: &ObjectView,
        recipient: ObjectRef,
        index: usize,
    ) -> Option<(ObjectView, Vec<AttachmentTriggerView>)> {
        let grants = world.indexed_static_triggers(
            AttachmentTriggerView {
                grantor: provider.reference,
                granting_card: provider.card,
                recipient,
                defender: None,
                static_origin: None,
                granted: true,
                origin: provider.copied_grant_origin(),
            },
            Some(index),
        );
        (!grants.is_empty()).then(|| (world.object_view(recipient.card), grants))
    }

    /// Only indexed observers are visited. Ordinary sources allocate no grant packet.
    pub(super) fn indexed_trigger_sources(
        &self,
        ids: &[CardId],
    ) -> Vec<(ObjectView, Option<AttachmentTriggerView>)> {
        if ids.len() <= 1 {
            return self.collect_trigger_sources(ids);
        }
        // A batch reads one immutable board. Share its layer-four grants and
        // attachment rows while collecting witnesses, before any trigger queues.
        ability_evaluation::during_visit(self, || self.collect_trigger_sources(ids))
    }

    fn collect_trigger_sources(
        &self,
        ids: &[CardId],
    ) -> Vec<(ObjectView, Option<AttachmentTriggerView>)> {
        let mut out = Vec::new();
        let query = std::cell::OnceCell::new();
        for &id in ids {
            if self.state.objects[id as usize].zone == Zone::PhasedOut {
                continue;
            }
            let world = query.get_or_init(|| {
                let world = self.characteristic_query();
                if ids.len() > 1 {
                    world.with_contributor_index()
                } else {
                    world
                }
            });
            let giver = world.object_view(id);
            if giver.trigger_templates().any(|(_, a)| {
                !a.condition.is_granted()
                    && matches!(
                        a.condition.event(),
                        TriggerCondition::SelfCrewsOrSaddles
                            | TriggerCondition::SelfCrewsVehicle
                            | TriggerCondition::Scried
                            | TriggerCondition::ScryOrSurveil
                            | TriggerCondition::Surveilled
                            | TriggerCondition::FirstSurveilThisTurn
                            | TriggerCondition::ScryToBottom
                            | TriggerCondition::BecomesRenowned { .. }
                            | TriggerCondition::FirstInvestigateThisTurn
                            | TriggerCondition::Proliferated(_)
                            | TriggerCondition::PermanentCardsEnterYourGraveyard
                            | TriggerCondition::CreatureCardsEnterYourGraveyard
                            | TriggerCondition::CreatureCardsEnterAnyGraveyard
                            | TriggerCondition::CreatureCardEntersAnyGraveyardExceptFromBattlefield
                            | TriggerCondition::CardEntersGraveyard(_)
                            | TriggerCondition::LandCardEntersYourGraveyard
                            | TriggerCondition::CreatureCardEntersYourGraveyard
                            | TriggerCondition::CreatureCardEntersOpponentGraveyard
                            | TriggerCondition::LandCardsEnterYourGraveyard
                            | TriggerCondition::FirstLandCardsEnterYourGraveyard
                            | TriggerCondition::CreatureDiesOrCreatureCardEntersGraveyardFromLibrary
                            | TriggerCondition::PermanentCardEntersYourGraveyardFromLibrary
                            | TriggerCondition::CardsEnterYourGraveyardFromLibrary
                            | TriggerCondition::LandCardsEnterYourGraveyardFromLibrary
                            | TriggerCondition::CreatureCardsEnterYourGraveyardFromLibrary
                            | TriggerCondition::CardsPutIntoExile
                            | TriggerCondition::SpellCast { .. }
                            | TriggerCondition::ControlledStackItemCounteredSpell
                            | TriggerCondition::InstantSorceryCastOrCopied(_)
                            | TriggerCondition::SpellCastUsingSourceMana(_)
                            | TriggerCondition::NonbasicLandTappedForMana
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
                            | TriggerCondition::CardDrawn { .. }
                            | TriggerCondition::FirstCardDrawnInOwnDrawStep
                            | TriggerCondition::LibrarySearched { .. }
                            | TriggerCondition::DiscoveredYou
                            | TriggerCondition::CaseSolved(_)
                            | TriggerCondition::SourceDealtCombatDamage
                            | TriggerCondition::AttachedDealtDamage
                            | TriggerCondition::AttachedDealtCombatDamage
                            | TriggerCondition::PlayerDamaged { .. }
                            | TriggerCondition::AttachedPlayerDamaged
                            | TriggerCondition::CreatureDealsCombatDamageToEnchantedPlayer
                            | TriggerCondition::CombatDamageToController
                            | TriggerCondition::CreatureDamaged { .. }
                            | TriggerCondition::PermanentDamaged { .. }
                            | TriggerCondition::ControlledCreatureCombatDamagesPlaneswalker
                            | TriggerCondition::ControlledDeathtouchCreatureDamagesPlaneswalker
                            | TriggerCondition::ControlledDeathtouchCreatureDamagesPlayerOrPlaneswalker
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
                            | TriggerCondition::ControlledNoncombatDamageMatchesCreatureToughness
                            | TriggerCondition::LifeGained { .. }
                            | TriggerCondition::SelfEntersOrYouGainLife
                            | TriggerCondition::LifeGainedFromWhiteInstantSorcery
                            | TriggerCondition::LifePaid { .. }
                            | TriggerCondition::LifeGainedOrLostOwnTurn
                            | TriggerCondition::DayNightChanged
                            | TriggerCondition::DungeonCompleted
                            | TriggerCondition::AtStep { .. }
                            | TriggerCondition::AtStepWithLinkedExile { .. }
                            | TriggerCondition::OwnUntapStepUntaps
                            | TriggerCondition::ControlledPermanentTransforms { .. }
                            | TriggerCondition::ControlledNonHumanCreatureTransforms
                            | TriggerCondition::EquippedCreatureTransforms
                            | TriggerCondition::ControlledPermanentTransformsOrEntersTransformed
                            | TriggerCondition::SelfTurnedFaceUp
                            | TriggerCondition::SelfEntersOrTurnsFaceUp
                            | TriggerCondition::FilteredEntersOrTurnsFaceUpYou { .. }
                            | TriggerCondition::PermanentYouControlTurnedFaceUp
                            | TriggerCondition::AnyPermanentTurnedFaceUp
                            | TriggerCondition::SelfOrControlledCreatureTurnedFaceUp
                            | TriggerCondition::ControlledPermanentTurnedFaceUpIfCreature
                            | TriggerCondition::OtherControlledCreatureTurnedFaceUp
                            | TriggerCondition::YouTurnPermanentFaceUp
                            | TriggerCondition::FaceDownPermanentEntersOrTurnsUpYou
                            | TriggerCondition::YouManifestDread
                            | TriggerCondition::YouForetell
                            | TriggerCondition::Eerie
                    )
            }) {
                out.push((giver.clone(), None));
            }
            if !giver
                .card
                .triggers()
                .iter()
                .any(|ability| ability.condition.is_granted())
            {
                continue;
            }
            if giver.card.static_fragments().any(|fragment| {
                matches!(
                    fragment,
                    crate::cards::StaticAbilityFragment::OtherEnchantmentStepTrigger(_)
                )
            }) {
                for index in 0..self.state.objects.len() {
                    let recipient = index as CardId;
                    if recipient == id
                        || !self.on_battlefield(recipient)
                        || self.current_kinds(recipient) & 32 == 0
                    {
                        continue;
                    }
                    let grants = world.indexed_static_triggers(
                        AttachmentTriggerView {
                            grantor: giver.reference,
                            granting_card: giver.card,
                            recipient: self.object_ref(recipient),
                            defender: None,
                            granted: true,
                            origin: giver.copied_grant_origin(),
                            static_origin: None,
                        },
                        None,
                    );
                    if !grants.is_empty() {
                        let source = world.object_view(recipient);
                        out.extend(
                            grants
                                .into_iter()
                                .map(|grant| (source.clone(), Some(grant))),
                        );
                    }
                }
                continue;
            }
            let harnessed =
                ability_world::CharacteristicWorld::harnessed(self, id).then_some(giver.reference);
            if harnessed.is_none() && giver.attached_to.is_none() {
                continue;
            }
            let attachment = giver
                .attached_to
                .filter(|&recipient| self.live_attachment_grants_trigger(world, &giver, recipient));
            for recipient in harnessed.into_iter().chain(attachment) {
                let grants = world.indexed_static_triggers(
                    AttachmentTriggerView {
                        grantor: giver.reference,
                        granting_card: giver.card,
                        recipient,
                        defender: None,
                        granted: true,
                        origin: giver.copied_grant_origin(),
                        static_origin: None,
                    },
                    None,
                );
                if !grants.is_empty() {
                    let source = world.object_view(recipient.card);
                    out.extend(
                        grants
                            .into_iter()
                            .map(|grant| (source.clone(), Some(grant))),
                    );
                }
            }
        }
        out
    }

    pub(super) fn spell_trigger_sources(
        &self,
        player: Player,
        copying: bool,
    ) -> impl Iterator<Item = SpellTriggerSource> + use<> {
        let collect = || {
            let indexed = self.collect_trigger_sources(&self.state.cast_sources);
            let controlled = self.controlled_cast_trigger_sources(player, copying);
            indexed
                .into_iter()
                .map(|(source, grant)| SpellTriggerSource {
                    source: Rc::new(source),
                    grant,
                    ability: None,
                    slot: None,
                })
                .chain(controlled)
        };
        if self.state.cast_sources.len() <= 1 {
            collect()
        } else {
            ability_evaluation::during_visit(self, collect)
        }
    }

    /// Controlled-permanent grants are indexed by their provider, but each
    /// surviving recipient owns a separate trigger. Keep the exact template
    /// slot so a provider's other granted abilities cannot fire from this row.
    fn controlled_cast_trigger_sources(
        &self,
        caster: Player,
        copying: bool,
    ) -> Vec<SpellTriggerSource> {
        let mut sources = Vec::new();
        let query = std::cell::OnceCell::new();
        let origins = copy_grant_origins::BatchOrigins::default();
        let mut recipients = linear::IdMap::<Option<CastRecipient>>::default();
        let mut cohorts = std::collections::BTreeMap::new();
        for &id in &self.state.cast_sources {
            let provider = &self.state.objects[id as usize];
            if provider.zone != Zone::Battlefield {
                continue;
            }
            let grantor = self.object_ref(id);
            let granting_card = provider.card;
            for (index, group) in granting_card.static_ability_groups().iter().enumerate() {
                for (part, fragment) in group.fragments.iter().enumerate() {
                    // Build a shared list including the provider. Apply
                    // "other" separately for each provider as we emit grants.
                    let mut filter = *fragment;
                    let (ability, set, other) = match &mut filter {
                        StaticAbilityFragment::ControlledCreatureTrigger {
                            ability,
                            other,
                            nontoken,
                        } => (
                            *ability,
                            CastRecipients::Creatures {
                                nontoken: *nontoken,
                            },
                            std::mem::take(other),
                        ),
                        StaticAbilityFragment::ControlledArtifactCreatureTrigger { ability } => {
                            (*ability, CastRecipients::ArtifactCreatures, false)
                        }
                        StaticAbilityFragment::ControlledSubtypeCastTrigger {
                            ability,
                            other,
                            subtype,
                        } => (
                            *ability,
                            CastRecipients::Subtype(*subtype),
                            std::mem::take(other),
                        ),
                        _ => continue,
                    };
                    let Some(template) = granting_card.triggers().get(usize::from(ability)) else {
                        continue;
                    };
                    let condition = template.condition;
                    let relation = match condition.event() {
                        TriggerCondition::SpellCast { relation, .. } if !copying => relation,
                        TriggerCondition::InstantSorceryCastOrCopied(relation) => relation,
                        _ => continue,
                    };
                    if !condition.is_granted() || !relation.matches(provider.controller, caster) {
                        continue;
                    }

                    let world =
                        query.get_or_init(|| self.characteristic_query().with_contributor_index());
                    if !world.continuous_group_available(grantor, index, group) {
                        continue;
                    }
                    let cohort = cohorts
                        .entry((provider.controller.index(), set))
                        .or_insert_with(|| {
                            legality_work::charge(self.state.objects.len());
                            (0..self.state.objects.len())
                                .map(|i| i as CardId)
                                .filter(|&recipient| {
                                    world
                                        .controlled_trigger_ability(grantor, recipient, filter)
                                        .is_some()
                                })
                                .collect::<Vec<_>>()
                        });
                    let part = u16::try_from(part).capacity("cast grant fragment");
                    let key = cast_grant_key(id, group.line, part, ability);
                    let origin = origins.get(self, grantor);
                    for &recipient in legality_work::rows(cohort) {
                        if other && id == recipient {
                            continue;
                        }
                        let frozen =
                            recipients
                                .entry(u128::from(recipient))
                                .get_or_insert_with(|| {
                                    CastRecipient::freeze(
                                        world,
                                        recipient,
                                        origins.get(self, self.object_ref(recipient)),
                                    )
                                });
                        let slot = if let Some(slots) = &frozen.slots {
                            let Some(slot) = slots.get(key) else {
                                continue;
                            };
                            Some(slot)
                        } else {
                            None
                        };
                        let grant = AttachmentTriggerView {
                            grantor,
                            granting_card,
                            recipient: frozen.source.reference,
                            defender: None,
                            static_origin: None,
                            granted: true,
                            origin,
                        };
                        sources.push(SpellTriggerSource {
                            source: Rc::clone(&frozen.source),
                            grant: Some(grant),
                            ability: Some(usize::from(ability)),
                            slot,
                        });
                    }
                }
            }
        }
        sources
    }

    /// Use only grants surviving layer six on the recipient. In particular,
    /// simultaneous entries see new providers and departures use the old grants.
    fn creature_event_grants(
        &self,
        source: &ObjectView,
        event: TriggerCondition,
        origins: Option<&copy_grant_origins::BatchOrigins>,
    ) -> impl Iterator<Item = (usize, usize, Box<AttachmentTriggerView>)> {
        source
            .abilities
            .iter()
            .flat_map(|view| legality_work::rows(&view.grants))
            .enumerate()
            .filter_map(move |(slot, instance)| {
                let ability = instance.ability?;
                let index = usize::from(ability);
                let card = instance.granting_card;
                let condition = card.triggers().get(index)?.condition;
                if !condition.is_granted()
                    || condition.event() != event
                    || !card.static_fragments().any(|fragment| match *fragment {
                        StaticAbilityFragment::OwnedCommanderCreatureTrigger { ability: slot } => {
                            source.commander && slot == ability
                        }
                        StaticAbilityFragment::ControlledCreatureSubtypeEntryTrigger {
                            ability: slot,
                            ..
                        } => event == TriggerCondition::SelfEnters && slot == ability,
                        StaticAbilityFragment::ControlledCreatureSubtypeAttackTrigger {
                            ability: slot,
                            ..
                        } => event == TriggerCondition::SelfAttacks && slot == ability,
                        _ => false,
                    })
                {
                    return None;
                }
                Some((
                    slot,
                    index,
                    Box::new(AttachmentTriggerView {
                        grantor: instance.grantor,
                        granting_card: card,
                        recipient: source.reference,
                        defender: None,
                        static_origin: None,
                        granted: true,
                        origin: match origins {
                            Some(origins) => origins.get(self, instance.grantor),
                            None => self.copied_grant_origin(instance.grantor),
                        },
                    }),
                ))
            })
    }

    pub(super) fn granted_creature_zone_triggers(
        &mut self,
        source: &ObjectView,
        event: &ZoneChange,
        entry_rules: Option<&entry_batch_triggers::EntryTriggerRules>,
    ) {
        if !source.is_creature() || entry_rules.is_none() && !source.commander {
            return;
        }
        let condition = if entry_rules.is_some() {
            TriggerCondition::SelfEnters
        } else {
            TriggerCondition::SelfLeaves
        };
        let grants: Vec<_> = self
            .creature_event_grants(
                source,
                condition,
                entry_rules.map(|rules| &rules.grant_origins),
            )
            .collect();
        // The source is immutable across dispatch. Preserve its original
        // slot through filtering so each grant can be checked in constant time.
        for (slot, index, grant) in grants {
            if self.queue_zone_trigger_with_entry_counts(
                source,
                index,
                event,
                Some(grant),
                Some(slot),
                None,
            ) && let Some(entry_rules) = entry_rules
            {
                self.add_entry_trigger_multiplicity(
                    source,
                    std::slice::from_ref(&source.reference),
                    entry_rules,
                );
                let packet = self.state.pending_trigger_mut();
                packet.entering_object = Some(source.reference);
                packet.cast_event = event.cast_event.clone();
            }
        }
    }

    pub(super) fn declared_attack_views(
        &self,
        declared: &[AttackDeclaration],
    ) -> DeclaredAttackViews {
        let mut views = DeclaredAttackViews::default();
        if declared.is_empty() {
            return views;
        }
        ability_evaluation::during_visit(self, || {
            let query = self.characteristic_query().with_contributor_index();
            let origins = copy_grant_origins::BatchOrigins::default();
            let mut multipliers = [None; 2];
            views.sources.reserve(declared.len());
            for (attacker, attack) in legality_work::rows(declared).iter().enumerate() {
                let id = attack.card;
                let source = query
                    .object_view_with_provided_origin(id, origins.get(self, self.object_ref(id)));
                if self.state.bend_sources.is_some() && source.is_creature() {
                    views
                        .positions
                        .insert(linear::identity(Some(source.reference)), attacker);
                }
                for (slot, ability, mut event) in self.creature_event_grants(
                    &source,
                    TriggerCondition::SelfAttacks,
                    Some(&origins),
                ) {
                    event.defender = Some(self.defending_player_for_attack(attack.defender));
                    // The only attack-specific scope is ControlledPermanentAttack.
                    // Ordinary multipliers are already frozen on each source.
                    let extra = *multipliers[source.controller.index()].get_or_insert_with(|| {
                        trigger_multiplicity::additional_attack_triggers(&query, id)
                    });
                    views.grants.push(AttackGrant {
                        attacker,
                        slot,
                        ability,
                        event,
                        extra,
                    });
                }
                views.sources.push(source);
            }
            views
        })
    }

    pub(super) fn granted_creature_attack_triggers(&mut self, views: &mut DeclaredAttackViews) {
        legality_work::charge(views.grants.len());
        for grant in std::mem::take(&mut views.grants) {
            self.queue_attack_trigger_with_grant(
                &views.sources[grant.attacker],
                grant.ability,
                Some(grant.event),
                Some(grant.slot),
                Some(grant.extra),
            );
        }
    }

    pub(super) fn queue_controlled_creature_tap_grants(&mut self, changed: &[(Player, CardId)]) {
        let mut triggered = Vec::new();
        let query = std::cell::OnceCell::new();
        for &id in &self.state.tap_sources {
            let provider = &self.state.objects[id as usize];
            if provider.zone != Zone::Battlefield {
                continue;
            }
            let grantor = self.object_ref(id);
            let granting_card = provider.card;
            for (index, group) in granting_card.static_ability_groups().iter().enumerate() {
                for fragment in group.fragments {
                    let StaticAbilityFragment::OtherControlledColoredCreatureTapTrigger {
                        ability,
                        ..
                    } = *fragment
                    else {
                        continue;
                    };
                    let template = &granting_card.triggers()[usize::from(ability)];
                    assert!(
                        template.condition.is_granted()
                            && template.condition.event() == TriggerCondition::SelfBecomesTapped,
                        "colored tap grant requires a granted self-tap trigger"
                    );
                    let world = query.get_or_init(|| self.characteristic_query());
                    if !world.continuous_group_available(grantor, index, group) {
                        continue;
                    }
                    for &(_, recipient) in changed {
                        if world.controlled_trigger_ability(grantor, recipient, *fragment)
                            == Some(ability)
                        {
                            let source = world.object_view(recipient);
                            let grant = AttachmentTriggerView {
                                grantor,
                                granting_card,
                                recipient: source.reference,
                                defender: None,
                                static_origin: None,
                                granted: true,
                                origin: self.copied_grant_origin(grantor),
                            };
                            triggered.push((source, grant, usize::from(ability)));
                        }
                    }
                }
            }
        }
        for (source, grant, index) in triggered {
            self.queue_trigger_from(&source, index, Some(Box::new(grant)));
        }
    }

    /// A static provider is indexed once, while each live artifact creature
    /// recipient owns a separate combat-damage trigger. Evaluate the grant
    /// against the current characteristic world after the damage event.
    pub(super) fn controlled_player_damage_trigger_sources(
        &self,
    ) -> Vec<(ObjectView, AttachmentTriggerView, usize)> {
        let mut sources = Vec::new();
        let query = std::cell::OnceCell::new();
        for &id in &self.state.damage_sources {
            let provider = &self.state.objects[id as usize];
            if provider.zone != Zone::Battlefield {
                continue;
            }
            let grantor = self.object_ref(id);
            let granting_card = provider.card;
            for (index, group) in granting_card.static_ability_groups().iter().enumerate() {
                for fragment in group.fragments {
                    let ability = match *fragment {
                        StaticAbilityFragment::ControlledArtifactCreatureTrigger { ability } => {
                            ability
                        }
                        _ => continue,
                    };
                    let Some(template) = granting_card.triggers().get(usize::from(ability)) else {
                        continue;
                    };
                    if !template.condition.is_granted()
                        || !matches!(
                            template.condition.event(),
                            TriggerCondition::PlayerDamaged { .. }
                        )
                    {
                        continue;
                    }
                    let world = query.get_or_init(|| self.characteristic_query());
                    if !world.continuous_group_available(grantor, index, group) {
                        continue;
                    }
                    for (recipient, object) in self.state.objects.iter().enumerate() {
                        let recipient = recipient as CardId;
                        if object.zone != Zone::Battlefield
                            || world.controlled_trigger_ability(grantor, recipient, *fragment)
                                != Some(ability)
                        {
                            continue;
                        }
                        let source = world.object_view(recipient);
                        if !source.grant_available(grantor, granting_card, ability, None) {
                            continue;
                        }
                        sources.push((
                            source.clone(),
                            AttachmentTriggerView {
                                grantor,
                                granting_card,
                                recipient: source.reference,
                                defender: None,
                                static_origin: None,
                                granted: true,
                                origin: self.copied_grant_origin(grantor),
                            },
                            usize::from(ability),
                        ));
                    }
                }
            }
        }
        sources
    }
}
