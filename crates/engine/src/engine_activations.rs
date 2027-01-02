//! Zone-qualified activations: legality, captured source context, and committed costs.
use super::*;
use crate::cards::ActivationManaCondition;

pub(super) fn tap_before_single_counter_cost(ability: &ActivatedAbility) -> bool {
    ability.cost.tap
        && ability.cost.additional.is_some_and(|cost| {
            matches!(
                cost.kind,
                EffectChoiceKind::RemoveOnePermanentCounter { .. }
            )
        })
        && ability.mana_production().is_none()
}

/// Frozen mana characteristics for programs that inspect their activation payment.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct ActivationManaPayment {
    colors: u8,
    pub(super) treasure_units: u64,
}

impl ActivationManaPayment {
    fn new(payment: Mana, treasure_units: u64) -> Self {
        let colors = payment[..5]
            .iter()
            .enumerate()
            .fold(0, |mask, (color, &amount)| {
                mask | (u8::from(amount != 0) << color)
            });
        Self {
            colors,
            treasure_units,
        }
    }

    pub(super) fn satisfies(self, condition: ActivationManaCondition) -> bool {
        match condition {
            ActivationManaCondition::Treasure => self.treasure_units != 0,
            ActivationManaCondition::Colors(count) => count.matches(self.colors),
        }
    }
}

/// The first unpaid phase after an activation cost replacement batch.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ActivationPaymentPhase {
    AfterLoyalty,
    AfterSourceCounter,
    SourcePaid,
}

/// Caller-specific work that must happen only after every activation cost.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ActivationPaymentCompletion {
    Announcement,
    DirectStack,
    DirectMana {
        actor: Player,
        card: CardId,
        production: Mana,
        quality: Option<mana_lots::Quality>,
    },
    AlreadyOnStack,
    Crew(CrewContext, Option<ObjectRef>),
    Saddle(legality_work::Rows<ObjectRef>),
}

/// Owned only while a counter-placement cost is waiting on replacements.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ActivationPayment {
    pub item: SpellView,
    pub ability: u16,
    pub definition: ActivatedAbility,
    pub phase: ActivationPaymentPhase,
    pub completion: ActivationPaymentCompletion,
}

/// A pure loyalty activation has no mana-payment window in which to remove a
/// counter prohibition. Composite costs need their funding world evaluated at
/// the eventual payment point instead of applying this early restriction.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn pure_loyalty_placement_prohibited<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    actor: Player,
    source: ObjectRef,
    ability: &ActivatedAbility,
) -> bool {
    !ability.cost.mana_component
        && simple_loyalty_placement_prohibited(world, source, ability)
        && world.activation_generic_increase_for(actor, source.card, false, true) == 0
}

/// At payment time use the live prohibition regardless of whether the mana
/// cost was printed or added. A tax provider can have left during payment.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn mana_loyalty_placement_prohibited<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
    ability: &ActivatedAbility,
) -> bool {
    simple_loyalty_placement_prohibited(world, source, ability)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn printed_counter_placement_prohibited<
    W: ability_world::CharacteristicWorld + ?Sized,
>(
    world: &W,
    source: ObjectRef,
    definition: Card,
    ability: u16,
) -> bool {
    definition
        .activation_put_counter(ability)
        .is_some_and(|(kind, amount)| {
            amount != 0 && replacements::counter_kind_prohibited(world, source, kind)
        })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
fn simple_loyalty_placement_prohibited<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
    ability: &ActivatedAbility,
) -> bool {
    ability.cost.loyalty.is_some_and(|change| change > 0)
        && ability.cost.additional.is_none()
        && !ability.cost.tap
        && !ability.cost.sacrifice
        && !ability.cost.exile_self
        && !ability.puts_source_on_library_bottom()
        && !ability.cost.discard
        && ability.cost.life == 0
        && ability.cost.remove.is_none()
        && ability.all_source_counter_cost().is_none()
        && replacements::counter_kind_prohibited(world, source, CounterKind::Loyalty)
}

/// A player-counter cost belongs to the actor, even for an acquired activation.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn player_counter_cost_available<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    actor: Player,
    ability: &ActivatedAbility,
) -> bool {
    // Counter-funded mana remains a manual activation outside automatic payment.
    ability
        .player_counter_cost()
        .is_none_or(|cost| world.game().state.players[actor.index()].can_pay_counter_cost(cost))
}

/// Starting restriction reads the same object overlay in actual and funding worlds.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn graveyard_cards_at_least<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    actor: Player,
    kind: u16,
    minimum: u16,
) -> bool {
    graveyard_count_at_least(world, actor, kind, u64::from(minimum))
}

/// Stack spells can have X values larger than a printed threshold.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn graveyard_count_at_least<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    actor: Player,
    kind: u16,
    minimum: u64,
) -> bool {
    let Ok(minimum) = usize::try_from(minimum) else {
        return false;
    };
    world
        .game()
        .state
        .objects
        .iter()
        .enumerate()
        .filter(|(id, _)| {
            let id = *id as CardId;
            let object = world.object(id);
            object.zone == Zone::Graveyard
                && object.owner == actor
                && object.is_card()
                && (kind == 0 || world.kinds(id) & kind != 0)
        })
        .take(minimum)
        .count()
        >= minimum
}
/// Starting guard: a payment may later remove the witness without invalidating activation.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn controls_tough_creature<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    actor: Player,
    minimum: u16,
) -> bool {
    let query = characteristic_query::CharacteristicQuery::in_world(world);
    (0..world.game().state.objects.len()).any(|id| {
        let id = id as CardId;
        let object = world.object(id);
        object.zone == Zone::Battlefield
            && object.controller == actor
            && world.kinds(id) & 1 != 0
            && query.stats(id).toughness >= i128::from(minimum)
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    /// Retain the exact ability and caller while replacement choices are made.
    pub(super) fn suspend_activation_payment(
        &mut self,
        item: SpellView,
        phase: ActivationPaymentPhase,
        route: ActivationCostRoute,
        completion: ActivationPaymentCompletion,
    ) {
        let StackKind::ActivatedAbility { ability } = item.kind else {
            unreachable!("only activations pay activation costs")
        };
        let source = item
            .source
            .or_rollback("activated ability has an object source");
        let mut definition = *source.card.activation(ability);
        if route.replaces_printed_cost() {
            assert!(definition.is_equip());
            definition.cost = ActivationCost::ZERO;
        }
        assert!(self.state.activation_payment.is_none());
        self.state.activation_payment = Some(Box::new(ActivationPayment {
            item,
            ability,
            definition,
            phase,
            completion,
        }));
    }

    /// Resume after a replacement batch has completely drained. Returns true
    /// when the next cost staged another replacement batch.
    pub(super) fn resume_activation_payment(&mut self) -> bool {
        let Some(mut payment) = self.state.activation_payment.take() else {
            return false;
        };
        if let Some(phase) = self.resume_activation_costs(
            &mut payment.item,
            payment.ability,
            &payment.definition,
            payment.phase,
        ) {
            payment.phase = phase;
            self.state.activation_payment = Some(payment);
            return true;
        }
        match payment.completion {
            ActivationPaymentCompletion::Announcement => {
                self.resume_activation_announcement(payment.item);
            }
            ActivationPaymentCompletion::DirectStack => {
                self.finish_direct_activation_on_stack(payment.item);
                self.state.passes = 0;
            }
            ActivationPaymentCompletion::DirectMana {
                actor,
                card,
                production,
                quality,
            } => {
                self.add_mana_tap_event(
                    actor,
                    payment
                        .item
                        .source
                        .or_rollback("mana ability source")
                        .object,
                    payment.item.tap_mana_bonus(self),
                    production,
                    quality,
                );
                self.committed_mana_followups(&payment.item);
                self.reopen_evidence_after_mana_sacrifice(card);
            }
            ActivationPaymentCompletion::AlreadyOnStack => {
                self.finish_direct_activation_on_stack(payment.item);
            }
            ActivationPaymentCompletion::Crew(context, loyalty) => {
                self.finish_paid_crew(payment.item, context, loyalty);
            }
            ActivationPaymentCompletion::Saddle(selected) => {
                self.finish_paid_saddle(payment.item, selected.into());
            }
        }
        self.state.replacements.is_some()
    }
    #[cfg(feature = "test-support")]
    pub(super) fn activation_generic_discount(
        &self,
        source: CardId,
        definition: Card,
        ability: u16,
    ) -> power_up::ActivationDiscounts {
        ability_world::CharacteristicWorld::activation_generic_discount(
            self, source, definition, ability,
        )
    }

    pub(super) fn activation_generic_discount_for_actor(
        &self,
        actor: Player,
        source: CardId,
        definition: Card,
        ability: u16,
    ) -> power_up::ActivationDiscounts {
        ability_world::CharacteristicWorld::activation_generic_discount_for_actor(
            self, actor, source, definition, ability,
        )
    }
    pub(super) fn item_activation_discount(
        &self,
        item: &SpellView,
    ) -> power_up::ActivationDiscounts {
        match (item.kind, item.source) {
            (StackKind::ActivatedAbility { ability }, Some(source)) => self
                .activation_generic_discount_for_actor(
                    item.controller,
                    source.id,
                    source.card,
                    ability,
                ),
            _ => power_up::ActivationDiscounts::default(),
        }
    }
    pub(super) fn spend_mana(&mut self, actor: Player, payment: Mana) {
        self.spend_mana_for(actor, payment, mana_lots::Purpose::Other);
    }
    /// Payment origins have no independent effects in the admitted subset.
    /// Spend red that expires sooner first, retaining the longer-lived subset.
    pub(super) fn spend_ordinary_mana(&mut self, actor: Player, payment: Mana) {
        let player = &mut self.state.players[actor.index()];
        let ordinary_red = player.mana[3] - player.combat_red_mana;
        let retained_paid = payment[3].saturating_sub(ordinary_red);
        player.combat_red_mana -= retained_paid;
        for (pool, paid) in player.mana.iter_mut().zip(payment) {
            *pool -= paid;
        }
    }

    pub(super) fn add_combat_red(&mut self, actor: Player, amount: u128) {
        let amount = u32::try_from(amount).capacity("combat mana representation exhausted");
        let player = &mut self.state.players[actor.index()];
        let red = player.mana[3]
            .checked_add(amount)
            .capacity("mana representation exhausted");
        let retained = player
            .combat_red_mana
            .checked_add(amount)
            .capacity("combat mana representation exhausted");
        player.mana[3] = red;
        player.combat_red_mana = retained;
    }

    pub(super) fn add_mana(&mut self, player: Player, production: Mana) {
        for (pool, amount) in self.state.players[player.index()]
            .mana
            .iter_mut()
            .zip(production)
        {
            *pool = pool
                .checked_add(amount)
                .capacity("mana representation exhausted");
        }
    }

    pub(super) fn activation_guard_available(
        &self,
        guard: ActivationGuard,
        source: CardId,
        actor: Player,
    ) -> bool {
        guard == ActivationGuard::Always
            || self.activation_guard_in_text(
                guard,
                source,
                actor,
                self.state.objects[source as usize].text_changes,
            )
    }

    pub(super) fn activation_guard_in_text(
        &self,
        mut guard: ActivationGuard,
        source: CardId,
        actor: Player,
        words: TextChanges,
    ) -> bool {
        while let ActivationGuard::OncePerIncarnation(inner) = guard {
            guard = *inner;
        }
        match guard {
            ActivationGuard::OncePerIncarnation(_) => unreachable!(),
            ActivationGuard::AttachedToCreature => equipment::attached_to_creature(self, source),
            ActivationGuard::SourceLacksKeyword(keyword) => {
                !self.keywords(source).contains(keyword)
            }
            ActivationGuard::SourceHasColor(color) => {
                ability_world::CharacteristicWorld::colors(self, source)
                    & (1 << words.color(color).index())
                    != 0
            }
            ActivationGuard::SourcePowerAtLeast(minimum) => {
                self.stats(source).power >= i128::from(minimum)
            }
            ActivationGuard::SourceCounterAtLeast { kind, minimum } => {
                self.counter_count(source, kind) >= minimum
            }
            ActivationGuard::SourceCounterExactly { kind, amount } => {
                self.counter_count(source, kind) == amount
            }
            ActivationGuard::ClassLevelExactly(level) => {
                self.state.objects[source as usize].class_level == level
            }
            ActivationGuard::ScriedOrSurveilledThisTurn => {
                self.state.players[actor.index()].scried_or_surveilled_this_turn
            }
            ActivationGuard::ControlledNonSkeletonCreatureDiedThisTurn => {
                self.zone_change_turn_history()
                    .controlled_non_skeleton_creature_died[actor.index()]
            }
            ActivationGuard::OpponentNoncombatDamageThisTurn => {
                self.damage_turn_facts(actor.other()).received_noncombat
            }
            ActivationGuard::OpponentWasDealtLegendaryCombatDamageThisTurn => {
                self.player_was_dealt_legendary_combat_damage(actor.other())
            }
            ActivationGuard::SourceSolved => self.case_solved(self.object_ref(source)),
            ActivationGuard::RevealChosenSecretCreatureType => {
                let object = self.object_ref(source);
                self.secret_creature_type(
                    object,
                    self.state.objects[source as usize].card,
                    actor,
                    self.copy_ability_origin(object),
                )
                .is_some()
            }
            ActivationGuard::Never => false,
            ActivationGuard::Always => true,
            ActivationGuard::SourceCurrentlyAttacking => {
                ability_world::CharacteristicWorld::attacking(self, source)
            }
            ActivationGuard::SourceAttackedThisTurn | ActivationGuard::Boast => {
                ability_evaluation::attacked(self, self.object_ref(source))
            }
            ActivationGuard::ControlCreatureToughnessAtLeast(minimum) => {
                activations::controls_tough_creature(self, actor, minimum)
            }
            ActivationGuard::StatAtLeast { value, minimum } => {
                self.stat_value(value, self.object_ref(source), actor) >= i128::from(minimum)
            }
            ActivationGuard::SourceEnteredOrControlsBasicLand => {
                self.entered_this_turn(self.object_ref(source))
                    || ability_world::CharacteristicWorld::controls_basic_land(self, actor)
            }
            guard @ ActivationGuard::HandSizeEither(..) => {
                guard.allows_hand_size(self.hand_count(actor))
            }
            ActivationGuard::OwnTurn => self.state.active == actor,
            ActivationGuard::OwnUpkeep => {
                self.state.active == actor && self.state.step == Step::Upkeep
            }
            ActivationGuard::EndCombat => self.state.step == Step::EndCombat,
            ActivationGuard::OwnTurnAfterOpponentLifeLoss => {
                self.state.active == actor
                    && self.state.players[actor.other().index()].life_lost_this_turn > 0
            }
            ActivationGuard::OwnTurnAfterGraveyardDeparture => {
                self.state.active == actor
                    && ability_world::CharacteristicWorld::card_left_graveyard(self, actor)
            }
            ActivationGuard::ControlledPlaneswalkerSubtypeLoyaltyAtLeast { subtype, minimum } => {
                let world = self.characteristic_query();
                self.state
                    .objects
                    .iter()
                    .enumerate()
                    .filter(|(id, object)| {
                        object.zone == Zone::Battlefield
                            && object.controller == actor
                            && ability_world::CharacteristicWorld::kinds(&world, *id as CardId) & 64
                                != 0
                            && ability_world::CharacteristicWorld::subtypes(&world, *id as CardId)
                                .has(object.card, subtype)
                    })
                    .fold(0u64, |sum, (id, _)| {
                        sum.saturating_add(ability_world::CharacteristicWorld::counter_count(
                            &world,
                            id as CardId,
                            CounterKind::Loyalty,
                        ))
                    })
                    >= minimum
            }
            ActivationGuard::ControlColorsAtLeast(minimum) => {
                ability_world::controlled_colors(self, actor).count_ones() >= u32::from(minimum)
            }
            ActivationGuard::GraveyardSubtype(subtype) => {
                ability_world::graveyard_subtype(self, actor, subtype)
            }
            ActivationGuard::SubtypeEnteredUnderYourControl(types) => {
                self.subtype_entered_under_control(actor, types)
            }
            ActivationGuard::ControlSubtypeAny(types) => {
                ability_evaluation::controls_subtype_in_text(self, actor, types, words)
            }
        }
    }
    /// Loyalty timing permission follows current controller, type, and subtype.
    pub(super) fn loyalty_timing(
        &self,
        card: CardId,
        ability: &ActivatedAbility,
        actor: Player,
        sorcery: bool,
    ) -> bool {
        if sorcery {
            return true;
        }
        if ability.cost.loyalty.is_none() || self.state.objects[card as usize].controller != actor {
            return false;
        }
        (self.state.players[actor.index()].jace_loyalty_anytime
            && self.current_kinds(card) & 64 != 0
            && self.has_subtype(card, "Jace"))
            || self.active_rule_fragment(card, |fragment| match fragment {
                crate::cards::StaticAbilityFragment::SourceLoyaltyAtInstantSpeed => true,
                crate::cards::StaticAbilityFragment::SourceEntryTurnLoyaltyAtInstantSpeed => {
                    self.entered_this_turn(self.object_ref(card))
                }
                _ => false,
            })
    }

    pub(super) fn enchanted_activation_prohibited(
        &self,
        actor: Player,
        ability: &ActivatedAbility,
    ) -> bool {
        ability.cost.loyalty.is_none()
            && ability.mana_production().is_none()
            && ability_evaluation::enchanted_nonmana_nonloyalty_prohibited(self, actor)
    }

    pub(super) fn activation_cost_available(
        &self,
        card: CardId,
        ability: &ActivatedAbility,
        index: usize,
        actor: Player,
        sorcery: bool,
    ) -> bool {
        let object = &self.state.objects[card as usize];
        if object.zone != ability.source_zone()
            || (!sorcery && ability.sorcery && ability.cost.loyalty.is_none())
        {
            return false;
        }
        // A waived activation cost can remove the printed tap requirement.
        let readiness = self.activation_readiness(actor, ability);
        if (object.tapped && readiness.cost.tap)
            || self.enchanted_activation_prohibited(actor, ability)
        {
            return false;
        }
        if ability.mana_production().is_some() {
            let additional_life =
                ability_world::CharacteristicWorld::mana_activation_life_increase(self, card);
            if additional_life != 0
                && i128::from(ability.cost.life) + i128::from(additional_life)
                    > self.state.players[actor.index()].life
            {
                return false;
            }
        }
        !pure_loyalty_placement_prohibited(self, actor, self.object_ref(card), &readiness)
            && !ability_world::CharacteristicWorld::activation_prohibited(self, actor, card)
            && (!ability.puts_source_on_library_bottom()
                || !ability_world::CharacteristicWorld::zone_move_prevented(
                    self,
                    self.object_ref(card),
                    Zone::Library,
                ))
            && if self.state.objects[card as usize]
                .card
                .grants_activation(index as u16)
            {
                ability_world::CharacteristicWorld::source_activation_template_available(
                    self,
                    card,
                    index as u16,
                )
            } else if ability.mana_production().is_some() {
                ability_world::CharacteristicWorld::printed_mana_abilities_available(self, card)
            } else {
                self.printed_abilities_available(card)
            }
            && (ability.mana_production().is_some()
                || (!self.nonmana_actions_prohibited()
                    && !self.named_activation_prohibited(card)
                    && !ability_world::CharacteristicWorld::attached_nonmana_activation_prohibited(
                        self, card,
                    )))
            && self.activation_guard_available(ability.guard, card, actor)
            && self.printed_turn_limit_available(
                actor,
                self.object_ref(card),
                self.state.objects[card as usize].card,
                index as u16,
                ability,
            )
            && self.power_up_available(
                self.object_ref(card),
                self.state.objects[card as usize].card,
                index as u16,
                None,
            )
            && Self::object_activation_available_with_kinds(
                self,
                card,
                &self.state.objects[card as usize],
                self.counter_amounts(card),
                self.current_kinds(card),
                self.state.players[actor.index()].life,
                &readiness,
                index,
                actor,
                self.loyalty_timing(card, ability, actor, sorcery),
            )
    }

    // Shared real/virtual readiness query: no allocation or speculative state clone.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn object_activation_available_with_kinds<
        W: ability_world::CharacteristicWorld + ?Sized,
    >(
        world: &W,
        card: CardId,
        object: &Object,
        counters: CounterAmounts<'_>,
        kinds: u16,
        life: i128,
        ability: &ActivatedAbility,
        index: usize,
        actor: Player,
        sorcery: bool,
    ) -> bool {
        let activator = match ability.origin {
            ActivationOrigin::BattlefieldAnyPlayer => actor,
            ActivationOrigin::OpponentBattlefieldAsSorcery => object.controller.other(),
            ActivationOrigin::Battlefield
            | ActivationOrigin::BattlefieldBottomLibrary
            | ActivationOrigin::Emblem => object.controller,
            ActivationOrigin::Hand
            | ActivationOrigin::Exile
            | ActivationOrigin::Graveyard
            | ActivationOrigin::GraveyardBottomLibrary => object.owner,
        };
        if object.zone != ability.source_zone()
            || (object.zone == Zone::Exile
                && !world
                    .game()
                    .is_exact_face_up_exile_card(world.reference(card)))
            || (object.zone == Zone::Command && !object.card.is_emblem())
            || activator != actor
            || ((ability.sorcery
                || ability.origin == ActivationOrigin::OpponentBattlefieldAsSorcery)
                && !sorcery)
            || (ability.cost.sacrifice
                && object.zone == Zone::Battlefield
                && object.controller != actor)
            || (ability.has_use_limit() && object.used_abilities & (1u64 << index) != 0)
            || (ability.cost.life != 0 && i128::from(ability.cost.life) > life)
            || !player_counter_cost_available(world, actor, ability)
        {
            return false;
        }
        if ability.cost.tap
            && (object.tapped
                || (kinds & 1 != 0
                    && object.summoning_sick
                    && !world.activation_keywords(card).contains(Keywords::HASTE)))
        {
            return false;
        }
        if let Some(change) = ability.cost.loyalty
            && (!sorcery
                || (kinds & 64 != 0
                    && (world.game().state.players[actor.index()].planeswalker_loyalty_prohibited
                        || ability_evaluation::planeswalker_loyalty_blocked(world)))
                || !world.source_loyalty_usage(card, kinds).can_activate(
                    world.game(),
                    world.reference(card),
                    actor,
                    if object.zone == Zone::Battlefield
                        && object.controller == actor
                        && kinds & crate::cards::PLANESWALKER_KIND != 0
                    {
                        world
                            .game()
                            .player_cast_grants_view(actor.index())
                            .map_or(0, |grants| grants.additional_planeswalker_loyalty_uses)
                    } else {
                        0
                    },
                )
                || (change < 0 && object.counters.loyalty < u64::from(change.unsigned_abs())))
        {
            return false;
        }
        if let Some((kind, amount)) = ability.cost.remove {
            let loyalty_reserve = ability
                .cost
                .loyalty
                .filter(|change| *change < 0)
                .map_or(0, |change| u64::from(change.unsigned_abs()));
            let count = counters.available(kind).saturating_sub(
                if kind.is_none() || kind == Some(CounterKind::Loyalty) {
                    u128::from(loyalty_reserve)
                } else {
                    0
                },
            );
            if count < u128::from(amount) {
                return false;
            }
        }
        true
    }

    pub(super) fn visit_intrinsic_mana(
        &self,
        card: CardId,
        actor: Player,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        use ability_world::CharacteristicWorld;
        let Some(color) = self.intrinsic_mana_color(card) else {
            return false;
        };
        let ability = Card::intrinsic_mana_activation_index(color);
        if !self.activation_cost_available(
            card,
            self.state.objects[card as usize].card.activation(ability),
            usize::from(ability),
            actor,
            false,
        ) {
            return false;
        }
        if self.named_activation_generic_increase(card) == 0
            && self.mana_activation_life_increase(card) == 0
        {
            return emit(Action::TapMana { card });
        }
        let mut production = [0; 6];
        production[color] = 1;
        let packet = self.activation_packet(actor, card, ability);
        self.mana_packet_fundable(&packet, Counters::default(), production)
            && emit(Action::AnnounceMana {
                card,
                ability,
                counter_payment: Counters::default(),
                production,
            })
    }
    pub(super) fn granted_mana_packet(
        &self,
        actor: Player,
        card: CardId,
        grantor: ObjectRef,
        production: Mana,
    ) -> Option<SpellView> {
        let grant = ability_world::CharacteristicWorld::granted_mana(self, card)
            .into_iter()
            .find(|g| {
                g.source == grantor && g.production.accepts_at_start(self, card, production)
            })?;
        let ability = if grant.sacrifice {
            Card::GRANTED_SACRIFICE_MANA
        } else {
            Card::GRANTED_TAP_MANA
        };
        let mut item = self.activation_packet(actor, card, ability);
        item.attachment_trigger = Some(Box::new(AttachmentTriggerView {
            grantor,
            granting_card: self.state.objects[grantor.card as usize].card,
            recipient: self.object_ref(card),
            defender: None,
            static_origin: None,
            granted: true,
            origin: self.copy_ability_origin(grantor),
        }));
        Some(item)
    }
    pub(super) fn granted_mana_template_packet(
        &self,
        actor: Player,
        source: ObjectRef,
        grantor: ObjectRef,
        ability: u16,
    ) -> SpellView {
        let giver = self.state.objects[grantor.card as usize].card;
        let origin = self.copied_grant_origin(grantor);
        let mut item = self.activation_packet(actor, source.card, ability);
        item.set_source_definition(giver);
        item.source
            .as_mut()
            .or_rollback("mana template source")
            .text_changes = self.text_at(grantor);
        item.source_ability_origin = origin;
        item.attachment_trigger = Some(Box::new(AttachmentTriggerView {
            grantor,
            granting_card: giver,
            recipient: source,
            defender: None,
            static_origin: None,
            granted: true,
            origin,
        }));
        item
    }
    pub(super) fn visit_granted_mana(
        &self,
        card: CardId,
        actor: Player,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let object = &self.state.objects[card as usize];
        if ability_world::CharacteristicWorld::activation_prohibited(self, actor, card)
            || object.zone != Zone::Battlefield
            || object.controller != actor
        {
            return false;
        }
        let can_tap = !object.tapped
            && !(self.is_creature(card)
                && object.summoning_sick
                && !ability_world::CharacteristicWorld::activation_keywords(self, card)
                    .contains(Keywords::HASTE));
        if can_tap {
            for grant in ability_world::CharacteristicWorld::granted_mana(self, card) {
                let requires_payment =
                    ability_world::CharacteristicWorld::named_activation_generic_increase(
                        self, card,
                    ) != 0
                        || ability_world::CharacteristicWorld::mana_activation_life_increase(
                            self, card,
                        ) != 0;
                if grant.production.visit_at_start_with_fixed_choice(
                    self,
                    card,
                    object.text_changes,
                    grant.sacrifice || requires_payment,
                    |production| {
                        if !requires_payment {
                            (!grant.sacrifice
                            || !ability_world::CharacteristicWorld::sacrifice_payment_prohibited(
                                self, card,
                            ))
                            && emit(Action::TapGrantedMana {
                                card,
                                grantor: grant.source,
                                production,
                            })
                        } else {
                            let packet = self
                                .granted_mana_packet(actor, card, grant.source, production)
                                .or_rollback("live grant");
                            self.mana_packet_fundable(&packet, Counters::default(), production)
                                && emit(Action::AnnounceGrantedMana {
                                    card,
                                    grantor: grant.source,
                                    production,
                                })
                        }
                    },
                ) {
                    return true;
                }
            }
        }
        for (grant, ability) in
            ability_world::CharacteristicWorld::granted_mana_templates(self, card)
        {
            let rules = grant.granting_card.activation(ability);
            if (rules.cost.tap && !can_tap)
                || self.state.players[actor.index()].life < i128::from(rules.cost.life)
                || (rules.cost.sacrifice
                    && ability_world::CharacteristicWorld::sacrifice_payment_prohibited(self, card))
            {
                continue;
            }
            let source = self.object_ref(card);
            let packet = self.granted_mana_template_packet(actor, source, grant.source, ability);
            if self.visit_activation_mana_outputs(
                match rules.mana_production() {
                    Some(value) => value,
                    None => return false,
                },
                card,
                grant.granting_card,
                ability,
                packet.words(),
                |production| {
                    self.mana_packet_fundable(&packet, Counters::default(), production)
                        && emit(Action::AnnounceGrantedManaTemplate {
                            source,
                            grantor: grant.source,
                            ability,
                            production,
                        })
                },
            ) {
                return true;
            }
        }
        false
    }

    pub(super) fn visit_activations(
        &self,
        card: CardId,
        actor: Player,
        sorcery: bool,
        proposed: Option<&Action>,
        emit: &mut impl FnMut(Action) -> bool,
    ) -> bool {
        let object = &self.state.objects[card as usize];
        for (index, ability) in object.card.activations().iter().enumerate() {
            if (object.card.grants_activation(index as u16)
                && (ability.mana_production().is_none()
                    || !ability_world::CharacteristicWorld::source_activation_template_available(
                        self,
                        card,
                        index as u16,
                    )))
                || object.card.self_granted_activation_template(index as u16)
            {
                continue;
            }
            if self.unfunded_printed_activation(actor, card, object.card, index as u16, ability)
                || !self.activation_cost_available(card, ability, index, actor, sorcery)
            {
                continue;
            }
            if ability.crew_minimum().is_some() || ability.saddle_minimum().is_some() {
                let source = self.object_ref(card);
                let fundable = self
                    .plain_crew_fundable(actor, source, object.card, index as u16, ability)
                    .unwrap_or_else(|| {
                        self.activation_mana_costs(actor, card, object.card, index as u16, 0)
                            .any(|cost| {
                                self.initial_activation_target_fundable(
                                    FundingGoal {
                                        reserve: None,
                                        actor,
                                        required: cost.colored,
                                        generic: cost.generic,
                                        source: Some((
                                            source,
                                            index as u16,
                                            Counters::default(),
                                            object.card,
                                            None,
                                            ActivationCostRoute::Printed,
                                        )),
                                    },
                                    ability.targets,
                                )
                            })
                    });
                if fundable
                    && emit(Action::AnnounceActivate {
                        card,
                        ability: index as u16,
                        counter_payment: Counters::default(),
                    })
                {
                    return true;
                }
                continue;
            }
            // Both announcement and direct payment start from the same
            // discounts and taxes. Keep a fresh cursor for each traversal.
            let costs = std::cell::LazyCell::new(|| {
                self.activation_mana_costs(actor, card, object.card, index as u16, 0)
            });
            let variable_mana = ability.variable_counter_mana();
            let done = self.visit_printed_activation_counter_payments(
                actor,
                card,
                ability,
                proposed,
                |counter_payment| {
                    // A tap whose only cost is the source was checked for legality
                    // above. It needs neither an announcement snapshot nor a second
                    // inventory of the whole board. Retain the normal paths for
                    // taxes, choices, additional costs and mana payment rows.
                    let just_tap = ability.cost.tap
                        && !ability.cost.sacrifice
                        && ability.cost.life == 0
                        && ability.targets == TargetPlan::NONE
                        && ordinary_mana::activation(object.card, index as u16, ability)
                        && (variable_mana.is_some()
                            || matches!(
                                ability.program,
                                [Instruction::AddMana(
                                    ManaProduction::Fixed(_) | ManaProduction::Choice { .. }
                                )]
                            ))
                        && !ability.has_phyrexian_activation_cost()
                        && object.card.activation_snow_cost(index as u16) == 0
                        && ability_world::CharacteristicWorld::mana_activation_life_increase(
                            self, card,
                        ) == 0;
                    let packet = std::cell::LazyCell::new(|| {
                        self.activation_packet(actor, card, index as u16)
                    });
                    let equipment_target_discount =
                        !just_tap && self.item_has_equipment_activation_target_discount(&packet);
                    let target_subtype_tax =
                        !just_tap && self.item_has_activation_subtype_target_tax(&packet);
                    let zero_cycling_mana = ability.cycling
                        && ability_evaluation::zero_cycling_mana_available(self, actor);
                    let fundable = || {
                        if equipment_target_discount || target_subtype_tax || zero_cycling_mana {
                            return self.initial_activation_packet_target_fundable(
                                &packet,
                                &counter_payment,
                            );
                        }
                        (*costs).clone().any(|cost| {
                            if just_tap && cost.colored == [0; 6] && cost.generic == 0 {
                                return true;
                            }
                            self.initial_activation_target_fundable(
                                FundingGoal {
                                    reserve: None,
                                    actor,
                                    required: cost.colored,
                                    generic: cost.generic,
                                    source: Some((
                                        self.object_ref(card),
                                        index as u16,
                                        counter_payment.clone(),
                                        object.card,
                                        None,
                                        ActivationCostRoute::Printed,
                                    )),
                                },
                                ability.targets,
                            )
                        })
                    };
                    let modes = ability.modes();
                    let targets_available = just_tap
                        || ability.declares_target_value_x()
                        || modes.map_or_else(
                            || self.item_targets_available(&packet, ability.targets),
                            |modes| {
                                modes.iter().enumerate().any(|(mode_index, mode)| {
                                    self.modal_choice_unused(&packet, mode_index)
                                        && self.item_targets_available(&packet, mode.targets)
                                })
                            },
                        );
                    // Both announcement routes choose targets before payment.
                    // Validate the whole group once, independently of the payment row.
                    if !targets_available {
                        return false;
                    }
                    if (variable_mana.is_none()
                        || counter_payment.is_empty()
                            && !matches!(proposed, Some(Action::ActivateMana { .. })))
                        && fundable()
                    {
                        let done = if let Some(production) = ability.mana_production() {
                            self.visit_activation_mana_outputs(
                                production,
                                card,
                                object.card,
                                index as u16,
                                object.text_changes,
                                |production| {
                                    emit(Action::AnnounceMana {
                                        card,
                                        ability: index as u16,
                                        counter_payment: counter_payment.clone(),
                                        production,
                                    })
                                },
                            )
                        } else {
                            emit(Action::AnnounceActivate {
                                card,
                                ability: index as u16,
                                counter_payment: counter_payment.clone(),
                            })
                        };
                        if done {
                            return true;
                        }
                    }
                    // A direct action cannot let a player specify a random
                    // target or declare an alternative payment route.
                    if matches!(ability.targets, TargetPlan::Random(_))
                        || zero_cycling_mana
                        || ability.has_phyrexian_activation_cost()
                        || object.card.activation_snow_cost(index as u16) != 0
                        || ability.equip_discard_alternative()
                        || ability.equip_pays_life_for_hand()
                        || self.first_equip_zero_available(actor, ability)
                    {
                        return false;
                    }
                    // An announcement can remove a cost prohibition in its
                    // mana window. A direct action pays in the current world.
                    if ability.cost.sacrifice
                        && ability_world::CharacteristicWorld::sacrifice_payment_prohibited(
                            self, card,
                        )
                        || ability.cost.exile_self
                            && ability_world::CharacteristicWorld::graveyard_exile_prohibited(
                                self, card,
                            )
                        || !life_loss::activation_payment_allowed(
                            self,
                            ability,
                            ActivationCostRoute::Printed,
                            ability_world::CharacteristicWorld::mana_activation_life_increase(
                                self, card,
                            ),
                        )
                        || mana_loyalty_placement_prohibited(self, self.object_ref(card), ability)
                        || printed_counter_placement_prohibited(
                            self,
                            self.object_ref(card),
                            object.card,
                            index as u16,
                        )
                    {
                        return false;
                    }
                    let requested = match proposed {
                        None => None,
                        Some(
                            Action::Activate {
                                ability,
                                payment,
                                counter_payment: wanted,
                                ..
                            }
                            | Action::BeginActivate {
                                ability,
                                payment,
                                counter_payment: wanted,
                                ..
                            }
                            | Action::ActivateMana {
                                ability,
                                payment,
                                counter_payment: wanted,
                                ..
                            },
                        ) if usize::from(*ability) == index && *wanted == counter_payment => {
                            Some(*payment)
                        }
                        Some(_) => return false,
                    };
                    if (equipment_target_discount || target_subtype_tax)
                        && (modes.is_some()
                            || ability.has_x_cost()
                            || ability.source_counter_cost().is_some()
                            || ability
                                .targets
                                .single()
                                .is_none_or(|spec| spec.max != 1 || spec.min != 1))
                    {
                        // Multi-target and optional-target costs need an owned target
                        // announcement before the final amount may be specified.
                        return false;
                    }
                    if equipment_target_discount
                        || target_subtype_tax
                        || object
                            .card
                            .activation_target_reduction(index as u16)
                            .is_some()
                        || object
                            .card
                            .activation_target_counter_discount(index as u16)
                            .is_some()
                        || object.card.activation_target_color_discount(index as u16) != 0
                        || self.active_target_equip_reducer(actor, object.card, index as u16)
                    {
                        return self.visit_target_cost_direct_actions(
                            card,
                            index as u16,
                            actor,
                            &counter_payment,
                            proposed,
                            emit,
                        );
                    }
                    // A modal activation must choose its mode before targets and
                    // costs. Legacy direct actions cannot encode that declaration.
                    if modes.is_some()
                        || ability.has_x_cost()
                        || ability.source_counter_cost().is_some() && variable_mana.is_none()
                    {
                        return false;
                    }
                    // Direct actions have no owned external-cost selection.
                    if ability.cost.additional.is_some() {
                        return false;
                    }
                    let mut rows =
                        PaymentRows::new(self.state.players[actor.index()].mana, requested);
                    for cost in (*costs).clone() {
                        let cost = cast_origins::activation_payment_cost(
                            self,
                            actor,
                            self.object_ref(card),
                            None,
                            cost,
                        );
                        if rows.visit(cost.required, cost.generic, |payment| {
                            if let Some((kind, mask)) = variable_mana {
                                let requested = match proposed {
                                    Some(Action::ActivateMana { production, .. }) => {
                                        Some(*production)
                                    }
                                    _ => None,
                                };
                                return self.counter_mana_domain(actor, card, mask).visit(
                                    counter_payment.get(kind),
                                    requested,
                                    [0; 6],
                                    |production| {
                                        emit(Action::ActivateMana {
                                            card,
                                            ability: index as u16,
                                            payment,
                                            counter_payment: counter_payment.clone(),
                                            production,
                                        })
                                    },
                                );
                            }
                            if let Some(production) = ability.mana_production() {
                                return self.visit_activation_mana_outputs(
                                    production,
                                    card,
                                    object.card,
                                    index as u16,
                                    object.text_changes,
                                    |production| {
                                        emit(Action::ActivateMana {
                                            card,
                                            ability: index as u16,
                                            payment,
                                            counter_payment: counter_payment.clone(),
                                            production,
                                        })
                                    },
                                );
                            }
                            let Some(spec) = ability.targets.single().filter(|spec| {
                                spec.max == 0 || (spec.max == 1 && ability.cost.remove.is_none())
                            }) else {
                                return emit(Action::BeginActivate {
                                    card,
                                    ability: index as u16,
                                    payment,
                                    counter_payment: counter_payment.clone(),
                                });
                            };
                            (spec.min == 0
                                && emit(Action::Activate {
                                    card,
                                    ability: index as u16,
                                    target: None,
                                    payment,
                                    counter_payment: counter_payment.clone(),
                                }))
                                || (spec.max > 0
                                    && self.visit_item_targets(&packet, spec.rule, |target| {
                                        emit(Action::Activate {
                                            card,
                                            ability: index as u16,
                                            target: Some(target),
                                            payment,
                                            counter_payment: counter_payment.clone(),
                                        })
                                    }))
                        }) {
                            return true;
                        }
                    }
                    false
                },
            );
            if done {
                return true;
            }
        }
        false
    }

    pub(super) fn activation_item(
        &mut self,
        actor: Player,
        card: CardId,
        ability: u16,
    ) -> SpellView {
        self.state.passes = 0;
        let mut item = self.activation_packet(actor, card, ability);
        item.id = self.next_stack_id();
        let reference = self.object_ref(card);
        if self.state.objects[card as usize]
            .card
            .activations()
            .get(usize::from(ability))
            .is_some_and(|ability| {
                ability.program.iter().any(|instruction| {
                    matches!(
                        instruction,
                        Instruction::GrantEntryChosenPermanentKeywords(_)
                    )
                })
            })
            && let Some(EntryChoiceValue::Object(object)) =
                ability_world::CharacteristicWorld::entry_value(self, reference)
        {
            item.set_event_object(EventObjectView {
                object,
                facts: EventObjectFacts::EntryChosenPermanent,
                semantic_objects: None,
                conniver_creature: None,
                subtype_lki: None,
            });
        }
        item
    }
    /// An uncommitted header for legality/funding only; it never enters an event queue.
    pub(super) fn activation_packet(&self, actor: Player, card: CardId, ability: u16) -> SpellView {
        let facts = self.damage_facts(card);
        let mut item = SpellView {
            source: Some(StackSourceView {
                text_changes: self.state.objects[card as usize].text_changes,
                id: card,
                object: self.object_ref(card),
                card: self.state.objects[card as usize].card,
                facts,
                target_lki: None,
            }),
            source_less_rule: None,
            additional_triggers: 0,
            source_move: None,
            borrowed_slot: None,
            acquired_link_cohort: None,
            self_granted_activation: None,
            target_controller_lki: None,
            targeting_lki: None,
            target_type_slots: None,
            gift: None,
            reflexive_subject: None,
            crew: None,
            cast_event: None,
            cast_creature_subjects: None,
            copy_event: None,
            target_allocations: None,
            announced_division: None,
            captured_artifact_copy: None,
            source_copy_recipe: self
                .copy_recipe(self.object_ref(card))
                .filter(|r| r.needs_source_snapshot())
                .map(Box::new),
            source_ability_origin: self.copy_ability_origin(self.object_ref(card)),
            backup: None,
            mana_copy_sources: None,
            mana_provenance: None,
            activation_mana_payment: Default::default(),
            activation_began_as_artifact: facts.battlefield && facts.kinds & 16 != 0,
            is_copy: false,
            ninjutsu_defender: None,
            delayed_sacrifice: None,
            delayed_warp_exile: None,
            return_link: None,
            x: None,
            loyalty_x: None,
            modal_choice_limit: None,
            reflexive_target_limit: None,
            acquired_trigger_definition: None,
            attachment_trigger:
                ability_world::CharacteristicWorld::source_activation_template_available(
                    self, card, ability,
                )
                .then(|| {
                    Box::new(AttachmentTriggerView {
                        grantor: self.object_ref(card),
                        granting_card: self.state.objects[card as usize].card,
                        recipient: self.object_ref(card),
                        defender: None,
                        static_origin: None,
                        granted: true,
                        origin: self.copy_ability_origin(self.object_ref(card)),
                    })
                }),
            cast: None,
            id: self.state.next_stack_id,
            kind: StackKind::ActivatedAbility { ability },
            source_transform: self.state.objects[card as usize]
                .card
                .activations()
                .get(usize::from(ability))
                .is_some_and(|ability| ability.program.contains(&Instruction::TransformSource))
                .then(|| self.transform_serial(self.object_ref(card))),

            split_second: false,
            source_keywords: self.keywords(card),
            source_tapped: self.state.objects[card as usize].tapped,
            mana_tap_bonus: None,
            related_stack: None,
            entering_object: None,
            entry_kicker_count: None,
            entry_spectacle: false,
            entering_explorer: None,
            evidence_collected: false,
            damage_event: None,
            damage_received: None,
            creature_combat_event: None,
            discard_event: None,
            draw_event: None,
            life_event: None,
            dice_event: None,
            scried_to_bottom: None,
            source_counter_payment: None,
            mana_activation_life_increase:
                ability_world::CharacteristicWorld::mana_activation_life_increase(self, card),
            loyalty_counters_paid: 0,
            exiled_symbol_cards: None,
            craft_materials: None,
            paid_additional_cost: None,
            exiled_trigger_cards: None,
            proposed_play_links: None,
            source_counter_lki: None,
            source_quantity_lki: None,
            event_player: None,
            counter_placement: None,
            event_object: None,
            manifest_event: None,
            sacrificed_toughness: None,
            sacrificed_mana_value: None,
            sacrificed_power: None,
            source_attachment: self.state.objects[card as usize].attached_to,
            source_attached_player: self.state.objects[card as usize].attached_to_player,

            controller: actor,
            targets: Vec::new(),
            mode: None,
        };
        if let Some(definition) = self.state.objects[card as usize]
            .card
            .activations()
            .get(usize::from(ability))
        {
            self.bind_activation_source_quantities(&mut item, definition.program);
        }
        item
    }

    pub(super) fn pay_activation(
        &mut self,
        item: &mut SpellView,
        payment: Mana,
        counter_payment: Counters,
    ) -> Option<ActivationPaymentPhase> {
        self.pay_activation_route(item, payment, counter_payment, ActivationCostRoute::Printed)
    }
    pub(super) fn pay_activation_route(
        &mut self,
        item: &mut SpellView,
        payment: Mana,
        counter_payment: Counters,
        route: ActivationCostRoute,
    ) -> Option<ActivationPaymentPhase> {
        let StackKind::ActivatedAbility { ability } = item.kind else {
            unreachable!()
        };
        let source = item
            .source
            .or_rollback("activated ability has an object source");
        let mut definition = *source.card.activation(ability);
        if route.replaces_printed_cost() {
            assert!(definition.is_equip());
            assert_eq!(counter_payment, Counters::default());
            definition.cost = ActivationCost::ZERO;
        }
        if definition.cost.additional.is_some_and(|spec| {
            matches!(
                spec.kind,
                EffectChoiceKind::MillAndDiscard(_) | EffectChoiceKind::MillCards(_)
            )
        }) {
            // These obligations belong to their own ordered clauses. Spending
            // the mana must still record receipts, including after sacrifice.
            definition.cost.life = 0;
            definition.cost.sacrifice = false;
        }
        self.pay_activation_definition(item, payment, counter_payment, route, &definition)
    }

    // The same committed payment routine handles both ordinary authored abilities
    // and bounded typed fixtures that exercise ordered combinations of costs.
    pub(super) fn pay_activation_definition(
        &mut self,
        item: &mut SpellView,
        payment: Mana,
        counter_payment: Counters,
        route: ActivationCostRoute,
        definition: &ActivatedAbility,
    ) -> Option<ActivationPaymentPhase> {
        self.bind_activation_source_quantities(item, definition.program);
        if definition.guard.reveals_secret_creature_type() {
            self.reveal_chosen_creature_type_for_payment(item);
        }
        if !self.start_activation_payment(item, payment, counter_payment, route, definition) {
            self.pay_attachment_departure_cost(item, definition);
            return None;
        }
        self.pay_activation_loyalty(item, definition);
        if self.state.replacements.is_some() {
            return Some(ActivationPaymentPhase::AfterLoyalty);
        }
        self.pay_activation_tap(item, definition);
        self.pay_activation_source_counter(item);
        if self.state.replacements.is_some() {
            return Some(ActivationPaymentPhase::AfterSourceCounter);
        }
        self.finish_activation_source_costs(item, definition);
        self.wait_for_cost_tokens(replacements::ResumeMode::ActivationCosts)
            .then_some(ActivationPaymentPhase::SourcePaid)
    }

    /// Continue only the unpaid source-cost phases after a replacement batch.
    pub(super) fn resume_activation_costs(
        &mut self,
        item: &mut SpellView,
        _ability: u16,
        definition: &ActivatedAbility,
        phase: ActivationPaymentPhase,
    ) -> Option<ActivationPaymentPhase> {
        if phase == ActivationPaymentPhase::SourcePaid {
            return None;
        }
        if phase == ActivationPaymentPhase::AfterLoyalty {
            self.pay_activation_tap(item, definition);
            self.pay_activation_source_counter(item);
            if self.state.replacements.is_some() {
                return Some(ActivationPaymentPhase::AfterSourceCounter);
            }
        }
        self.finish_activation_source_costs(item, definition);
        self.wait_for_cost_tokens(replacements::ResumeMode::ActivationCosts)
            .then_some(ActivationPaymentPhase::SourcePaid)
    }

    /// Apply the receipt and removal phases exactly once, before placements.
    fn start_activation_payment(
        &mut self,
        item: &mut SpellView,
        payment: Mana,
        mut counter_payment: Counters,
        route: ActivationCostRoute,
        definition: &ActivatedAbility,
    ) -> bool {
        let source = item
            .source
            .or_rollback("activated ability has an object source");
        let cost: ActivationCost = definition.cost;
        if definition.reveals_hand_source_as_cost() {
            let card = &self.state.objects[source.id as usize];
            assert!(
                self.object_ref(source.id) == source.object
                    && card.zone == Zone::Hand
                    && card.owner == item.controller,
                "the revealed activation source must still be in its owner's hand"
            );
            // The announcement already made the card public (CR 602.2a);
            // the printed cost still requires this exact card in hand now.
            self.reveal_hand_activation_source(item);
        }
        debug_assert!(life_loss::activation_payment_allowed(
            self,
            definition,
            route,
            item.mana_activation_life_increase,
        ));
        if let Some(cost) = definition.player_counter_cost() {
            assert!(
                self.state.players[item.controller.index()].try_pay_counter_cost(cost),
                "the announced activation's player-counter cost must be payable"
            );
        }
        self.record_cast_mana_activation(item, payment, &counter_payment);
        let spent = self.spend_mana_for(item.controller, payment, self.purpose_for_item(item));
        let program = item
            .mode
            .and_then(|mode| definition.modes()?.get(usize::from(mode)))
            .map_or(definition.program, |mode| mode.program);
        if spent.treasure_units != 0
            || payment != [0; 6]
                && program
                    .iter()
                    .any(|op| matches!(op, Instruction::IfActivationManaSpent { .. }))
        {
            item.activation_mana_payment =
                ActivationManaPayment::new(payment, spent.treasure_units);
        }
        if matches!(
            definition.program.first(),
            Some(Instruction::WaterbendCost(_) | Instruction::WaterbendXCost { .. })
        ) {
            self.record_bend(item.controller, bending::BendKind::Water);
        }
        self.pay_life(
            item.controller,
            i128::from(cost.life)
                + i128::from(route.extra_life())
                + if definition.mana_production().is_some() {
                    i128::from(item.mana_activation_life_increase)
                } else {
                    0
                },
        );
        let object = &mut self.state.objects[source.id as usize];
        if object.generation != source.object.generation || object.zone != definition.source_zone()
        {
            assert!(
                !cost.tap
                    && !cost.sacrifice
                    && !cost.discard
                    && !cost.exile_self
                    && !definition.puts_source_on_library_bottom()
                    && cost.remove.is_none()
                    && definition.all_source_counter_cost().is_none()
                    && cost.loyalty.is_none()
                    && !definition.exerts(),
                "unpaid source cost"
            );
            return false;
        }
        let all_paid = definition.all_source_counter_cost().and_then(|kind| {
            item.source_counter_payment
                .filter(|receipt| receipt.paid && receipt.kind == kind)
                .map(|receipt| (kind, receipt.amount))
                .or_else(|| {
                    definition.all_source_counter_payment(
                        &counter_payment,
                        self.counter_amounts(source.id),
                    )
                })
        });
        if let Some((kind, amount)) = all_paid {
            counter_payment.add(kind, amount);
        }
        if let Some(change) = cost.loyalty {
            item.loyalty_counters_paid = item
                .loyalty_counters_paid
                .checked_add(counter_payment.get(CounterKind::Loyalty))
                .and_then(|paid| {
                    paid.checked_add(if change < 0 {
                        u64::from(change.unsigned_abs())
                    } else {
                        0
                    })
                })
                .capacity("loyalty activation counter payment exhausted");
        }
        self.pay_counters(source.id, &counter_payment);
        if let Some((kind, amount)) = all_paid.or_else(|| {
            definition
                .source_counter_cost()
                .map(|kind| (kind, counter_payment.get(kind)))
        }) {
            let receipt = SourceCounterPaymentView {
                kind,
                amount,
                paid: true,
            };
            item.source_counter_payment = Some(receipt);
            if all_paid.is_some() {
                self.record_cast_mana_source_counter_payment(source.object, receipt);
            }
        }
        true
    }

    /// Record activation-use history only after all costs have been paid.
    pub(super) fn commit_activation_use(&mut self, item: &SpellView) {
        let StackKind::ActivatedAbility { ability } = item.kind else {
            return;
        };
        if item.is_copy {
            return;
        }
        let Some(source) = item.source else {
            return;
        };
        let definition = source.card.activation(ability);
        // Mana abilities bypass stack insertion. Include retained mana receipts
        // when replaying the costs of a rolled-back announcement.
        if definition.mana_production().is_some()
            && source.card.activation_turn_limit(ability).is_some()
        {
            self.record_activation_ordinal(item);
        }
        if let Some(mode) = item.mode
            && let Some(key) = modal_history::key(item)
        {
            self.record_modal_choice(key, mode);
        }
        if self.record_external_exhaust_use(item, ability) {
            return;
        }
        let Some(object) = self.state.objects.get(source.id as usize) else {
            return;
        };
        if object.generation != source.object.generation || object.zone != definition.source_zone()
        {
            return;
        }
        let controlled_activation_grant = item.attachment_trigger.as_ref().is_some_and(|event| {
            event.granted
                && source.card.static_fragments().any(|fragment| {
                        matches!(fragment,
                        crate::cards::StaticAbilityFragment::ControlledPlaneswalkerActivation(index)
                        | crate::cards::StaticAbilityFragment::ControlledArtifactFood(index)
                        | crate::cards::StaticAbilityFragment::OtherCreaturesFood(index)
                        | crate::cards::StaticAbilityFragment::ControlledArtifactActivation(index)
                        | crate::cards::StaticAbilityFragment::ControlledLandActivation(index)
                        | crate::cards::StaticAbilityFragment::GraveyardArtifactActivation(index)
                        | crate::cards::StaticAbilityFragment::GraveyardCreatureScavenge(index)
                        | crate::cards::StaticAbilityFragment::HandCreatureActivation(index)
                        | crate::cards::StaticAbilityFragment::ControlledCreatureActivation(index)
                        | crate::cards::StaticAbilityFragment::ControlledCreatureKeywordActivation { ability: index, .. }
                        | crate::cards::StaticAbilityFragment::ControlledSubtypeActivation { ability: index, .. }
                        | crate::cards::StaticAbilityFragment::SubtypeActivation { ability: index, .. }
                        | crate::cards::StaticAbilityFragment::ControlledNontokenCreatureActivation(index)
                        | crate::cards::StaticAbilityFragment::ControlledFaceDownCreatureActivation(index)
                        | crate::cards::StaticAbilityFragment::OtherControlledSubtypeTapManaActivation { ability: index, .. }
                        if *index == ability)
                    })
        });
        if item.self_granted_activation.is_none()
            && !controlled_activation_grant
            && !item.is_retained_copy_activation()
            && ability != embalm::ACTIVATION_INDEX
        {
            if let Some(slot) = item.borrowed_slot {
                self.record_borrowed_use(source.object, slot, definition.lifetime_use_limit());
            } else {
                self.record_copy_activation_use(item, ability);
            }
            self.record_power_up_use(item, ability);
        }
    }

    /// Pay the signed loyalty cost as one counter event.
    fn pay_activation_loyalty(&mut self, item: &SpellView, definition: &ActivatedAbility) {
        let source = item
            .source
            .or_rollback("activated ability has an object source");
        let cost = definition.cost;
        if let Some(change) = cost.loyalty {
            if change < 0 {
                self.pay_counters(
                    source.id,
                    &Counters::of(CounterKind::Loyalty, u64::from(change.unsigned_abs())),
                );
            } else if change > 0 {
                self.activation_cost_counters(
                    source.object,
                    CounterKind::Loyalty,
                    change as u64,
                    item.controller,
                );
            }
        }
    }

    /// Tap is a distinct cost phase: a later counter replacement choice must
    /// not repeat the tap event when payment resumes.
    fn pay_activation_tap(&mut self, item: &mut SpellView, definition: &ActivatedAbility) {
        let source = item
            .source
            .or_rollback("activated ability has an object source");
        let cost = definition.cost;
        // Capture the tap event before a subsequent sacrifice/discard/exile
        // changes the source incarnation. All other paid source costs are set.
        if cost.tap {
            if definition.mana_production().is_some() {
                let bonus = self.mana_tap_bonuses(
                    item.controller,
                    source.id,
                    cost.sacrifice || cost.exile_self || cost.discard || cost.additional.is_some(),
                );
                item.mana_tap_bonus = bonus.has_any().then(|| Box::new(bonus));
            }
            self.tap_objects_as(item.controller, &[source.id]);
        }
        if let Some(grantor) = item.attached_activation_tap_cost() {
            self.tap_objects_as(item.controller, &[grantor.card]);
        }
        if definition.exerts() {
            self.exert_source(source.object, item.controller);
        }
    }

    /// A typed source-counter cost is a separate placement event from loyalty.
    fn pay_activation_source_counter(&mut self, item: &SpellView) {
        let source = item
            .source
            .or_rollback("activated ability has an object source");
        let StackKind::ActivatedAbility {
            ability: definition_index,
        } = item.kind
        else {
            unreachable!()
        };
        if let Some((kind, amount)) = source.card.activation_put_counter(definition_index) {
            self.activation_cost_counters(source.object, kind, amount, item.controller);
        }
    }

    /// Refresh cost facts and perform departure costs after counter placements.
    pub(super) fn finish_activation_source_costs(
        &mut self,
        item: &mut SpellView,
        definition: &ActivatedAbility,
    ) {
        let source = item
            .source
            .or_rollback("activated ability has an object source");
        let cost = definition.cost;
        self.refresh_local_source_counter_quantities(item);
        self.refresh_local_source_quantities(item);
        // Costs and real mana activations may briefly reach the threshold before
        // the same payment sacrifices its source. Speculative planning never does.
        self.refresh_continuous_designations();
        if cost.exile_self
            || definition.puts_source_on_library_bottom()
            || cost.discard
            || cost.sacrifice
        {
            // The local announcement is temporarily outside State while costs
            // commit. Freeze its post-payment source facts before departure too.
            let source = self.object_view(source.id);
            item.source
                .as_mut()
                .or_rollback("activated ability source exists")
                .facts = DamageFacts::from_view(&source);
            item.source_keywords = source.keywords;
            item.source_tapped = source.tapped;
            item.source_attachment = source.attached_to;
            item.source_attached_player = source.attached_to_player;
            if source.zone == Zone::Battlefield && item.needs_combat_opponents() {
                let opponents = SourceCombatOpponent::capture(
                    source.id,
                    &self.state.blocks,
                    &self.state.objects,
                );
                if !opponents.is_empty() {
                    item.targeting_lki
                        .get_or_insert_default()
                        .source_combat_opponents = Some(opponents);
                }
            }
        }
        if definition.puts_source_on_library_bottom() {
            // A replacement can modify a legal cost action without undoing its payment (CR 118.11).
            self.request_object_library_move(source.object, LibraryDestination::Bottom);
        } else if cost.exile_self {
            if definition.origin == ActivationOrigin::Graveyard && item.uses_chosen_cost_power() {
                item.set_event_object(self.graveyard_cost_power_event(source.object));
            }
            let event = self.move_object_as_exile_cost(source.id, item.controller);
            if definition.program.iter().any(|instruction| {
                matches!(
                    instruction,
                    Instruction::GrantLandManaUntilSourceCast
                        | Instruction::GrantLandManaChoiceUntilSourceCast { .. }
                        | Instruction::ReturnCraftedSourceTransformed
                )
            }) {
                item.source_move = Some(Box::new(event.source_movement()));
            }
        } else if cost.discard {
            if definition.cycling {
                self.discard_cycling(source.object, item.x);
            } else if definition
                .program
                .contains(&Instruction::ShuffleDiscardedSourceIntoLibrary)
            {
                item.source_move = self.discard_source_movement(source.object).map(Box::new);
            } else {
                self.discard_batch(&[source.id], None);
            }
        } else if cost.sacrifice {
            if let Some(bearer) = item.source_attachment
                && definition
                    .program
                    .iter()
                    .any(|op| matches!(op, Instruction::BoostBearerAndSharedTypes(_)))
            {
                // Retain a live object link. The event-object departure path
                // refreshes its types if it also leaves before resolution.
                item.set_event_object(EventObjectView {
                    object: bearer,
                    facts: EventObjectFacts::DamageActor(self.damage_source(bearer.card)),
                    semantic_objects: None,
                    conniver_creature: None,
                    subtype_lki: None,
                });
            }
            if !variable_costs::sacrifices_source_with_range(cost) {
                self.sacrifice_payment_batch(&[(item.controller, source.id)]);
            }
        }
        self.pay_attachment_departure_cost(item, definition);
    }

    fn pay_attachment_departure_cost(
        &mut self,
        item: &mut SpellView,
        definition: &ActivatedAbility,
    ) {
        let sacrificed = item.attached_activation_sacrifice_cost();
        let unattached = item.attached_activation_unattach_cost();
        if let Some(grantor) = sacrificed.or(unattached) {
            assert_eq!(self.object_ref(grantor.card), grantor);
            if definition
                .program
                .iter()
                .any(Instruction::uses_event_damage_actor)
            {
                item.set_event_object(EventObjectView {
                    object: grantor,
                    facts: EventObjectFacts::DamageActor(self.damage_source(grantor.card)),
                    semantic_objects: None,
                    conniver_creature: None,
                    subtype_lki: None,
                });
            }
            if sacrificed.is_some() {
                assert!(self.sacrifice_cost_batch_atomic(&[(item.controller, grantor.card)]));
            } else {
                debug_assert_eq!(
                    self.state.objects[grantor.card as usize].attached_to,
                    item.source.map(|source| source.object)
                );
                assert!(
                    self.unattach(grantor),
                    "paid unattach cost needs the granting Equipment"
                );
            }
        } else if let Some(grantor) = item.attached_activation_exile_cost() {
            assert_eq!(self.object_ref(grantor.card), grantor);
            assert!(self.on_battlefield(grantor.card));
            self.move_object(grantor.card, Zone::Exile);
        }
    }
}

/// Fixed small counter costs enumerate allocations, not subsets of individual counters.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn counter_payments<'a>(
    cost: ActivationCost,
    available: impl Into<CounterAmounts<'a>>,
    mut emit: impl FnMut(Counters) -> bool,
) -> bool {
    let mut available = available.into();
    let reserve = cost
        .loyalty
        .filter(|change| *change < 0)
        .map_or(0, |change| u64::from(change.unsigned_abs()));
    let Some(remaining) = available.hot.loyalty.checked_sub(reserve) else {
        return false;
    };
    available.hot.loyalty = remaining;
    let Some((kind, amount)) = cost.remove else {
        return emit(Counters::default());
    };
    let amount = u64::from(amount);
    if let Some(kind) = kind {
        if available.get(kind) < amount {
            return false;
        }
        let mut paid = Counters::default();
        paid.add(kind, amount);
        return emit(paid);
    }
    let capacity = CounterKind::ALL.map(|kind| available.get(kind));
    crate::cards::visit_bounded_splits(capacity, amount, |counts| {
        let mut paid = Counters::default();
        for (kind, n) in CounterKind::ALL.into_iter().zip(counts) {
            if n != 0 {
                paid.add(kind, n);
            }
        }
        emit(paid)
    })
}
