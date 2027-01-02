//! Direct typed persistent evolution and non-targeting growth-card costs.
use super::ability_order::ActivationRecipients;
use super::ability_world::CharacteristicWorld;
use super::*;
use crate::cards::StaticAbilityFragment;

// A fixed removal on a granted ability is paid by its recipient, even
// though the grantor supplies the printed ability and its cost.
fn granted_counter_payment(ability: &ActivatedAbility) -> Counters {
    match ability.cost.remove {
        Some((Some(kind), count)) => Counters::of(kind, u64::from(count)),
        _ => Counters::default(),
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Default)]
struct ScavengeChecks {
    by_source: std::collections::BTreeMap<(Card, u16, DamageFacts), bool>,
    exile_prohibited: Option<bool>,
    creatures: std::collections::BTreeMap<u8, legality_work::Rows<Target>>,
}

impl ScavengeChecks {
    // Standard scavenge has just two costs. Direct payment from untagged
    // mana and a legal exile need no projected mana abilities. Conversely,
    // an empty pool without producers cannot meet any nonzero total.
    fn ordinary_payment(&mut self, game: &Game, packet: &SpellView, index: u16) -> Option<bool> {
        let source = packet.source.or_rollback("scavenge source");
        if game.state.mana_lots.is_some()
            || source.facts.card.has_phyrexian_spell_cost()
            || source.card.activation_snow_cost(index) != 0
            || Game::activation_target_sensitive(source.card, index)
            || game.item_has_equipment_activation_target_discount(packet)
            || game.item_has_activation_subtype_target_tax(packet)
        {
            return None;
        }
        let actor = packet.controller;
        let pool = game.state.players[actor.index()].mana;
        if game
            .activation_mana_costs(actor, source.id, source.card, index, 0)
            .any(|cost| funding::payable(pool, cost.colored, u64::from(cost.generic)))
        {
            // A sacrifice for mana might remove a live prohibition. Leave
            // that case to the full search.
            let prohibited = *self
                .exile_prohibited
                .get_or_insert_with(|| game.graveyard_exiles_prohibited());
            return (!prohibited).then_some(true);
        }
        game.no_activation_mana(actor, source.object, source.card.activation(index))
            .then_some(false)
    }

    fn scavenge_target_available(&mut self, game: &Game, packet: &SpellView) -> bool {
        // One immutable visit has at most 32 color masks. Even a failed
        // search can reuse the creatures left after color protection. Read
        // each permanent separately, including otherwise identical grantors.
        let colors = CharacteristicWorld::colors(game, packet.target_source().card);
        let candidates = self.creatures.entry(colors).or_insert_with(|| {
            game.state
                .objects
                .battlefield()
                .filter_map(|(slot, object)| {
                    let id = slot as CardId;
                    (game.object_kinds(id, object) & crate::cards::CREATURE_KIND != 0
                        && game.keywords(id).protection_colors() & colors == 0)
                        .then_some(Target::Card(id))
                })
                .collect()
        });
        for slot in 0..candidates.len() {
            // A previous success is only a hint. Subtypes, mana value and
            // other source qualities must still pass the actual target rule.
            if game.visit_requested_item_targets(
                packet,
                TargetRule::CREATURE,
                Some(candidates[slot]),
                |_| true,
            ) {
                if slot != 0 {
                    candidates.swap(0, slot);
                }
                return true;
            }
        }
        false
    }

    fn scavenge_ready(&mut self, game: &Game, packet: &SpellView, index: u16) -> bool {
        let source = packet.source.or_rollback("scavenge source");
        let key = (source.card, index, source.facts);
        if let Some(&ready) = self.by_source.get(&key) {
            return ready;
        }
        let payment = self.ordinary_payment(game, packet, index);
        let ready = payment != Some(false)
            && self.scavenge_target_available(game, packet)
            && payment.unwrap_or_else(|| {
                game.initial_activation_packet_target_fundable(packet, &Counters::default())
            });
        self.by_source.insert(key, ready);
        ready
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) struct ControlledGrantors {
    scavenge: ScavengeChecks,
    providers: Vec<(usize, CardId)>,
    shared: Option<SharedGrantors>,
}

impl ControlledGrantors {
    pub(super) fn is_empty(&self) -> bool {
        self.providers.is_empty() && self.shared.is_none()
    }
}

/// A standalone printed grant can share its recipient checks unless a
/// particular provider's turn limit, exhaust state or mana route matters.
pub(super) fn shared_activation(definition: Card) -> Option<(ActivationRecipients, u16)> {
    let [group] = definition.static_ability_groups() else {
        return None;
    };
    let (recipients, ability) = match group.fragments {
        [
            StaticAbilityFragment::SubtypeActivation {
                subtype,
                controlled_only: true,
                creatures_only: true,
                condition: StatValue::Fixed(1),
                ability,
            },
        ] => (
            ActivationRecipients::ControlledCreatureSubtype(subtype),
            *ability,
        ),
        [StaticAbilityFragment::GraveyardCreatureScavenge(ability)] => {
            (ActivationRecipients::GraveyardCreature, *ability)
        }
        _ => return None,
    };
    let rules = definition.activation(ability);
    (rules.mana_production().is_none()
        && !rules.has_use_limit()
        && !boast::tracks_turn_limit(definition, ability, rules))
    .then_some((recipients, ability))
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
struct SharedGrantors {
    layers: std::rc::Rc<ability_evaluation::AbilityEvaluation>,
    ranks: legality_work::Rows<usize>,
    raw: bool,
    requested: Option<(ObjectRef, ObjectRef, usize)>,
}

impl SharedGrantors {
    fn new(
        game: &Game,
        actor: Player,
        providers: &mut Vec<(usize, CardId)>,
        proposed: Option<&Action>,
    ) -> Option<Self> {
        let share = |id: CardId| shared_activation(game.state.objects[id as usize].card).is_some();
        if !legality_work::rows(providers)
            .iter()
            .any(|&(_, id)| share(id))
        {
            return None;
        }
        let layers = ability_evaluation::evaluate_abilities(game);
        let shared = layers.result.shared_activations.as_ref()?;
        let mut ranks = legality_work::table(usize::MAX, game.state.objects.len());
        legality_work::charge(providers.len());
        providers.retain(|&(slot, id)| {
            if share(id) {
                ranks[id as usize] = slot;
                false
            } else {
                true
            }
        });
        // A raw proposal names one exact provider. Locate its layer position
        // directly, including when that incarnation has left or lost its grant.
        let requested = proposed.and_then(|action| {
            let (source, grantor, ability) = match *action {
                Action::AnnounceSubtypeGrant {
                    source,
                    grantor,
                    ability,
                }
                | Action::AnnounceGraveyardGrant {
                    source,
                    grantor,
                    ability,
                } => (source, grantor, ability),
                _ => return None,
            };
            let giver = game.state.objects.get(grantor.card as usize)?;
            let group = shared.groups[actor.index()].get(&(giver.card, ability))?;
            let slot = group.position(grantor)?;
            Some((source, grantor, slot))
        });
        Some(Self {
            layers,
            ranks: ranks.into(),
            raw: proposed.is_some(),
            requested,
        })
    }

    /// Other grant types keep their own layer rows. A point validation of
    /// one of those never needs to materialize every shared grant.
    fn ordinary_grant(
        &self,
        card: CardId,
        source: ObjectRef,
        definition: Card,
        index: u16,
    ) -> bool {
        self.layers.result.objects[card as usize]
            .grants
            .iter()
            .any(|grant| {
                grant.source == source
                    && grant.granting_card == definition
                    && grant.kind == ability_order::GrantedAbilityKind::ActivatedTemplate(index)
            })
    }

    /// The layer order determines which providers survive. Only payable
    /// instances enter the merge with the other static sources.
    fn visit(
        &self,
        game: &Game,
        card: CardId,
        actor: Player,
        sorcery: bool,
        scavenge: &mut ScavengeChecks,
    ) -> Vec<(usize, ObjectRef, u16)> {
        let mut ready = Vec::new();
        let recipient = &game.state.objects[card as usize];
        let source = game.object_ref(card);
        let eligible = match recipient.zone {
            Zone::Battlefield => recipient.controller == actor,
            Zone::Graveyard => recipient.owner == actor && sorcery,
            _ => false,
        };
        if !eligible || self.raw && self.requested.is_none_or(|(target, ..)| target != source) {
            return ready;
        }
        let shared = self
            .layers
            .result
            .shared_activations
            .as_ref()
            .or_rollback("shared activation grants");
        let groups = &shared.groups[actor.index()];
        legality_work::charge(groups.len());
        for (&(definition, index), group) in groups {
            let first = group.first_for(card);
            if group.rows.last().is_none_or(|&(slot, _)| slot < first)
                || self.requested.is_some_and(|(_, grantor, slot)| {
                    slot < first || game.state.objects[grantor.card as usize].card != definition
                })
            {
                continue;
            }
            let ability = definition.activation(index);
            if game.enchanted_activation_prohibited(actor, ability)
                || CharacteristicWorld::activation_prohibited(game, actor, card)
                || game.named_activation_prohibited(card)
                || CharacteristicWorld::attached_nonmana_activation_prohibited(game, card)
                || !game.controlled_grant_ready(
                    source,
                    actor,
                    sorcery,
                    (definition, index),
                    &game.activation_readiness(actor, ability),
                    scavenge,
                )
            {
                continue;
            }
            if let Some((_, grantor, _)) = self.requested {
                let rank = self.ranks[grantor.card as usize];
                if rank != usize::MAX {
                    ready.push((rank, grantor, index));
                }
            } else {
                for (_, grant) in group.surviving(first) {
                    let rank = self.ranks[grant.source.card as usize];
                    if rank != usize::MAX {
                        ready.push((rank, grant.source, index));
                    }
                }
            }
        }
        linear::order(&mut ready, |&(slot, ..)| slot as u128);
        ready
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn visit_source_grants(
        &self,
        card: CardId,
        actor: Player,
        sorcery: bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let object = &self.state.objects[card as usize];
        let controller = if object.zone == Zone::Battlefield {
            object.controller
        } else {
            object.owner
        };
        if controller != actor
            || !object.card.static_fragments().any(|fragment| {
                matches!(
                    fragment,
                    StaticAbilityFragment::SourceMaxSpeedActivation(_)
                        | StaticAbilityFragment::SourceConditionalActivation { .. }
                        | StaticAbilityFragment::SourceEntryModeActivation { .. }
                        | StaticAbilityFragment::SourceCelebrationCreatureForm { .. }
                )
            })
            || ability_world::CharacteristicWorld::activation_prohibited(self, actor, card)
            || self.nonmana_actions_prohibited()
            || self.named_activation_prohibited(card)
            || CharacteristicWorld::attached_nonmana_activation_prohibited(self, card)
        {
            return false;
        }
        let source = self.object_ref(card);
        for (index, ability) in object.card.activations().iter().enumerate() {
            let index = index as u16;
            // Indexed mana templates use the normal mana action path in both
            // priority and nested payments, preserving all their real costs.
            if ability.mana_production().is_some()
                || self.enchanted_activation_prohibited(actor, ability)
                || !CharacteristicWorld::source_activation_template_available(self, card, index)
            {
                continue;
            }
            let readiness = self.activation_readiness(actor, ability);
            if activations::pure_loyalty_placement_prohibited(self, actor, source, &readiness)
                || !self.activation_guard_available(ability.guard, card, actor)
                || !self.printed_turn_limit_available(actor, source, object.card, index, ability)
                || !Self::object_activation_available_with_kinds(
                    self,
                    card,
                    object,
                    self.counter_amounts(card),
                    self.current_kinds(card),
                    self.state.players[actor.index()].life,
                    &readiness,
                    usize::from(index),
                    actor,
                    self.loyalty_timing(card, ability, actor, sorcery),
                )
                || (!ability.declares_target_value_x()
                    && !self.targets_available(ability.targets, actor, source))
                || !self
                    .activation_mana_costs(actor, card, object.card, index, 0)
                    .any(|cost| {
                        self.initial_activation_target_fundable(
                            FundingGoal {
                                reserve: None,
                                actor,
                                required: cost.colored,
                                generic: cost.generic,
                                source: Some((
                                    source,
                                    index,
                                    Counters::default(),
                                    object.card,
                                    None,
                                    ActivationCostRoute::Printed,
                                )),
                            },
                            ability.targets,
                        )
                    })
            {
                continue;
            }
            if emit(Action::AnnounceSourceGrant {
                source,
                ability: index,
            }) {
                return true;
            }
        }
        false
    }

    pub(super) fn controlled_activation_grantors(
        &self,
        actor: Player,
        proposed: Option<&Action>,
    ) -> ControlledGrantors {
        let mut providers: Vec<_> = self
            .state
            .static_sources
            .iter()
            .copied()
            .filter(|&provider| {
                let giver = &self.state.objects[provider as usize];
                (giver.zone == Zone::Battlefield
                    || giver.zone == Zone::Command && giver.card.is_emblem())
                    && giver
                        .card
                        .static_fragments()
                        .any(|fragment| match fragment {
                            StaticAbilityFragment::OtherCreaturesFood(_) => true,
                            StaticAbilityFragment::SubtypeActivation {
                                controlled_only, ..
                            } => !controlled_only || giver.controller == actor,
                            StaticAbilityFragment::ControlledPlaneswalkerActivation(_)
                            | StaticAbilityFragment::ControlledArtifactFood(_)
                            | StaticAbilityFragment::ControlledArtifactActivation(_)
                            | StaticAbilityFragment::ControlledLandActivation(_)
                            | StaticAbilityFragment::GraveyardArtifactActivation(_)
                            | StaticAbilityFragment::GraveyardCreatureScavenge(_)
                            | StaticAbilityFragment::HandCreatureActivation(_)
                            | StaticAbilityFragment::ControlledCreatureActivation(_)
                            | StaticAbilityFragment::ControlledCreatureKeywordActivation {
                                ..
                            }
                            | StaticAbilityFragment::ControlledSubtypeActivation { .. }
                            | StaticAbilityFragment::ControlledNontokenCreatureActivation(_)
                            | StaticAbilityFragment::ControlledFaceDownCreatureActivation(_) => {
                                giver.controller == actor
                            }
                            _ => false,
                        })
            })
            .enumerate()
            .collect();
        let shared = SharedGrantors::new(self, actor, &mut providers, proposed);
        ControlledGrantors {
            providers,
            shared,
            scavenge: ScavengeChecks::default(),
        }
    }

    pub(super) fn visit_controlled_activation_grants(
        &self,
        card: CardId,
        actor: Player,
        sorcery: bool,
        grantors: &mut ControlledGrantors,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let source = self.object_ref(card);
        let zone = self.state.objects[card as usize].zone;
        let mut ready = grantors
            .shared
            .as_ref()
            .map(|shared| shared.visit(self, card, actor, sorcery, &mut grantors.scavenge))
            .unwrap_or_default()
            .into_iter()
            .peekable();
        let mut emit_before = |rank: usize, emit: &mut dyn FnMut(Action) -> bool| {
            while let Some((_, grantor, ability)) = ready.next_if(|&(slot, ..)| slot < rank) {
                legality_work::charge(1);
                let action = if zone == Zone::Graveyard {
                    Action::AnnounceGraveyardGrant {
                        source,
                        grantor,
                        ability,
                    }
                } else {
                    Action::AnnounceSubtypeGrant {
                        source,
                        grantor,
                        ability,
                    }
                };
                if emit(action) {
                    return true;
                }
            }
            false
        };
        if grantors.providers.is_empty() {
            return emit_before(usize::MAX, emit);
        }
        let kinds = self.current_kinds(card);
        let nontoken_creature = kinds & 1 != 0 && !self.state.objects[card as usize].is_token();
        let mut view = None;
        for &(rank, provider) in legality_work::rows(&grantors.providers) {
            if emit_before(rank, emit) {
                return true;
            }
            let giver = &self.state.objects[provider as usize];
            let grantor = self.object_ref(provider);
            let mut offered_boasts = Vec::new();
            for fragment in giver.card.static_fragments() {
                let required_zone = match fragment {
                    StaticAbilityFragment::GraveyardArtifactActivation(_)
                    | StaticAbilityFragment::GraveyardCreatureScavenge(_) => Zone::Graveyard,
                    StaticAbilityFragment::HandCreatureActivation(_) => Zone::Hand,
                    _ => Zone::Battlefield,
                };
                if zone != required_zone {
                    continue;
                }
                let (index, action) = match *fragment {
                    StaticAbilityFragment::HandCreatureActivation(index)
                        if giver.controller == actor
                            && nontoken_creature
                            && self.state.objects[card as usize].is_card() =>
                    {
                        (
                            index,
                            Action::AnnounceCreatureGrant {
                                source,
                                grantor,
                                ability: index,
                            },
                        )
                    }
                    StaticAbilityFragment::GraveyardArtifactActivation(index)
                    | StaticAbilityFragment::GraveyardCreatureScavenge(index)
                        if giver.controller == actor
                            && match fragment {
                                StaticAbilityFragment::GraveyardCreatureScavenge(_) => {
                                    nontoken_creature
                                }
                                _ => kinds & 16 != 0,
                            }
                            && self.state.objects[card as usize].is_card() =>
                    {
                        (
                            index,
                            Action::AnnounceGraveyardGrant {
                                source,
                                grantor,
                                ability: index,
                            },
                        )
                    }
                    StaticAbilityFragment::ControlledPlaneswalkerActivation(index)
                        if giver.controller == actor && kinds & 64 != 0 =>
                    {
                        (
                            index,
                            Action::AnnouncePlaneswalkerGrant {
                                source,
                                grantor,
                                ability: index,
                            },
                        )
                    }
                    StaticAbilityFragment::ControlledArtifactFood(index)
                    | StaticAbilityFragment::ControlledArtifactActivation(index)
                        if giver.controller == actor && kinds & 16 != 0 =>
                    {
                        (
                            index,
                            Action::AnnounceArtifactFood {
                                source,
                                grantor,
                                ability: index,
                            },
                        )
                    }
                    StaticAbilityFragment::ControlledLandActivation(index)
                        if giver.controller == actor && kinds & 2 != 0 =>
                    {
                        (
                            index,
                            Action::AnnounceLandGrant {
                                source,
                                grantor,
                                ability: index,
                            },
                        )
                    }
                    StaticAbilityFragment::OtherCreaturesFood(index)
                        if source != grantor && kinds & 1 != 0 =>
                    {
                        (
                            index,
                            Action::AnnounceArtifactFood {
                                source,
                                grantor,
                                ability: index,
                            },
                        )
                    }
                    StaticAbilityFragment::ControlledSubtypeActivation {
                        subtype,
                        ability: index,
                    }
                    | StaticAbilityFragment::SubtypeActivation {
                        subtype,
                        ability: index,
                        ..
                    } if giver.card.activation(index).mana_production().is_none()
                        && self.has_subtype(card, giver.text_changes.subtype(subtype))
                        && (giver.controller == actor
                            || matches!(
                                fragment,
                                StaticAbilityFragment::SubtypeActivation {
                                    controlled_only: false,
                                    ..
                                }
                            )) =>
                    {
                        (
                            index,
                            Action::AnnounceSubtypeGrant {
                                source,
                                grantor,
                                ability: index,
                            },
                        )
                    }
                    StaticAbilityFragment::ControlledCreatureActivation(index)
                    | StaticAbilityFragment::ControlledCreatureKeywordActivation {
                        ability: index,
                        ..
                    }
                    | StaticAbilityFragment::ControlledNontokenCreatureActivation(index)
                    | StaticAbilityFragment::ControlledFaceDownCreatureActivation(index)
                        if giver.controller == actor
                            && match fragment {
                                StaticAbilityFragment::ControlledFaceDownCreatureActivation(_) => {
                                    kinds & 1 != 0 && self.is_face_down(source)
                                }
                                StaticAbilityFragment::ControlledCreatureKeywordActivation {
                                    keyword,
                                    ..
                                } => kinds & 1 != 0 && self.keywords(card).contains(*keyword),
                                StaticAbilityFragment::ControlledCreatureActivation(_) => {
                                    kinds & 1 != 0
                                }
                                _ => nontoken_creature,
                            } =>
                    {
                        (
                            index,
                            Action::AnnounceCreatureGrant {
                                source,
                                grantor,
                                ability: index,
                            },
                        )
                    }
                    _ => continue,
                };
                let ability = giver.card.activation(index);
                if self.enchanted_activation_prohibited(actor, ability) {
                    continue;
                }
                if ability.guard == ActivationGuard::Boast
                    && legality_work::rows(&offered_boasts).contains(&index)
                {
                    continue;
                }
                if CharacteristicWorld::activation_prohibited(self, actor, card)
                    || self.named_activation_prohibited(card)
                    || (ability.mana_production().is_none()
                        && CharacteristicWorld::attached_nonmana_activation_prohibited(self, card))
                {
                    return false;
                }
                let Some(readiness) = self
                    .external_exhaust_readiness(source, grantor, giver.card, index, actor, ability)
                else {
                    continue;
                };
                let needs_visible_grant = zone != Zone::Battlefield
                    || matches!(
                        fragment,
                        StaticAbilityFragment::ControlledSubtypeActivation { .. }
                            | StaticAbilityFragment::SubtypeActivation { .. }
                    );
                let available = if let Some(shared) = &grantors.shared {
                    shared.ordinary_grant(card, grantor, giver.card, index)
                } else {
                    let recipient = view.get_or_insert_with(|| self.object_view(card));
                    (!needs_visible_grant || recipient.abilities.is_some())
                        && recipient.grant_available(grantor, giver.card, index, None)
                };
                if !available
                    || !self.granted_turn_limit_available(actor, source, grantor, giver.card, index)
                    || !self.controlled_grant_ready(
                        source,
                        actor,
                        sorcery,
                        (giver.card, index),
                        &readiness,
                        &mut grantors.scavenge,
                    )
                {
                    continue;
                }
                if ability.guard == ActivationGuard::Boast {
                    offered_boasts.push(index);
                }
                if emit(action) {
                    return true;
                }
            }
        }
        emit_before(usize::MAX, emit)
    }

    fn controlled_grant_ready(
        &self,
        source: ObjectRef,
        actor: Player,
        sorcery: bool,
        (definition, index): (Card, u16),
        readiness: &ActivatedAbility,
        scavenge: &mut ScavengeChecks,
    ) -> bool {
        let card = source.card;
        let ability = definition.activation(index);
        if activations::pure_loyalty_placement_prohibited(self, actor, source, readiness)
            || !self.activation_guard_available(ability.guard, card, actor)
            || !Self::object_activation_available_with_kinds(
                self,
                card,
                &self.state.objects[card as usize],
                self.counter_amounts(card),
                self.current_kinds(card),
                self.state.players[actor.index()].life,
                readiness,
                usize::from(index),
                actor,
                self.loyalty_timing(card, ability, actor, sorcery),
            )
        {
            return false;
        }
        if definition.grants_scavenge(index) {
            // Use the same packet as the announcement for Phyrexian life,
            // hybrid alternatives and the target's source-relative protection.
            let mut packet = self.activation_packet(actor, card, index);
            packet.set_source_definition(definition);
            if *ability == ActivatedAbility::GRANTED_SCAVENGE {
                return scavenge.scavenge_ready(self, &packet, index);
            }
            return self.item_targets_available(&packet, ability.targets)
                && self.initial_activation_packet_target_fundable(&packet, &Counters::default());
        }
        (ability.declares_target_value_x()
            || self.targets_available(ability.targets, actor, source))
            && self
                .activation_mana_costs(actor, card, definition, index, 0)
                .any(|cost| {
                    self.initial_activation_target_fundable(
                        FundingGoal {
                            reserve: None,
                            actor,
                            required: cost.colored,
                            generic: cost.generic,
                            source: Some((
                                source,
                                index,
                                granted_counter_payment(ability),
                                definition,
                                None,
                                ActivationCostRoute::Printed,
                            )),
                        },
                        ability.targets,
                    )
                })
    }

    pub(super) fn announce_controlled_activation_grant(
        &mut self,
        source: ObjectRef,
        grantor: ObjectRef,
        ability: u16,
    ) {
        let giver = self.state.objects[grantor.card as usize].card;
        let object = &self.state.objects[source.card as usize];
        let actor = if object.zone == Zone::Battlefield {
            object.controller
        } else {
            object.owner
        };
        let mut item = self.activation_item(actor, source.card, ability);
        self.bind_static_activation(&mut item, source, grantor, giver, ability);
        self.open_payment_announcement(
            item,
            granted_counter_payment(giver.activation(ability)),
            None,
        );
    }
    pub(super) fn evolve_source(
        &mut self,
        item: &SpellView,
        required: &'static str,
        types: &'static [&'static str],
        stats: Option<Stats>,
        keywords: Keywords,
        ability: Option<u16>,
    ) {
        let Some(source) = item.source else {
            return;
        };
        if !self.on_battlefield(source.id)
            || self.object_ref(source.id) != source.object
            || !self.has_subtype(source.id, required)
        {
            return;
        }
        self.set_creature_types(item, Subject::Source, types);
        if let Some(stats) = stats {
            self.set_base_stats(
                item,
                Subject::Source,
                Some(stats.power),
                Some(stats.toughness),
            );
            self.state
                .roles
                .as_mut()
                .or_rollback("active roles")
                .base_stats
                .last_mut()
                .or_rollback("base stats")
                .permanent = true;
        }
        if keywords != Keywords::NONE {
            self.grant_keyword_effects(&[source.id], source.object, keywords);
            self.state
                .roles
                .as_mut()
                .or_rollback("active roles")
                .keyword_effects
                .last_mut()
                .or_rollback("keyword effects")
                .expires_turn = None;
        }
        if let Some(ability) = ability {
            let timestamp = self.next_role_timestamp();
            self.state
                .temporary_abilities
                .get_or_insert_default()
                .push(TemporaryAbilityView {
                    recipient: source.object,
                    grantor: source.object,
                    granting_card: source.card,
                    ability,
                    grantor_controller: item.controller,
                    expires_turn: self.state.turn,
                    permanent: true,
                    encoded: false,
                    follow_entry: false,
                    timestamp,
                    origin: Some(timestamp),
                });
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn visit_attached_activations(
        &self,
        card: CardId,
        actor: Player,
        sorcery: bool,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let giver = &self.state.objects[card as usize];
        if giver.attached_to.is_none() {
            return false;
        }
        let granted = giver
            .card
            .activations()
            .iter()
            .enumerate()
            .filter(|(index, _)| giver.card.grants_activation(*index as u16))
            .map(|(index, _)| (giver.card, index as u16, None));
        let acquired = returned_auras::row(self, card)
            .filter(|row| matches!(row.spec, returned_auras::Spec::Land { .. }))
            .map(|row| {
                (
                    row.definition,
                    row.spec.activation(),
                    Some(row.effect_timestamp(self)),
                )
            });
        // A non-granting Aura cannot supply an activation. Check the templates
        // before testing its enchant restriction or reading the bearer’s view.
        let mut grants = granted.chain(acquired).peekable();
        if grants.peek().is_none() {
            return false;
        }
        let Some(recipient) = self.attachment_recipient(card) else {
            return false;
        };
        let grantor = self.object_ref(card);
        let source = self.object_view(recipient.card);
        for (definition, slot, acquired_at) in grants {
            let index = usize::from(slot);
            let ability = definition.activation(slot);
            if self.enchanted_activation_prohibited(actor, ability) {
                continue;
            }
            let Some(readiness) = self
                .external_exhaust_readiness(recipient, grantor, definition, slot, actor, ability)
            else {
                continue;
            };
            if ability_world::CharacteristicWorld::activation_prohibited(
                self,
                actor,
                recipient.card,
            ) || !source.grant_available(grantor, definition, slot, acquired_at)
                || !self.granted_turn_limit_available(actor, recipient, grantor, definition, slot)
                || (ability.mana_production().is_none()
                    && (self.nonmana_actions_prohibited()
                        || self.named_activation_prohibited(recipient.card)
                        || CharacteristicWorld::attached_nonmana_activation_prohibited(
                            self,
                            recipient.card,
                        )))
                || !self.activation_guard_available(ability.guard, recipient.card, actor)
                || !Self::object_activation_available_with_kinds(
                    self,
                    recipient.card,
                    &self.state.objects[recipient.card as usize],
                    self.counter_amounts(recipient.card),
                    self.current_kinds(recipient.card),
                    self.state.players[actor.index()].life,
                    &readiness,
                    index,
                    actor,
                    self.loyalty_timing(recipient.card, ability, actor, sorcery),
                )
            {
                continue;
            }
            let item = self.attached_activation_packet(
                actor,
                recipient,
                grantor,
                definition,
                slot,
                acquired_at,
            );
            if (ability.declares_target_value_x()
                || self.item_targets_available(&item, ability.targets))
                && self.initial_activation_packet_target_fundable(&item, &Counters::default())
                && emit(if acquired_at.is_some() {
                    Action::AnnounceReturnedAuraAbility { grantor }
                } else {
                    Action::AnnounceAttachedAbility {
                        grantor,
                        ability: slot,
                    }
                })
            {
                return true;
            }
        }
        false
    }
    pub(super) fn announce_returned_aura_ability(&mut self, grantor: ObjectRef) {
        let row = returned_auras::row(self, grantor.card).or_rollback("active returned Aura");
        self.announce_attached_template(
            grantor,
            row.definition,
            row.spec.activation(),
            Some(row.effect_timestamp(self)),
        );
    }
    pub(super) fn announce_attached_ability(&mut self, grantor: ObjectRef, ability: u16) {
        let definition = self.state.objects[grantor.card as usize].card;
        self.announce_attached_template(grantor, definition, ability, None);
    }
    fn announce_attached_template(
        &mut self,
        grantor: ObjectRef,
        definition: Card,
        ability: u16,
        acquired_at: Option<u64>,
    ) {
        let recipient = self
            .attachment_recipient(grantor.card)
            .or_rollback("attachment recipient");
        let actor = self.state.objects[recipient.card as usize].controller;
        let mut item = self.attached_activation_packet(
            actor,
            recipient,
            grantor,
            definition,
            ability,
            acquired_at,
        );
        if item
            .program()
            .is_some_and(|(_, program)| program.contains(&Instruction::SacrificeAttachmentGrantor))
        {
            item.set_event_object(EventObjectView {
                object: grantor,
                facts: EventObjectFacts::Controller(
                    self.state.objects[grantor.card as usize].controller,
                ),
                semantic_objects: None,
                conniver_creature: None,
                subtype_lki: None,
            });
        }
        item.id = self.next_stack_id();
        self.state.passes = 0;
        self.open_payment_announcement(item, Counters::default(), None);
    }
    fn attached_activation_packet(
        &self,
        actor: Player,
        recipient: ObjectRef,
        grantor: ObjectRef,
        definition: Card,
        ability: u16,
        acquired_at: Option<u64>,
    ) -> SpellView {
        let mut item = self.activation_packet(actor, recipient.card, ability);
        self.bind_static_activation(&mut item, recipient, grantor, definition, ability);
        if let Some(timestamp) = acquired_at {
            item.source
                .as_mut()
                .or_rollback("returned Aura activation")
                .text_changes = returned_auras::activation_words(self, grantor, timestamp);
            item.source_ability_origin = Some(timestamp);
            item.attachment_trigger
                .as_mut()
                .or_rollback("attachment trigger")
                .origin = Some(timestamp);
        }
        item
    }
    pub(super) fn attached_untap_triggers(&mut self, untapped: &[ObjectRef]) {
        let sources = self.state.attachment_sources.clone();
        for id in sources {
            if !self
                .attachment_recipient(id)
                .is_some_and(|r| untapped.contains(&r))
            {
                continue;
            }
            let source = self.object_view(id);
            for (index, ability) in source.trigger_templates() {
                if ability.condition.event() == TriggerCondition::AttachedBecomesUntapped
                    && let Some(recipient) = source.attached_to
                    && self.queue_trigger(&source, index)
                {
                    self.state.pending_trigger_mut().refer_objects([recipient]);
                }
            }
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn creature_counter_spec(amount: u16) -> AdditionalCost {
        AdditionalCost {
            kind: EffectChoiceKind::RemoveCreatureCounters(amount),
            filter: SacrificeFilter::CREATURE,
        }
    }
    pub(super) fn visit_distributed_counter_cost(
        &self,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let Some(a) = self.state.announcing.as_ref() else {
            return false;
        };
        let Some(spec) = a.counter_cost_spec() else {
            return false;
        };
        let requirement = match spec
            .kind
            .counter_requirement(a.item.source.map(|source| source.object))
        {
            Some(value) => value,
            None => return false,
        };
        let mut selected = a
            .creature_counter_cost
            .as_ref()
            .map_or_else(Vec::new, |v| v.as_ref().to_vec());
        for id in 0..self.state.objects.len() {
            let r = self.object_ref(id as CardId);
            if proposed.is_some_and(
                |a| !matches!(a, Action::ChooseCreatureCounterCost {object, ..} if *object==r),
            ) {
                continue;
            }
            if !additional_costs::counter_cost_bearer(self, a.item.controller, r, requirement) {
                continue;
            }
            for kind in CounterKind::ALL {
                if proposed.is_some_and(|a|!matches!(a, Action::ChooseCreatureCounterCost {counter, ..} if *counter==kind)) || requirement.kind.is_some_and(|expected| expected != kind)
                    || self.counter_count(r.card, kind) == 0
                {
                    continue;
                }
                selected.push((r, kind));
                let available = self.counter_cost_fundable(
                    self.funding_goal(a),
                    self.purpose_for_item(&a.item),
                    spec,
                    &selected,
                );
                selected.pop();
                if available
                    && emit(Action::ChooseCreatureCounterCost {
                        object: r,
                        counter: kind,
                    })
                {
                    return true;
                }
            }
        }
        false
    }
    pub(super) fn open_counter_cost_mana_if_needed(&mut self) {
        let Pending::AdditionalCost { player } = self.state.pending else {
            return;
        };
        let a = self.state.active_announcement();
        if a.cast_costs.is_some()
            || a.counter_cost_spec().is_none()
            || self.current_counter_cost_payable(a)
        {
            return;
        }
        self.open_counter_cost_mana(player);
    }
    pub(super) fn open_counter_cost_mana(&mut self, player: Player) {
        // Mana abilities may produce a missing counter or return its bearer.
        // Open a mana window before selecting the ordered counter payment.
        let a = self.state.active_announcement_mut();
        a.add_cast_cost_clause(CastCostClause::Mana);
        a.add_cast_cost_clause(CastCostClause::Additional);
        self.state.pending = Pending::PayCosts { player };
    }
    pub(super) fn choose_distributed_counter_cost(&mut self, object: ObjectRef, kind: CounterKind) {
        let a = self.state.active_announcement_mut();
        let requirement = a
            .counter_cost_spec()
            .or_rollback("counter cost spec")
            .kind
            .counter_requirement(a.item.source.map(|source| source.object))
            .or_rollback("choose distributed counter cost");
        let selected = a.creature_counter_cost.get_or_insert_with(Box::default);
        selected.push((object, kind));
        if selected.len() == requirement.amount as usize {
            a.additional = Some(object);
            self.state.pending = Pending::PayCosts {
                player: a.item.controller,
            };
            self.resume_cast_cost_selection();
        } else {
            self.open_counter_cost_mana_if_needed();
        }
    }
    pub(super) fn controlled_combat_damage_triggers(&mut self, events: &[DamageEvent]) {
        let condition = TriggerCondition::ControlledCreatureCombatDamageOwnTurn;
        let ids: Vec<_> = self
            .state
            .damage_sources
            .iter()
            .copied()
            .filter(|&id| {
                self.state.objects[id as usize].controller == self.state.active
                    && self.has_trigger(id, |ability| ability.condition.event() == condition)
            })
            .collect();
        if ids.is_empty() {
            return;
        }
        let mut amounts = std::collections::BTreeMap::<ObjectRef, u128>::new();
        for event in events {
            if event.combat
                && event.amount > 0
                && event.source.controller == self.state.active
                && event.source.facts.is_creature()
                && event.source.facts.battlefield
            {
                let n = amounts.entry(event.source.reference).or_default();
                *n = n
                    .checked_add(event.amount as u128)
                    .capacity("damage amount exhausted");
            }
        }
        if amounts.is_empty() {
            return;
        }
        let sources = {
            let world = self.characteristic_query().with_contributor_index();
            ids.into_iter()
                .map(|id| world.object_view(id))
                .collect::<Vec<_>>()
        };
        for source in sources {
            for (index, ability) in source.trigger_templates() {
                if ability.condition.event() != condition {
                    continue;
                }
                for (&dealer, &amount) in &amounts {
                    if self.queue_trigger(&source, index) {
                        self.state.pending_trigger_mut().creature_combat_event =
                            Some(Box::new(CreatureCombatEventView { dealer, amount }));
                    }
                }
            }
        }
    }
}

// Grant provenance binds printed costs to the same permanent that gave the
// ability (CR 201.5a), even after an intervening mana ability ends the grant.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellView {
    fn attached_activation_grant(&self) -> Option<(&AttachmentTriggerView, u16)> {
        let StackKind::ActivatedAbility { ability } = self.kind else {
            return None;
        };
        let grant = self.attachment_trigger.as_deref()?;
        (grant.granted && grant.grantor != self.source?.object).then_some((grant, ability))
    }

    pub(super) fn attached_activation_tap_cost(&self) -> Option<ObjectRef> {
        let (grant, ability) = self.attached_activation_grant()?;
        grant
            .granting_card
            .attached_activation_taps(ability)
            .then_some(grant.grantor)
    }

    pub(super) fn attached_activation_exile_cost(&self) -> Option<ObjectRef> {
        let (grant, ability) = self.attached_activation_grant()?;
        grant
            .granting_card
            .attached_activation_exiles(ability)
            .then_some(grant.grantor)
    }

    pub(super) fn attached_activation_sacrifice_cost(&self) -> Option<ObjectRef> {
        let (grant, ability) = self.attached_activation_grant()?;
        grant
            .granting_card
            .attached_activation_sacrifices(ability)
            .then_some(grant.grantor)
    }

    pub(super) fn attached_activation_unattach_cost(&self) -> Option<ObjectRef> {
        let (grant, ability) = self.attached_activation_grant()?;
        grant
            .granting_card
            .attached_activation_unattaches(ability)
            .then_some(grant.grantor)
    }
    pub(super) fn attached_activation_reserve(&self) -> Option<(ObjectRef, AdditionalCost)> {
        let (grantor, kind) = if let Some(grantor) = self.attached_activation_tap_cost() {
            (grantor, EffectChoiceKind::TapPermanents(1))
        } else if let Some(grantor) = self.attached_activation_sacrifice_cost() {
            (grantor, EffectChoiceKind::Sacrifice)
        } else if let Some(grantor) = self.attached_activation_unattach_cost() {
            (grantor, EffectChoiceKind::UnattachGrantingEquipment)
        } else {
            (
                self.attached_activation_exile_cost()?,
                EffectChoiceKind::ExileGrantingAttachment,
            )
        };
        Some((
            grantor,
            AdditionalCost {
                kind,
                filter: SacrificeFilter {
                    other: true,
                    ..SacrificeFilter::ANY
                },
            },
        ))
    }
}
