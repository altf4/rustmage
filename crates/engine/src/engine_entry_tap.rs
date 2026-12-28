//! Prospective event-local replacement ordering; no permanent carries this state.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum EntryTapKind {
    Tapped,
    Untapped,
    PayLife(u32),
    Behold(&'static str),
    RevealOrControl(&'static str),
    RevealEitherSubtype(&'static str, &'static str),
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct EntryTapEffect {
    pub source: ObjectRef,
    pub intrinsic: bool,
    pub kind: EntryTapKind,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct EntryTapEvent {
    pub index: usize,
    pub effects: legality_work::Rows<EntryTapEffect>,
    pub payment: Option<u32>,
    pub reveal: Option<EntryReveal>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl EntryTapEvent {
    pub fn bytes(&self) -> usize {
        std::mem::size_of::<Self>() + self.effects.len() * std::mem::size_of::<EntryTapEffect>()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct EntryTapView {
    pub object: ObjectRef,
    pub card: Card,
    pub tapped: bool,
    pub effects: Vec<EntryTapEffect>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EntryReveal {
    Behold(&'static str),
    RevealOrControl(&'static str),
    RevealEitherSubtype(&'static str, &'static str),
    CounterIfRevealOrControl(&'static str, CounterKind),
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EarlyEntryChoice {
    Selected,
    Finished(bool),
    ValueFinished,
    ReturnFinished(Option<CounterKind>),
}

#[derive(Clone, Copy)]
pub(super) enum ObservableEntryEffect {
    Reveal(EntryReveal),
    PayLife(u32),
    Value(EntryChoiceKind),
}

impl ObservableEntryEffect {
    pub(super) fn for_move(movement: &entries::EntryMove) -> Option<Self> {
        if movement.face_down.is_some() {
            return None;
        }
        if movement.choice.is_none()
            && let Some(kind) = movement.intrinsic_entry_choice()
        {
            return Some(Self::Value(kind));
        }
        if let Some(reveal) = EntryReveal::counter_for(movement) {
            return Some(Self::Reveal(reveal));
        }
        match movement.intrinsic_entry_tapped() {
            EntryTapped::PayLife(cost) => Some(Self::PayLife(cost)),
            EntryTapped::UnlessBehold(kind) => Some(Self::Reveal(EntryReveal::Behold(kind))),
            EntryTapped::UnlessRevealOrControlSubtype(kind) => {
                Some(Self::Reveal(EntryReveal::RevealOrControl(kind)))
            }
            EntryTapped::UnlessRevealEitherSubtype(first, second) => Some(Self::Reveal(
                EntryReveal::RevealEitherSubtype(first, second),
            )),
            _ => None,
        }
    }

    pub(super) fn order_kind(self) -> entry_devour::EntryReplacementEffectKind {
        use entry_devour::EntryReplacementEffectKind;
        match self {
            Self::Reveal(_) => EntryReplacementEffectKind::Reveal,
            Self::PayLife(_) => EntryReplacementEffectKind::PayLife,
            Self::Value(kind) if kind.looks_at_opponent_hand() => {
                EntryReplacementEffectKind::LookAtOpponentHand
            }
            Self::Value(_) => EntryReplacementEffectKind::Value,
        }
    }

    pub(super) fn is_available(
        self,
        world: &impl ability_world::CharacteristicWorld,
        movement: &entries::EntryMove,
    ) -> bool {
        match self {
            Self::Value(EntryChoiceKind::ReturnControlledNonlandForCounter(_)) => world
                .game()
                .state
                .entry_batch
                .as_ref()
                .is_some_and(|batch| {
                    entry_choices::controlled_nonland_return_choices(world, movement, &batch.moves)
                        .next()
                        .is_some()
                }),
            Self::Value(EntryChoiceKind::PutCounterOnControlledPermanent { kinds, .. }) => world
                .game()
                .state
                .entry_batch
                .as_ref()
                .is_some_and(|batch| {
                    entry_choices::counter_recipient_choices(world, movement, &batch.moves, kinds)
                        .next()
                        .is_some()
                }),
            Self::Value(EntryChoiceKind::OtherControlledCreature) => {
                entry_choices::other_controlled_creatures(
                    world,
                    movement.before.reference,
                    movement.controller,
                )
                .next()
                .is_some()
            }
            _ => true,
        }
    }

    pub(super) fn apply_completed_reveal(movement: &mut entries::EntryMove) {
        if let Some(EarlyEntryChoice::Finished(satisfied)) = movement.early_entry_choice
            && let Some(Self::Reveal(reveal)) = Self::for_move(movement)
        {
            reveal.apply(movement, satisfied);
        }
    }
}

impl EntryReveal {
    pub(super) fn counter_for(movement: &entries::EntryMove) -> Option<Self> {
        if movement.face_down.is_some() {
            return None;
        }
        let (subtype, kind) = movement.intrinsic_entry_card()?.entry_reveal_counter()?;
        Some(Self::CounterIfRevealOrControl(subtype, kind))
    }
    pub(super) fn apply(self, movement: &mut entries::EntryMove, satisfied: bool) {
        match self {
            Self::CounterIfRevealOrControl(_, kind) => {
                if satisfied {
                    movement.counters.add(kind, 1);
                }
            }
            Self::Behold(_) | Self::RevealOrControl(_) | Self::RevealEitherSubtype(..) => {
                movement.tapped |= !satisfied;
            }
        }
    }
    pub(super) fn options<W: ability_world::CharacteristicWorld + ?Sized>(
        self,
        world: &W,
        movement: &entries::EntryMove,
        moves: &[entries::EntryMove],
    ) -> (Vec<ObjectRef>, bool) {
        let subtype = match self {
            Self::Behold(s) | Self::RevealOrControl(s) | Self::CounterIfRevealOrControl(s, _) => s,
            Self::RevealEitherSubtype(a, b) => {
                // All incoming cards are still in their original zones during this choice.
                let options = (0..world.game().state.objects.len())
                    .filter_map(|index| {
                        let id = index as CardId;
                        let object = world.object(id);
                        if object.zone != Zone::Hand
                            || object.owner != movement.controller
                            || !object.is_card()
                        {
                            return None;
                        }
                        let types = world.subtypes(id);
                        let definition = world.definition(id);
                        (types.has(definition, a) || types.has(definition, b))
                            .then(|| world.reference(id))
                    })
                    .collect();
                return (options, false);
            }
        };
        let entering = moves
            .iter()
            .filter(|m| m.destination == Zone::Battlefield && !m.skipped)
            .map(|m| m.before.reference)
            .collect::<Vec<_>>();
        let mut options =
            hand_choices::behold_candidates(world, movement.controller, subtype, &entering);
        let mut already_controls = false;
        if matches!(
            self,
            Self::RevealOrControl(_) | Self::CounterIfRevealOrControl(..)
        ) {
            options.retain(|object| {
                if world.object(object.card).zone == Zone::Battlefield {
                    already_controls = true;
                    return false;
                }
                true
            });
        }
        (options, already_controls)
    }
}

pub(super) fn reveal_effect(rule: EntryTapped) -> Option<EntryTapKind> {
    match rule {
        EntryTapped::UnlessBehold(s) => Some(EntryTapKind::Behold(s)),
        EntryTapped::UnlessRevealOrControlSubtype(s) => Some(EntryTapKind::RevealOrControl(s)),
        EntryTapped::UnlessRevealEitherSubtype(a, b) => {
            Some(EntryTapKind::RevealEitherSubtype(a, b))
        }
        _ => None,
    }
}

pub(super) fn qualifying_legendary_creature<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
    controller: Player,
    color: crate::cards::ChoiceColor,
) -> bool {
    let object = world.object(id);
    object.controller == controller
        && object.zone == Zone::Battlefield
        && world.kinds(id) & 1 != 0
        && world.legendary(id)
        && world.colors(id) & (1 << color.index()) != 0
}

pub(super) fn subtype_entry_tap_provider<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
    entrant: Option<&ObjectView>,
) -> bool {
    use crate::cards::StaticAbilityFragment::CreaturesEnterTappedExceptSubtype;

    let source = world.object(id);
    let qualifies = |fragment: &crate::cards::StaticAbilityFragment| match *fragment {
        CreaturesEnterTappedExceptSubtype(subtype) => {
            entrant.is_none_or(|view| view.is_creature() && !view.has_subtype(subtype))
        }
        _ => false,
    };
    source.zone == Zone::Battlefield
        && source
            .card
            .static_ability_groups()
            .iter()
            .any(|group| group.fragments.iter().any(qualifies))
        && world.fragment_available(id, qualifies)
}

pub(super) fn subtype_entry_tap_needed<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
) -> bool {
    world
        .static_sources()
        .iter()
        .any(|&id| subtype_entry_tap_provider(world, id, None))
}

pub(super) fn external_tap_provider<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    id: CardId,
    controller: Player,
    kinds: u16,
    basic: bool,
    snow: bool,
) -> bool {
    use crate::cards::StaticAbilityFragment;
    let source = world.object(id);
    source.zone == Zone::Battlefield
        && ((source.controller != controller
            && source.card.opponent_entry_tapped() & kinds != 0
            && world.fragment_available(id, |fragment| {
                matches!(fragment, StaticAbilityFragment::OpponentEntryTapped(..))
            }))
            || (kinds & 1 != 0
                && source.attached_to_player == Some(controller)
                && source
                    .card
                    .static_ability_groups()
                    .iter()
                    .flat_map(|group| group.fragments)
                    .any(|fragment| {
                        matches!(
                            fragment,
                            StaticAbilityFragment::EnchantedPlayerCreaturesEnterTapped
                        )
                    })
                && world.fragment_available(id, |fragment| {
                    matches!(
                        fragment,
                        StaticAbilityFragment::EnchantedPlayerCreaturesEnterTapped
                    )
                }))
            || (kinds & 2 != 0 && {
                let applies = |fragment: &StaticAbilityFragment| match fragment {
                    StaticAbilityFragment::NonbasicLandsEnterTapped => !basic,
                    StaticAbilityFragment::OpponentNonbasicLandsEnterTapped => {
                        !basic && source.controller != controller
                    }
                    StaticAbilityFragment::OpponentSnowLandsEnterTapped => {
                        snow && source.controller != controller
                    }
                    _ => false,
                };
                source
                    .card
                    .static_ability_groups()
                    .iter()
                    .any(|group| group.fragments.iter().any(applies))
                    && world.fragment_available(id, applies)
            }))
}

/// An entry replacement observes the current attacking creatures and the
/// prospective entrant; simultaneous entrants do not become providers.
pub(super) fn controlled_creature_attacking_entry_sources<
    W: ability_world::CharacteristicWorld + ?Sized,
>(
    world: &W,
    controller: Player,
    kinds: u16,
) -> Vec<ObjectRef> {
    use crate::cards::StaticAbilityFragment;
    if kinds & 1 == 0
        || kinds & crate::cards::BATTLE_KIND != 0
        || !world.game().attacking_return_combat(controller)
        || !world.game().state.attackers.iter().any(|attacker| {
            let object = world.object(attacker.card);
            object.zone == Zone::Battlefield
                && object.controller == controller
                && world.kinds(attacker.card) & 1 != 0
        })
    {
        return Vec::new();
    }
    world
        .static_sources()
        .iter()
        .copied()
        .filter(|&id| {
            let source = world.object(id);
            source.zone == Zone::Battlefield
                && source.controller == controller
                && world
                    .definition(id)
                    .static_ability_groups()
                    .iter()
                    .any(|group| {
                        group.fragments.iter().any(|fragment| {
                            matches!(
                                fragment,
                                StaticAbilityFragment::ControlledCreatureEntryTappedAttacking
                            )
                        })
                    })
                && world.fragment_available(id, |fragment| {
                    matches!(
                        fragment,
                        StaticAbilityFragment::ControlledCreatureEntryTappedAttacking
                    )
                })
        })
        .map(|id| world.reference(id))
        .collect()
}

/// The exact spell or copied spell stays the public identity of its resolved effect.
pub(super) fn turn_land_tap_effects<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    controller: Player,
    kinds: u16,
) -> impl Iterator<Item = EntryTapEffect> + '_ {
    world
        .roles()
        .filter(move |_| kinds & 2 != 0)
        .and_then(|roles| roles.land_entry_tap_sources.as_deref())
        .into_iter()
        .flatten()
        .filter_map(move |&(player, source)| {
            (controller == player).then_some(EntryTapEffect {
                source,
                intrinsic: false,
                kind: EntryTapKind::Tapped,
            })
        })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn entry_tap_effects(&self, movement: &entries::EntryMove) -> Vec<EntryTapEffect> {
        let subtype_rules = subtype_entry_tap_needed(self);
        let preview = if subtype_rules || movement.requires_characteristic_preview(self) {
            self.ghost_entry_preview(&movement.replacement_preview())
        } else {
            None
        };
        let kinds = preview
            .as_ref()
            .map_or_else(|| movement.entry_kinds(), |view| view.kinds);
        let mut effects = Vec::new();
        for source in controlled_creature_attacking_entry_sources(self, movement.controller, kinds)
        {
            effects.push(EntryTapEffect {
                source,
                intrinsic: false,
                kind: EntryTapKind::Tapped,
            });
        }
        for &id in &self.state.static_sources {
            let source = &self.state.objects[id as usize];
            if source.zone == Zone::Battlefield
                && source.controller == movement.controller
                && source.card.controlled_entry_untapped() & kinds != 0
                && self.continuous_fragment_available(id, |fragment| {
                    matches!(
                        fragment,
                        crate::cards::StaticAbilityFragment::ControlledEntryUntapped(_)
                    )
                })
            {
                effects.push(EntryTapEffect {
                    source: self.object_ref(id),
                    intrinsic: false,
                    kind: EntryTapKind::Untapped,
                });
            }
        }
        effects.extend(turn_land_tap_effects(self, movement.controller, kinds));
        // Preserve the fast path when no ordered replacement applies.
        if !subtype_rules
            && effects.is_empty()
            && !matches!(
                movement.intrinsic_entry_tapped(),
                EntryTapped::UnlessBehold(_)
                    | EntryTapped::UnlessRevealOrControlSubtype(_)
                    | EntryTapped::UnlessRevealEitherSubtype(..)
            )
        {
            return effects;
        }
        for &id in &self.state.static_sources {
            if external_tap_provider(
                self,
                id,
                movement.controller,
                kinds,
                movement.before.card.is_basic_land(),
                movement.entry_snow(preview.as_ref()),
            ) || (subtype_rules
                && preview
                    .as_ref()
                    .is_some_and(|view| subtype_entry_tap_provider(self, id, Some(view))))
            {
                effects.push(EntryTapEffect {
                    source: self.object_ref(id),
                    intrinsic: false,
                    kind: EntryTapKind::Tapped,
                });
            }
        }
        effects
    }
    pub(super) fn advance_entry_tap_effects(&mut self) -> bool {
        loop {
            let batch = self.state.entry_batch.as_ref().or_rollback("entry batch");
            let Some(event) = batch.tap_events.get(batch.tap_next) else {
                return false;
            };
            // Recheck for every event: advancing the previous event can expose
            // another land that must choose its type before its tap replacements.
            if !batch.copying
                && batch.moves[event.index].choice.is_none()
                && batch.moves[event.index].intrinsic_entry_choice()
                    == Some(EntryChoiceKind::BasicLandType)
            {
                self.state.pending = Pending::EntryValue {
                    player: batch.moves[event.index].controller,
                };
                return true;
            }
            let player = batch.moves[event.index].controller;
            if let Some(rule) = event.reveal {
                if !batch.copying
                    && matches!(rule, EntryReveal::Behold(_))
                    && self.entry_behold_candidates().is_empty()
                {
                    self.choose_entry_behold(None);
                    continue;
                }
                self.state.pending = Pending::EntryBehold { player };
                return true;
            }
            if event.payment.is_some() {
                if self.can_pay_entry_life() {
                    self.state.pending = Pending::EntryLife { player };
                    return true;
                }
                self.finish_entry_tap_payment(false);
                continue;
            }
            if event.effects.is_empty() {
                self.state
                    .entry_batch
                    .as_mut()
                    .or_rollback("entry batch")
                    .tap_next += 1;
                continue;
            }
            // Identical fixed replacements commute; there is no meaningful order
            // choice. A payment always remains a real separate choice.
            let first = event.effects[0];
            let commute = !matches!(
                first.kind,
                EntryTapKind::PayLife(_) | EntryTapKind::Behold(_)
            ) && event.effects.iter().all(|effect| effect.kind == first.kind);
            if event.effects.len() == 1 || commute {
                self.choose_entry_tap_effect(first.source, first.intrinsic);
                continue;
            }
            self.state.pending = Pending::EntryReplacement { player };
            return true;
        }
    }
    pub(super) fn entry_tap_candidates(&self) -> Vec<EntryTapEffect> {
        let batch = self.state.entry_batch.as_ref().or_rollback("entry batch");
        batch.tap_events[batch.tap_next].effects.to_vec()
    }
    pub(super) fn choose_entry_tap_effect(&mut self, source: ObjectRef, intrinsic: bool) {
        let batch = self.state.entry_batch.as_mut().or_rollback("entry batch");
        let event = &mut batch.tap_events[batch.tap_next];
        let i = event
            .effects
            .iter()
            .position(|effect| effect.source == source && effect.intrinsic == intrinsic)
            .or_rollback("validated entry replacement");
        // Removal records once-per-event use independently of source incarnation
        // changes. No permanent moves or priority intervenes during this batch.
        let effect = event.effects.remove(i);
        match effect.kind {
            EntryTapKind::Tapped => batch.moves[event.index].tapped = true,
            EntryTapKind::Untapped => batch.moves[event.index].tapped = false,
            EntryTapKind::PayLife(cost) => event.payment = Some(cost),
            EntryTapKind::Behold(s) => event.reveal = Some(EntryReveal::Behold(s)),
            EntryTapKind::RevealOrControl(s) => {
                event.reveal = Some(EntryReveal::RevealOrControl(s))
            }
            EntryTapKind::RevealEitherSubtype(a, b) => {
                event.reveal = Some(EntryReveal::RevealEitherSubtype(a, b))
            }
        }
    }
    pub(super) fn entry_behold_candidates(&self) -> Vec<ObjectRef> {
        let batch = self.state.entry_batch.as_ref().or_rollback("entry batch");
        let event = &batch.tap_events[batch.tap_next];
        event
            .reveal
            .or_rollback("entry reveal choice")
            .options(self, &batch.moves[event.index], &batch.moves)
            .0
    }
    pub(super) fn choose_entry_behold(&mut self, object: Option<ObjectRef>) {
        if let Some(reference) = object {
            assert!(self.entry_behold_candidates().contains(&reference));
            if self.state.objects[reference.card as usize].zone == Zone::Hand {
                self.remember_public_hand(reference);
            }
        }
        let batch = self.state.entry_batch.as_ref().or_rollback("entry batch");
        let event = &batch.tap_events[batch.tap_next];
        let rule = event.reveal.or_rollback("entry reveal");
        let satisfied = object.is_some()
            || rule
                .options(self, &batch.moves[event.index], &batch.moves)
                .1;
        let batch = self.state.entry_batch.as_mut().or_rollback("entry batch");
        let event = &mut batch.tap_events[batch.tap_next];
        event.reveal = None;
        let movement = &mut batch.moves[event.index];
        if batch.copying {
            movement.early_entry_choice = Some(EarlyEntryChoice::Finished(satisfied));
        } else {
            rule.apply(movement, satisfied);
        }
    }
    pub(super) fn entry_tap_payment(&self) -> Option<(&entries::EntryMove, u32)> {
        let batch = self.state.entry_batch.as_ref()?;
        let event = batch.tap_events.get(batch.tap_next)?;
        Some((&batch.moves[event.index], event.payment?))
    }
    pub(super) fn finish_entry_tap_payment(&mut self, pay: bool) -> bool {
        let Some((movement, cost)) = self.entry_tap_payment() else {
            return false;
        };
        let player = movement.controller;
        let batch = self.state.entry_batch.as_mut().or_rollback("entry batch");
        let event = &mut batch.tap_events[batch.tap_next];
        event.payment = None;
        let movement = &mut batch.moves[event.index];
        movement.life_paid = Some(pay);
        if batch.copying {
            movement.early_entry_choice = Some(EarlyEntryChoice::Finished(pay));
        }
        if !pay {
            movement.tapped = true;
        }
        if pay {
            self.pay_life(player, i128::from(cost));
        }
        true
    }
    pub(super) fn entry_tap_view(&self, viewer: Player) -> Option<EntryTapView> {
        if !matches!(self.state.pending, Pending::EntryReplacement { .. }) {
            return None;
        }
        let batch = self.state.entry_batch.as_ref()?;
        let event = batch.tap_events.get(batch.tap_next)?;
        let movement = &batch.moves[event.index];
        if !entries::visible_mask(
            movement,
            self.information_mask(viewer),
            &self.state.known_hand,
        ) {
            return None;
        }
        Some(EntryTapView {
            object: movement.before.reference,
            card: movement.before.card,
            tapped: movement.tapped,
            effects: event.effects.to_vec(),
        })
    }
}

/// The incoming object cannot count itself, including during a projected move.
pub(super) fn below_subtype_count<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    ids: impl Iterator<Item = CardId>,
    entrant: CardId,
    controller: Player,
    subtype: &str,
    minimum: u16,
) -> bool {
    ids.filter(|&id| {
        let object = world.object(id);
        id != entrant
            && object.zone == Zone::Battlefield
            && object.controller == controller
            && world.subtypes(id).has(object.card, subtype)
    })
    .take(usize::from(minimum))
    .count()
        < usize::from(minimum)
}
