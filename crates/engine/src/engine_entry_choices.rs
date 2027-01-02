//! As-entry choices, owned by exact incarnation and shared by search branches.
use super::ability_world::CharacteristicWorld;
use super::*;
use crate::cards::{ChoiceColor, ChosenModifier};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ChoiceRow {
    pub object: ObjectRef,
    pub value: EntryChoiceValue,
    pub origin: Option<u64>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) type Rows = Option<SharedVec<ChoiceRow>>;

pub(super) fn sample_entry_number(rng: &mut Rng, minimum: u16, maximum: u16) -> EntryChoiceValue {
    let offset = rng.below(u64::from(maximum - minimum) + 1);
    EntryChoiceValue::Number(minimum + offset as u16)
}

impl entries::EntryMove {
    pub(super) fn set_entry_choice(&mut self, value: EntryChoiceValue) {
        self.choice = Some(value);
        // This same setter is used by ordinary and speculative entries,
        // including a replay of an early choice after copy preparation.
        if let EntryChoiceValue::NamedMode(mode) = value
            && let Some(card) = self.intrinsic_entry_card()
            && let Some(rules) = crate::cards::authored::rules(card)
            && let Some(bundle) = rules.extras.entry_mode_counters.get(usize::from(mode))
        {
            for &kind in *bundle {
                self.counters.add(kind, 1);
            }
        }
        if self.intrinsic_entry_card().is_some_and(Card::read_ahead)
            && let EntryChoiceValue::Number(chapter) = value
        {
            self.counters.add(CounterKind::Lore, u64::from(chapter));
        }
    }
}

/// Carry entry counters from a choice made before the ordinary entry setup.
pub(super) fn reapply_early_value_counters<W: CharacteristicWorld + ?Sized>(
    world: &W,
    movement: &mut entries::EntryMove,
) {
    if movement.early_entry_choice != Some(entry_tap::EarlyEntryChoice::ValueFinished) {
        return;
    }
    let Some(value) = movement.choice else {
        return;
    };
    movement.set_entry_choice(value);
    if let (Some(kind), EntryChoiceValue::CreatureType(typ)) =
        (movement.before.card.chosen_entry_counters(), value)
    {
        let count = (0..world.game().state.objects.len())
            .map(|index| index as CardId)
            .filter(|&id| {
                let object = world.object(id);
                object.zone == Zone::Battlefield
                    && object.controller == movement.controller
                    && world.kinds(id) & 1 != 0
                    && world.subtypes(id).has(world.definition(id), typ.name())
            })
            .count() as u64;
        movement.counters.add(kind, count);
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct EntryChoiceView {
    pub object: ObjectRef,
    pub card: Card,
    pub kind: EntryChoiceKind,
    pub opponent_hand: Option<Vec<ObjectView>>,
    pub selected: Vec<(ObjectRef, EntryChoiceValue)>,
}

impl EntryChoiceView {
    /// Offered creature types printed on the deciding player's main-deck cards
    /// that match this source's mana restriction, in prompt order. Includes
    /// modal spell faces and counts only printed types for changelings.
    /// An empty result means no match or no such restriction. The full legal
    /// menu remains available regardless of the supplied cards.
    pub fn deck_mana_types(
        &self,
        main: impl IntoIterator<Item = Card>,
    ) -> Vec<crate::cards::CreatureType> {
        use crate::cards::{
            CREATURE_KIND, CreatureType, Instruction, KINDRED_KIND, ManaRestriction,
        };

        let Some(names) = self.kind.creature_type_names() else {
            return Vec::new();
        };
        let mut kinds = 0;
        for instruction in self
            .card
            .activations()
            .iter()
            .flat_map(|ability| ability.program)
        {
            let Instruction::AddMana(production) = instruction else {
                continue;
            };
            kinds |= match production.quality().restriction {
                ManaRestriction::ChosenCreatureSpell
                | ManaRestriction::ChosenCreatureSpellOrActivation
                | ManaRestriction::ChosenTypeOrLegendaryCreatureSpell => CREATURE_KIND,
                ManaRestriction::ChosenSubtypeSpellOrActivation => CREATURE_KIND | KINDRED_KIND,
                _ => 0,
            };
        }
        if kinds == 0 {
            return Vec::new();
        }

        let mut types = subtypes::CreatureTypeSet::default();
        for card in main {
            let back = card
                .back_face()
                .filter(|_| !card.transforming_double_face());
            for face in std::iter::once(card).chain(back) {
                if face.kind_mask() & kinds != 0 {
                    types.add_printed(face);
                }
            }
        }
        names
            .iter()
            .filter_map(|name| CreatureType::from_name(name))
            .filter(|&typ| types.contains_type(typ))
            .collect()
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn owned_bytes(rows: &Rows) -> usize {
    rows.as_ref().map_or(0, |r| {
        std::mem::size_of::<Vec<ChoiceRow>>() + r.len() * std::mem::size_of::<ChoiceRow>()
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn other_controlled_creatures<W: CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
    controller: Player,
) -> impl Iterator<Item = ObjectRef> + '_ {
    (0..world.game().state.objects.len())
        .map(move |id| world.reference(id as CardId))
        .filter(move |&object| {
            let creature = world.object(object.card);
            object != source
                && creature.zone == Zone::Battlefield
                && creature.controller == controller
                && world.kinds(object.card) & 1 != 0
        })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn nonland_permanents<W: CharacteristicWorld + ?Sized>(
    world: &W,
    source: ObjectRef,
) -> impl Iterator<Item = ObjectRef> + '_ {
    (0..world.game().state.objects.len())
        .map(move |id| world.reference(id as CardId))
        .filter(move |&object| {
            object != source
                && world.object(object.card).zone == Zone::Battlefield
                && world.kinds(object.card) & 2 == 0
        })
}

pub(super) fn needs_early_object_choice(movement: &entries::EntryMove) -> bool {
    !movement.skipped
        && movement.destination == Zone::Battlefield
        && movement.before.zone != Zone::Battlefield
        && matches!(
            movement.intrinsic_entry_choice(),
            Some(
                EntryChoiceKind::ReturnControlledNonlandForCounter(_)
                    | EntryChoiceKind::PutCounterOnControlledPermanent { .. }
            )
        )
}

pub(super) fn counter_recipient_choices<'a, W: CharacteristicWorld + ?Sized>(
    world: &'a W,
    movement: &entries::EntryMove,
    moves: &[entries::EntryMove],
    kinds: u16,
) -> impl Iterator<Item = ObjectRef> + 'a {
    let reserved = entry_devour::reserved_objects(moves);
    let controller = movement.controller;
    (0..world.game().state.objects.len())
        .map(move |id| world.reference(id as CardId))
        .filter(move |&object| {
            let permanent = world.object(object.card);
            permanent.zone == Zone::Battlefield
                && permanent.controller == controller
                && !reserved.contains(linear::identity(Some(object)))
                && world.kinds(object.card) & kinds != 0
        })
}

pub(super) fn add_entry_return_counter(movement: &mut entries::EntryMove) {
    if movement.destination == Zone::Battlefield
        && let Some(entry_tap::EarlyEntryChoice::ReturnFinished(Some(kind))) =
            movement.early_entry_choice
    {
        movement.counters.add(kind, 1);
    }
}

pub(super) fn controlled_nonland_return_choices<'a, W: CharacteristicWorld + ?Sized>(
    world: &'a W,
    movement: &entries::EntryMove,
    moves: &[entries::EntryMove],
) -> impl Iterator<Item = ObjectRef> + 'a {
    let reserved = entry_devour::reserved_objects(moves);
    let controller = movement.controller;
    (0..world.game().state.objects.len())
        .map(move |id| world.reference(id as CardId))
        .filter(move |&object| {
            let permanent = world.object(object.card);
            permanent.zone == Zone::Battlefield
                && permanent.controller == controller
                && !reserved.contains(linear::identity(Some(object)))
                && world.kinds(object.card) & 2 == 0
                && !world.zone_move_prevented(object, Zone::Hand)
        })
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    #[cfg(feature = "test-support")]
    pub(super) fn entry_value(&self, object: ObjectRef) -> Option<EntryChoiceValue> {
        CharacteristicWorld::entry_value(self, object)
    }
    pub(super) fn set_entry_value(&mut self, object: ObjectRef, value: EntryChoiceValue) {
        self.clear_entry_value(object);
        let origin = self.copy_ability_origin(object);
        self.state
            .entry_values
            .get_or_insert_with(Default::default)
            .push(ChoiceRow {
                object,
                value,
                origin,
            });
    }
    pub(super) fn clear_entry_value(&mut self, object: ObjectRef) {
        // Do not detach a shared buffer for unrelated ordinary zone moves.
        if !self
            .state
            .entry_values
            .as_ref()
            .is_some_and(|r| r.iter().any(|r| r.object == object))
        {
            return;
        }
        let rows = self.state.entry_values.as_mut().or_rollback("entry values");
        rows.retain(|row| row.object != object);
        if rows.is_empty() {
            self.state.entry_values = None;
        }
    }
    fn apply_random_entry_value(&mut self, index: usize) -> bool {
        let Some(EntryChoiceKind::RandomNumberRange { minimum, maximum }) = self
            .state
            .entry_batch
            .as_ref()
            .or_rollback("entry batch")
            .moves[index]
            .intrinsic_entry_choice()
        else {
            return false;
        };
        let value = sample_entry_number(&mut self.state.rng, minimum, maximum);
        self.choose_entry_value(value);
        true
    }

    pub(super) fn offer_entry_value(&mut self, index: usize) -> bool {
        if self.apply_random_entry_value(index) {
            return false;
        }
        let movement = &self
            .state
            .entry_batch
            .as_ref()
            .or_rollback("entry batch")
            .moves[index];
        let player = movement.controller;
        if movement.intrinsic_entry_choice()
            == Some(EntryChoiceKind::NonlandNameFromRevealedOpponentHand)
        {
            let hand = self.exact_hand(player.other());
            self.remember_public_hand_batch(&hand);
            if self.revealed_nonland_entry_names(player).next().is_none() {
                self.state
                    .entry_batch
                    .as_mut()
                    .or_rollback("entry batch")
                    .moves[index]
                    .early_entry_choice = Some(entry_tap::EarlyEntryChoice::ValueFinished);
                return false;
            }
        }
        self.state.pending = Pending::EntryValue { player };
        true
    }

    fn revealed_nonland_entry_names(
        &self,
        controller: Player,
    ) -> impl Iterator<Item = crate::CardName> + '_ {
        let mut seen = std::collections::HashSet::new();
        self.state
            .known_hand
            .iter()
            .copied()
            .flat_map(move |object| {
                let card = &self.state.objects[object.card as usize];
                if card.zone != Zone::Hand
                    || card.owner != controller.other()
                    || card.generation != object.generation
                    || !card.is_card()
                {
                    return [None, None];
                }
                if let Some(halves) = card
                    .card
                    .split_faces()
                    .or_else(|| card.card.room().map(|room| room.halves))
                {
                    return halves.map(Some);
                }
                [Some(card.card.front_face()), None]
            })
            .flatten()
            .filter(|card| !card.is_land())
            .filter_map(|card| crate::CardName::from_name(card.name()))
            .filter(move |&name| seen.insert(name))
    }

    pub(super) fn is_attachment_copy_donor(&self, object: ObjectRef) -> bool {
        self.state
            .objects
            .get(object.card as usize)
            .is_some_and(|row| {
                row.zone == Zone::Battlefield
                    && row.generation == object.generation
                    && self.current_kinds(object.card) & 1 != 0
            })
    }

    pub(super) fn attachment_copy_donors(&self) -> impl Iterator<Item = ObjectRef> + '_ {
        self.state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, row)| {
                if row.zone != Zone::Battlefield {
                    return None;
                }
                let object = self.object_ref(id as CardId);
                self.is_attachment_copy_donor(object).then_some(object)
            })
    }

    pub(super) fn visit_entry_values(
        &self,
        proposed: Option<&Action>,
        mut emit: impl FnMut(EntryChoiceValue) -> bool,
    ) -> bool {
        if let Pending::CardName { kind, .. } = self.state.pending {
            if let Some(&Action::ChooseEntryValue { value }) = proposed {
                return kind.matches(value) && emit(value);
            }
            if kind == EntryChoiceKind::ArtifactCardName {
                return crate::CardName::artifacts()
                    .any(|name| emit(EntryChoiceValue::CardName(name)));
            }
            if kind == EntryChoiceKind::CreatureCardName {
                return crate::CardName::creatures()
                    .any(|name| emit(EntryChoiceValue::CardName(name)));
            }
            return crate::CardName::all()
                .map(EntryChoiceValue::CardName)
                .filter(|&value| kind.matches(value))
                .any(emit);
        }
        if matches!(self.state.pending, Pending::LandCardName { .. }) {
            return crate::CardName::lands().any(|name| emit(EntryChoiceValue::CardName(name)));
        }
        let Some(batch) = self.state.entry_batch.as_ref() else {
            return false;
        };
        let movement = &batch.moves[match self.current_entry_value_index() {
            Some(value) => value,
            None => return false,
        }];
        match match movement.before.card.entry_choice() {
            Some(value) => value,
            None => return false,
        } {
            EntryChoiceKind::NamedModes(names) => names.iter().enumerate().any(|(index, _)| {
                emit(EntryChoiceValue::NamedMode(
                    u16::try_from(index).capacity("bounded entry modes"),
                ))
            }),
            EntryChoiceKind::RandomNumberRange { .. } => unreachable!("automatic entry choice"),
            EntryChoiceKind::NumberRange { minimum, maximum } => {
                (minimum..=maximum).any(|number| emit(EntryChoiceValue::Number(number)))
            }
            EntryChoiceKind::LandCardName => {
                crate::CardName::lands().any(|name| emit(EntryChoiceValue::CardName(name)))
            }
            EntryChoiceKind::NonbasicLandCardName => crate::CardName::lands()
                .filter(|name| !name.is_basic_land())
                .any(|name| emit(EntryChoiceValue::CardName(name))),
            kind @ (EntryChoiceKind::NonlandCardName
            | EntryChoiceKind::NonbasicCardName
            | EntryChoiceKind::NonartifactNonlandCardName
            | EntryChoiceKind::NoncreatureNonlandCardName) => {
                if let Some(&Action::ChooseEntryValue { value }) = proposed {
                    return kind.matches(value) && emit(value);
                }
                crate::CardName::all()
                    .map(EntryChoiceValue::CardName)
                    .filter(|&value| kind.matches(value))
                    .any(emit)
            }
            EntryChoiceKind::ArtifactCardName => {
                if let Some(&Action::ChooseEntryValue { value }) = proposed {
                    return EntryChoiceKind::ArtifactCardName.matches(value) && emit(value);
                }
                crate::CardName::artifacts().any(|name| emit(EntryChoiceValue::CardName(name)))
            }
            EntryChoiceKind::CreatureCardName => {
                if let Some(&Action::ChooseEntryValue { value }) = proposed {
                    return EntryChoiceKind::CreatureCardName.matches(value) && emit(value);
                }
                crate::CardName::creatures().any(|name| emit(EntryChoiceValue::CardName(name)))
            }
            EntryChoiceKind::CardName | EntryChoiceKind::CardNameAfterOpponentHand => {
                crate::CardName::all().any(|name| emit(EntryChoiceValue::CardName(name)))
            }
            EntryChoiceKind::NonlandNameFromRevealedOpponentHand => {
                let mut names = self.revealed_nonland_entry_names(movement.controller);
                if let Some(&Action::ChooseEntryValue {
                    value: EntryChoiceValue::CardName(name),
                }) = proposed
                {
                    return names.any(|revealed| name == revealed)
                        && emit(EntryChoiceValue::CardName(name));
                }
                names.any(|name| emit(EntryChoiceValue::CardName(name)))
            }
            EntryChoiceKind::AnyCardType => crate::cards::CardTypeChoice::all()
                .any(|kind| emit(EntryChoiceValue::AnyCardType(kind))),
            kind @ (EntryChoiceKind::NoncreatureCardTypeAfterOpponentHand
            | EntryChoiceKind::NonlandNoncreatureCardType) => kind
                .card_type_choices()
                .any(|card_type| emit(EntryChoiceValue::CardType(card_type))),
            EntryChoiceKind::ManaValueParity => [ManaValueParity::Odd, ManaValueParity::Even]
                .into_iter()
                .any(|parity| emit(EntryChoiceValue::ManaValueParity(parity))),
            kind @ (EntryChoiceKind::Color | EntryChoiceKind::ColorExcept(_)) => ChoiceColor::ALL
                .into_iter()
                .map(EntryChoiceValue::Color)
                .filter(|&value| kind.matches(value))
                .any(emit),
            EntryChoiceKind::BasicLandType => crate::cards::BasicLandType::ALL
                .into_iter()
                .any(|kind| emit(EntryChoiceValue::BasicLandType(kind))),
            EntryChoiceKind::PlaneswalkerType => crate::cards::PlaneswalkerType::all()
                .any(|kind| emit(EntryChoiceValue::PlaneswalkerType(kind))),
            EntryChoiceKind::OtherControlledCreature => {
                other_controlled_creatures(self, movement.before.reference, movement.controller)
                    .any(|creature| emit(EntryChoiceValue::Object(creature)))
            }
            EntryChoiceKind::CopyCreatureForAttachment => match proposed {
                Some(Action::ChooseEntryValue {
                    value: EntryChoiceValue::Object(object),
                }) => {
                    self.is_attachment_copy_donor(*object)
                        && emit(EntryChoiceValue::Object(*object))
                }
                Some(_) => false,
                None => self
                    .attachment_copy_donors()
                    .any(|object| emit(EntryChoiceValue::Object(object))),
            },
            EntryChoiceKind::ReturnControlledNonlandForCounter(_) => {
                emit(EntryChoiceValue::Declined)
                    || controlled_nonland_return_choices(self, movement, &batch.moves)
                        .any(|object| emit(EntryChoiceValue::Object(object)))
            }
            EntryChoiceKind::PutCounterOnControlledPermanent { kinds, .. } => {
                counter_recipient_choices(self, movement, &batch.moves, kinds)
                    .any(|object| emit(EntryChoiceValue::Object(object)))
            }
            EntryChoiceKind::OptionalNonlandPermanent => {
                emit(EntryChoiceValue::Declined)
                    || nonland_permanents(self, movement.before.reference)
                        .any(|object| emit(EntryChoiceValue::Object(object)))
            }
            kind @ (EntryChoiceKind::CreatureType | EntryChoiceKind::CreatureTypes(_)) => {
                match kind.creature_type_names() {
                    Some(value) => value,
                    None => return false,
                }
                .iter()
                .any(|name| {
                    emit(EntryChoiceValue::CreatureType(
                        crate::cards::CreatureType::from_name(name)
                            .or_rollback("visit entry values"),
                    ))
                })
            }
        }
    }
    pub(super) fn choose_entry_value(&mut self, value: EntryChoiceValue) {
        if let Pending::CardName { kind, .. } = self.state.pending {
            assert!(kind.matches(value));
            let EntryChoiceValue::CardName(name) = value else {
                unreachable!("legal card name choice")
            };
            self.state.active_resolution_mut().chosen_card_name = Some(name);
            self.run_program();
            return;
        }
        if matches!(self.state.pending, Pending::LandCardName { .. }) {
            assert!(EntryChoiceKind::LandCardName.matches(value));
            let source = self
                .state
                .resolving
                .as_ref()
                .and_then(|r| r.item.source)
                .map(|s| s.object);
            if let Some(source) = source
                && self.on_battlefield(source.card)
                && self.object_ref(source.card) == source
            {
                self.set_entry_value(source, value);
            }
            self.run_program();
            return;
        }
        let batch = self.state.entry_batch.as_ref().or_rollback("entry batch");
        let index = self
            .current_entry_value_index()
            .or_rollback("current entry value index");
        let movement = &batch.moves[index];
        let kind = movement
            .before
            .card
            .entry_choice()
            .or_rollback("entry choice");
        assert!(kind.matches(value));
        if let EntryChoiceKind::ReturnControlledNonlandForCounter(counter) = kind {
            self.choose_entry_return(index, value, counter);
            return;
        }
        if let EntryChoiceKind::PutCounterOnControlledPermanent { kinds, counter } = kind {
            let EntryChoiceValue::Object(recipient) = value else {
                unreachable!("entry counter recipient")
            };
            assert!(
                counter_recipient_choices(self, movement, &batch.moves, kinds)
                    .any(|candidate| candidate == recipient)
            );
            let player = movement.controller;
            self.state
                .entry_batch
                .as_mut()
                .or_rollback("entry batch")
                .moves[index]
                .early_entry_choice = Some(entry_tap::EarlyEntryChoice::ValueFinished);
            self.place_entry_replacement_counter(recipient, counter, player);
            return;
        }
        let mut attachment_copy = None;
        if let EntryChoiceValue::Object(chosen) = value {
            assert!(match kind {
                EntryChoiceKind::CopyCreatureForAttachment => self.is_attachment_copy_donor(chosen),
                EntryChoiceKind::OtherControlledCreature =>
                    other_controlled_creatures(self, movement.before.reference, movement.controller)
                        .any(|candidate| candidate == chosen),
                EntryChoiceKind::OptionalNonlandPermanent =>
                    nonland_permanents(self, movement.before.reference)
                        .any(|object| object == chosen),
                _ => unreachable!("object entry choice"),
            });
            if kind == EntryChoiceKind::CopyCreatureForAttachment {
                attachment_copy = Some(Box::new(self.copiable_recipe(chosen)));
            }
        }
        let counter = movement.before.card.chosen_entry_counters();
        let count = if let EntryChoiceValue::CreatureType(typ) = value {
            self.state
                .objects
                .iter()
                .enumerate()
                .filter(|(id, o)| {
                    o.zone == Zone::Battlefield
                        && o.controller == movement.controller
                        && self.current_kinds(*id as CardId) & 1 != 0
                        && self.has_subtype(*id as CardId, typ.name())
                })
                .count() as u64
        } else {
            0
        };
        let batch = self.state.entry_batch.as_mut().or_rollback("entry batch");
        batch.moves[index].set_entry_choice(value);
        batch.moves[index].attachment_copy = attachment_copy;
        if batch.copying {
            batch.moves[index].early_entry_choice =
                Some(entry_tap::EarlyEntryChoice::ValueFinished);
        }
        if let Some(kind) = counter {
            batch.moves[index].counters.add(kind, count);
        }
        if batch.moves[index].counters.has_any() && !batch.counter_order.contains(&index) {
            let key = |i: usize| (batch.moves[i].controller != self.state.active, i);
            let position = batch
                .counter_order
                .partition_point(|&i| key(i) < key(index));
            batch.counter_order.insert(position, index);
        }
    }
    fn choose_entry_return(&mut self, index: usize, value: EntryChoiceValue, kind: CounterKind) {
        let mut batch = self
            .state
            .entry_batch
            .take()
            .or_rollback("entry return batch");
        let counter = if let EntryChoiceValue::Object(object) = value {
            // Rule 118.11 preserves payment if a replacement redirects the move.
            let event = self.move_object(object.card, Zone::Hand);
            assert_eq!(event.before.reference, object, "exact entry return");
            Some(kind)
        } else {
            None
        };
        batch.moves[index].early_entry_choice =
            Some(entry_tap::EarlyEntryChoice::ReturnFinished(counter));
        self.resume_entry_after_nested(batch);
    }

    pub(super) fn entry_choice_view(&self, viewer: Player) -> Option<EntryChoiceView> {
        if let Pending::CardName { kind, .. } = self.state.pending {
            let source = self.state.resolving.as_ref()?.item.source?;
            return Some(EntryChoiceView {
                object: source.object,
                card: source.card,
                kind,
                opponent_hand: None,
                selected: Vec::new(),
            });
        }
        if matches!(self.state.pending, Pending::LandCardName { .. }) {
            let item = &self.state.resolving.as_ref()?.item;
            let source = item.source?;
            return Some(EntryChoiceView {
                object: source.object,
                card: source.card,
                kind: EntryChoiceKind::LandCardName,
                opponent_hand: None,
                selected: Vec::new(),
            });
        }
        if !matches!(self.state.pending, Pending::EntryValue { .. }) {
            return None;
        }
        let batch = self.state.entry_batch.as_ref()?;
        let movement = &batch.moves[self.current_entry_value_index()?];
        let visible =
            entries::batch_visibility(self.information_mask(viewer), &self.state.known_hand);
        if !visible(movement) {
            return None;
        }
        let kind = movement.before.card.entry_choice()?;
        Some(EntryChoiceView {
            object: movement.before.reference,
            card: movement.before.card,
            kind,
            opponent_hand: ((self.shares_information(viewer, movement.controller)
                && kind.looks_at_opponent_hand())
                || kind == EntryChoiceKind::NonlandNameFromRevealedOpponentHand)
                .then(|| {
                    self.state
                        .objects
                        .iter()
                        .enumerate()
                        .filter(|(_, o)| {
                            o.zone == Zone::Hand
                                && o.is_card()
                                && o.owner == movement.controller.other()
                        })
                        .map(|(id, _)| self.object_view(id as CardId))
                        .collect()
                }),
            selected: batch
                .moves
                .iter()
                .filter(|m| visible(m))
                .filter_map(|m| Some((m.before.reference, m.choice?)))
                .collect(),
        })
    }
}
/// Shared earlier-characteristic matching. It never derives stats recursively.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn modifier_bonus<W: CharacteristicWorld + ?Sized>(
    world: &W,
    row: &ChoiceRow,
    target: CardId,
    modifier: ChosenModifier,
) -> Stats {
    let source = row.object.card;
    let provider = world.object(source);
    let object = world.object(target);
    if !world.printed_abilities_available(source)
        || object.zone != Zone::Battlefield
        || provider.controller != object.controller
        || world.kinds(target) & 1 == 0
        || (modifier.other && source == target)
    {
        return Stats::default();
    }
    let matches = match (modifier.kind, row.value) {
        (EntryChoiceKind::Color, EntryChoiceValue::Color(c)) => {
            world.colors(target) & (1 << c.index()) != 0
        }
        (EntryChoiceKind::CreatureType, EntryChoiceValue::CreatureType(t)) => {
            world.subtypes(target).has(object.card, t.name())
        }
        _ => false,
    };
    if !matches {
        return Stats::default();
    }
    let amount = modifier
        .source_counter
        .map_or(1, |kind| i128::from(world.counter_count(source, kind)));
    Stats {
        power: modifier
            .stats
            .power
            .checked_mul(amount)
            .capacity("chosen power exhausted"),
        toughness: modifier
            .stats
            .toughness
            .checked_mul(amount)
            .capacity("chosen toughness exhausted"),
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl<W: CharacteristicWorld + ?Sized> super::characteristic_query::CharacteristicQuery<'_, W> {
    pub(super) fn chosen_bonus(&self, target: CardId) -> Stats {
        let mut result = Stats::default();
        for row in self.chosen_stat_sources() {
            let source = row.object.card;
            for fragment in self.object(source).card.static_fragments() {
                use crate::cards::StaticAbilityFragment::{
                    ChosenModifier, EntryChosenPermanentBonus,
                };
                match *fragment {
                    ChosenModifier(modifier)
                        if self.continuous_fragment_available(
                            source,
                            |candidate| matches!(candidate, ChosenModifier(m) if *m == modifier),
                        ) =>
                    {
                        result += modifier_bonus(self, row, target, modifier);
                    }
                    EntryChosenPermanentBonus(stats)
                        if self.object(target).zone == Zone::Battlefield
                            && row.value == EntryChoiceValue::Object(self.object_ref(target))
                            && self.continuous_fragment_available(source, |candidate| {
                                std::ptr::eq(candidate, fragment)
                            }) =>
                    {
                        result += stats;
                    }
                    _ => {}
                }
            }
        }
        result
    }
}

/// Indexed by the actual or projected board that owns these entry choices.
/// Ordinary naming locks exempt mana abilities. Revoker's prohibition also
/// applies when an ability is used to fund another cost.
#[derive(Default)]
pub(super) struct ActivationLocks {
    all: std::collections::HashSet<&'static str>,
    nonmana: std::collections::HashSet<&'static str>,
}

impl ActivationLocks {
    pub(super) fn collect<W: CharacteristicWorld + ?Sized>(world: &W) -> Self {
        use crate::cards::StaticAbilityFragment::NamedActivationsProhibited;
        let mut locks = Self::default();
        for row in world.entry_values() {
            let EntryChoiceValue::CardName(chosen) = row.value else {
                continue;
            };
            let id = row.object.card;
            if world.object(id).zone != Zone::Battlefield
                || world.reference(id) != row.object
                || world.ability_origin(id) != row.origin
            {
                continue;
            }
            let card = world.definition(id);
            let all = |fragment: &crate::cards::StaticAbilityFragment| {
                matches!(fragment, NamedActivationsProhibited)
            };
            if card.static_fragments().any(all) && world.fragment_available(id, all) {
                locks.all.extend(linear::name_keys(chosen.as_str()));
            } else if card.named_activation_lock() && world.printed_abilities_available(id) {
                locks.nonmana.extend(linear::name_keys(chosen.as_str()));
            }
        }
        locks
    }

    pub(super) fn prohibits_all<W: CharacteristicWorld + ?Sized>(
        &self,
        world: &W,
        id: CardId,
    ) -> bool {
        !self.all.is_empty()
            && world.any_rules_name(id, |name| {
                linear::name_keys(name).any(|key| self.all.contains(key))
            })
    }

    fn prohibits_nonmana(&self, name: &'static str) -> bool {
        linear::name_keys(name).any(|key| self.all.contains(key) || self.nonmana.contains(key))
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn named_activation_prohibited(&self, id: CardId) -> bool {
        if self.entry_rows().is_none() {
            return false;
        }
        let locks = ability_evaluation::activation_locks(self);
        (!locks.all.is_empty() || !locks.nonmana.is_empty())
            && self.any_rules_name(id, |name| locks.prohibits_nonmana(name))
    }
    #[cfg(feature = "test-support")]
    pub(super) fn named_activation_prohibited_for_name(&self, name: &'static str) -> bool {
        ability_evaluation::activation_locks(self).prohibits_nonmana(name)
    }
}
