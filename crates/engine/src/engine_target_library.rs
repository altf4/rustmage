//! Exact library destinations suspended inside the owned resolution.
use super::ability_world::CharacteristicWorld;
use super::*;
use crate::cards::TriggerObject;
use crate::cards::{LibraryPosition, OwnerLibraryChoice};

fn destination_at(position: LibraryPosition) -> LibraryDestination {
    match position {
        LibraryPosition::TOP => LibraryDestination::Top,
        LibraryPosition::FromTop(0) => unreachable!("library positions are one-based"),
        LibraryPosition::FromTop(n) => LibraryDestination::NthFromTop(u32::from(n)),
        LibraryPosition::Bottom => LibraryDestination::Bottom,
    }
}

/// The two public records have independent lifetimes. Keep their storage
/// outside the common state until a spell actually records a destination.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct LibraryMovementHistory {
    pub(super) target: Option<TargetLibraryMovement>,
    pub(super) attackers: Option<SharedVec<(ObjectRef, LibraryDestination)>>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum LibraryChoiceSubject {
    Targets(legality_work::Rows<BoundTarget>),
    /// One representative exact arrival for an untargeted source departure.
    DepartedSource(ObjectRef),
    Attackers(Box<AttackerPlacement>),
}

// Public destinations in APNAP order, then the owners' private orders.
// Each pair of piles contains the top followed by the bottom, highest card first.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct AttackerPlacement {
    attackers: legality_work::Rows<ObjectRef>,
    placed: usize,
    remaining: [legality_work::Rows<ObjectRef>; 4],
    ordered: [legality_work::Rows<ObjectRef>; 4],
    pile: usize,
}

impl AttackerPlacement {
    fn next(&self) -> Option<ObjectRef> {
        self.attackers
            .get(self.placed)
            .copied()
            .or_else(|| self.remaining.get(self.pile)?.first().copied())
    }

    fn ordering(&self) -> Option<LibraryDestination> {
        (self.placed == self.attackers.len() && self.pile < 4).then_some(
            if self.pile.is_multiple_of(2) {
                LibraryDestination::Top
            } else {
                LibraryDestination::Bottom
            },
        )
    }

    fn advance(&mut self) {
        if self.placed != self.attackers.len() {
            return;
        }
        while self.pile < 4 && self.remaining[self.pile].len() < 2 {
            if let Some(last) = self.remaining[self.pile].pop_last() {
                self.ordered[self.pile].push(last);
            }
            self.pile += 1;
        }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TargetLibraryChoice {
    pub source: ObjectRef,
    pub controller: Player,
    pub choice: OwnerLibraryChoice,
    pub subject: LibraryChoiceSubject,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl TargetLibraryChoice {
    pub(super) fn library_choice_object(&self) -> Option<ObjectRef> {
        match &self.subject {
            LibraryChoiceSubject::Targets(targets) => targets.first()?.object,
            LibraryChoiceSubject::DepartedSource(object) => Some(*object),
            LibraryChoiceSubject::Attackers(group) => group.next(),
        }
    }

    fn first_target(&self) -> Option<BoundTarget> {
        match &self.subject {
            LibraryChoiceSubject::Targets(targets) => targets.first().copied(),
            LibraryChoiceSubject::DepartedSource(_) | LibraryChoiceSubject::Attackers(_) => None,
        }
    }

    fn remove_first_target(&mut self) {
        let LibraryChoiceSubject::Targets(targets) = &mut self.subject else {
            unreachable!("an untargeted library choice has no target list");
        };
        targets.remove(0);
    }

    pub fn destinations(&self) -> [LibraryDestination; 2] {
        [
            if self.choice == OwnerLibraryChoice::SecondOrBottom {
                LibraryDestination::SecondFromTop
            } else {
                LibraryDestination::Top
            },
            LibraryDestination::Bottom,
        ]
    }
    pub(super) fn visit_destinations(&self, emit: &mut dyn FnMut(Action) -> bool) -> bool {
        if let LibraryChoiceSubject::Attackers(group) = &self.subject
            && let Some(destination) = group.ordering()
        {
            return group.remaining[group.pile].iter().any(|&object| {
                emit(Action::ChooseLibraryDestination {
                    object,
                    destination,
                })
            });
        }
        let object = self
            .library_choice_object()
            .or_rollback("library choice object");
        self.destinations().into_iter().any(|destination| {
            emit(Action::ChooseLibraryDestination {
                object,
                destination,
            })
        })
    }
    pub fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + match &self.subject {
                LibraryChoiceSubject::Targets(targets) => {
                    targets.len() * std::mem::size_of::<BoundTarget>()
                }
                LibraryChoiceSubject::DepartedSource(_) => 0,
                LibraryChoiceSubject::Attackers(group) => {
                    std::mem::size_of::<AttackerPlacement>()
                        + (group.attackers.len()
                            + group
                                .remaining
                                .iter()
                                .chain(&group.ordered)
                                .map(|rows| rows.len())
                                .sum::<usize>())
                            * std::mem::size_of::<ObjectRef>()
                }
            }
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct TargetLibraryView {
    pub source: ObjectRef,
    pub target: ObjectRef,
    pub player: Player,
    /// When present, select the next highest card in the chosen pile.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ordering: Option<LibraryDestination>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ordered: Vec<ObjectRef>,
}
/// The latest public targeted movement, not a claim about current library position.
/// Private looks/reorders and draws never update this historical payload.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct TargetLibraryMovement {
    pub source: ObjectRef,
    pub card: Card,
    pub target_before: ObjectRef,
    pub target_after: ObjectRef,
    pub owner: Player,
    pub destination: LibraryDestination,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn put_death_on_library_bottom(
        &mut self,
        item: &SpellView,
        from: TriggerObject,
    ) -> bool {
        self.put_death_at_library_destination(item, from, LibraryDestination::Bottom)
    }

    fn put_death_at_library_destination(
        &mut self,
        item: &SpellView,
        from: TriggerObject,
        destination: LibraryDestination,
    ) -> bool {
        let (before, merged) = match from {
            TriggerObject::Source => {
                let Some(movement) = item.source_move.as_ref() else {
                    return false;
                };
                (movement.before, movement.merged_after.is_some())
            }
            TriggerObject::Event => {
                let Some(event) = item.event_object.as_ref() else {
                    return false;
                };
                let EventObjectFacts::DepartureQuantities(facts) = &event.facts else {
                    return false;
                };
                (event.object, !facts.merged_arrivals.is_empty())
            }
        };
        let cards = self.surviving_graveyard_arrivals(item, from).collect();
        self.put_departed_components_in_library(before, merged, cards, destination)
    }

    pub(super) fn departed_source_public_cards<'a>(
        &'a self,
        item: &'a SpellView,
    ) -> impl Iterator<Item = CardId> + 'a {
        item.source_move
            .iter()
            .filter(|event| {
                event.origin == Zone::Battlefield
                    && matches!(event.destination, Zone::Graveyard | Zone::Exile)
            })
            .flat_map(|event| event.objects_after())
            .filter_map(|reference| {
                let card = &self.state.objects[reference.card as usize];
                // A replacement can send physical components to exile while
                // the merged permanent's token component dies (CR 731.3c).
                (matches!(card.zone, Zone::Graveyard | Zone::Exile)
                    && card.is_card()
                    && card.generation == reference.generation)
                    .then_some(reference.card)
            })
    }

    pub(super) fn put_departed_source_nth_from_top(&mut self, item: &SpellView, position: u16) {
        assert!(position > 0, "library positions are one-based");
        if let Some(movement) = item.source_move.as_ref() {
            let cards = self.departed_source_public_cards(item).collect();
            self.put_departed_components_in_library(
                movement.before,
                movement.merged_after.is_some(),
                cards,
                LibraryDestination::NthFromTop(u32::from(position)),
            );
        }
    }

    fn put_departed_components_in_library(
        &mut self,
        permanent: ObjectRef,
        merged: bool,
        mut cards: Vec<CardId>,
        destination: LibraryDestination,
    ) -> bool {
        let Some(&first) = cards.first() else {
            return false;
        };
        let owner = self.state.objects[first as usize].owner;
        if cards.len() > 1 && merged {
            cards = self
                .order_merged_components(MergeOrderingChoice {
                    permanent,
                    destination: Zone::Library,
                    player: owner,
                    components: cards.iter().map(|&id| self.object_ref(id)).collect(),
                })
                .into_iter()
                .map(|card| card.card)
                .collect();
        } else if let &[first, second] = cards.as_slice() {
            // A single melded permanent can yield both physical cards. They
            // enter the same library together in their owner's private order.
            let components = [self.object_ref(first), self.object_ref(second)];
            let chosen = self.order_meld_components(MeldOrderingChoice {
                permanent,
                destination: Zone::Library,
                player: owner,
                components,
                front_cards: [first, second].map(|id| self.state.objects[id as usize].card),
            });
            if chosen == components[1] {
                cards.swap(0, 1);
            }
        }
        let insertion = self
            .library_insertion_index(owner, destination)
            .unwrap_or(self.state.players[owner.index()].library.len());
        let events = self.move_objects_to_library_position(&cards, insertion, true);
        let moved: Vec<_> = events
            .iter()
            .filter(|event| event.moved && event.destination == Zone::Library)
            .map(|event| event.after)
            .collect();
        if let Some(&first) = moved.first()
            && self.top_library_card(owner) == Some(first.card)
        {
            if moved.len() == 1 {
                self.remember_library_top(owner, first);
            } else {
                self.remember_private_library_top(owner, owner, first);
            }
        }
        self.finish_zone_events(&events, &[]);
        // A legal resolution cost was started, including when a replacement
        // changes the movement (CR 118.11–12).
        true
    }
    pub(super) fn valid_library_target(&self, item: &SpellView, bound: BoundTarget) -> bool {
        matches!(
            bound.target,
            Target::Card(_) | Target::Spell(_) | Target::Stack(_)
        ) && bound.object.is_some()
            && self.same_target_object(bound)
            && self
                .target_spec(item)
                .group(bound.group)
                .is_some_and(|spec| self.item_target_matches(item, spec.rule, bound.target))
    }
    pub(super) fn put_ordered_graveyard_cards_in_library(
        &mut self,
        owner: Player,
        cards: &[ObjectRef],
        bottom: bool,
    ) {
        if cards.is_empty() {
            return;
        }
        // Use public card order for the simultaneous movement and its triggers.
        // Only the resulting library order is private (CR 401.4).
        let mut ids: Vec<_> = cards.iter().map(|object| object.card).collect();
        linear::order(&mut ids, |&id| u128::from(id));
        let mut order = legality_work::table(None, self.state.objects.len());
        for (i, r) in cards.iter().enumerate() {
            order[r.card as usize] = Some(i);
        }
        let events = if bottom {
            self.move_objects_to_library_bottom(&ids, true)
        } else {
            self.move_objects_raw(&ids, Zone::Library)
        };
        let mut placed: Vec<_> = events
            .iter()
            .filter(|event| event.moved && event.destination == Zone::Library)
            .map(|event| event.after)
            .collect();
        linear::order(&mut placed, |object| {
            order[object.card as usize].map_or(0, |index| index as u128 + 1)
        });
        if let Some(&first) = placed.first() {
            let library = &mut self.state.players[owner.index()].library;
            let mut ordered = placed.iter();
            for id in library
                .iter_mut()
                .rev()
                .filter(|id| order[**id as usize].is_some())
            {
                *id = ordered
                    .next()
                    .or_rollback("successful library arrival")
                    .card;
            }
            if self.top_library_card(owner) == Some(first.card) {
                if placed.len() == 1 {
                    self.remember_library_top(owner, first);
                } else {
                    self.remember_private_library_top(owner, owner, first);
                }
            }
        }
        self.finish_zone_events(&events, &[]);
    }
    pub(super) fn move_target_to_library(
        &mut self,
        source: ObjectRef,
        object: ObjectRef,
        destination: LibraryDestination,
    ) -> bool {
        let card = self.state.objects[object.card as usize].card;
        let Some(event) = self.move_object_to_library_position(object, destination) else {
            return false;
        };
        // Publish only this targeted public movement. Later private looks,
        // rearrangements and draws leave this record alone.
        self.state.library_movements.get_or_insert_default().target = Some(TargetLibraryMovement {
            source,
            card,
            target_before: object,
            target_after: event.after,
            owner: event.before.owner,
            destination,
        });
        true
    }

    pub(super) fn move_object_to_library_position(
        &mut self,
        object: ObjectRef,
        destination: LibraryDestination,
    ) -> Option<ZoneChange> {
        let event = self.request_object_library_move(object, destination);
        (event.moved && event.destination == Zone::Library).then_some(event)
    }

    /// Return the exact movement even when a replacement changes its actual destination.
    pub(super) fn request_object_library_move(
        &mut self,
        object: ObjectRef,
        destination: LibraryDestination,
    ) -> ZoneChange {
        let owner = self.state.objects[object.card as usize].owner;
        let index = self.library_insertion_index(owner, destination);
        let event = self.move_object_to_library_at(object.card, index);
        if event.moved && event.destination == Zone::Library && event.was_card {
            if let Some(first) = event
                .objects_after()
                .next()
                .filter(|_| event.objects_after().count() > 1)
            {
                if self.top_library_card(owner) == Some(first.card) {
                    self.remember_private_library_top(owner, owner, first);
                }
            } else if self.top_library_card(owner) == Some(event.after.card) {
                self.remember_library_top(owner, event.after);
            }
        }
        event
    }

    fn library_insertion_index(
        &self,
        owner: Player,
        destination: LibraryDestination,
    ) -> Option<usize> {
        match destination {
            LibraryDestination::Top | LibraryDestination::NthFromTop(1) => None,
            LibraryDestination::Bottom => Some(0),
            LibraryDestination::SecondFromTop => {
                Some(self.library_card_position(owner, 0).unwrap_or(0))
            }
            LibraryDestination::NthFromTop(n) => {
                assert!(n > 0, "library positions are one-based");
                Some(
                    self.library_card_position(owner, usize::try_from(n - 2).unwrap_or(usize::MAX))
                        .unwrap_or(0),
                )
            }
            _ => unreachable!("a fixed library position"),
        }
    }

    pub(super) fn put_targets_in_library(&mut self, item: &SpellView, position: LibraryPosition) {
        self.put_targets_at_destination(item, destination_at(position));
    }

    pub(super) fn put_targets_beneath_top(&mut self, item: &SpellView, depth: u128) {
        // A library cannot have more entries than the CardId address space.
        let destination = match u32::try_from(depth).ok().and_then(|n| n.checked_add(1)) {
            Some(1) => LibraryDestination::Top,
            Some(position) => LibraryDestination::NthFromTop(position),
            None => LibraryDestination::Bottom,
        };
        self.put_targets_at_destination(item, destination);
    }

    fn put_targets_at_destination(&mut self, item: &SpellView, destination: LibraryDestination) {
        let Some(source) = item.source else { return };
        for &bound in &item.targets {
            if self.valid_library_target(item, bound)
                && let Some(object) = bound.object
            {
                self.move_target_to_library(source.object, object, destination);
            }
        }
    }

    /// A source move has no target and never publishes a target-movement payload.
    pub(super) fn put_source_at_library_position(
        &mut self,
        item: &SpellView,
        origin: Zone,
        position: LibraryPosition,
    ) {
        let Some(source) = item.source else { return };
        if self.object_ref(source.id) != source.object {
            return;
        }
        let object = &self.state.objects[source.id as usize];
        if object.zone != origin || (origin == Zone::Battlefield && !self.on_battlefield(source.id))
        {
            return;
        }
        if origin == Zone::Stack
            && (item.kind != StackKind::Spell || item.is_copy || object.copy_kind != CopyKind::None)
        {
            return;
        }
        self.move_object_to_library_position(source.object, destination_at(position));
    }
    pub(super) fn start_target_library(
        &mut self,
        item: &SpellView,
        choice: OwnerLibraryChoice,
    ) -> bool {
        let targets = item
            .targets
            .iter()
            .copied()
            .filter(|&bound| self.valid_library_target(item, bound))
            .collect::<Vec<_>>();
        if targets.is_empty() {
            return false;
        }
        self.state.active_resolution_mut().target_library = Some(Box::new(TargetLibraryChoice {
            source: item.target_source(),
            controller: item.controller,
            choice,
            subject: LibraryChoiceSubject::Targets(targets.into()),
        }));
        self.advance_target_library()
    }

    pub(super) fn choose_departed_source_library_position(&mut self, item: &SpellView) -> bool {
        let Some(object) = self
            .departed_source_in_graveyard(item)
            .next()
            .map(|id| self.object_ref(id))
        else {
            return false;
        };
        let player = item.controller;
        self.state.active_resolution_mut().target_library = Some(Box::new(TargetLibraryChoice {
            source: item.target_source(),
            controller: player,
            choice: OwnerLibraryChoice::ControllerChoosesTopOrBottom,
            subject: LibraryChoiceSubject::DepartedSource(object),
        }));
        self.state.pending = Pending::TargetLibrary { player };
        true
    }

    fn advance_target_library(&mut self) -> bool {
        loop {
            let r = self.state.active_resolution();
            let f = r.target_library.as_ref().or_rollback("target library");
            let Some(bound) = f.first_target() else {
                self.state.active_resolution_mut().target_library = None;
                return false;
            };
            if self.valid_library_target(&r.item, bound) {
                let player = match f.choice {
                    OwnerLibraryChoice::ControllerChoosesTopOrBottom => f.controller,
                    OwnerLibraryChoice::TopOrBottom
                    | OwnerLibraryChoice::SecondOrBottom
                    | OwnerLibraryChoice::TopOrBottomWithDamage(_) => {
                        self.state.objects[bound.object.or_rollback("object").card as usize].owner
                    }
                };
                self.state.pending = Pending::TargetLibrary { player };
                return true;
            }
            self.state
                .active_resolution_mut()
                .target_library
                .as_mut()
                .or_rollback("target library")
                .remove_first_target();
        }
    }
    pub(super) fn choose_library_destination(
        &mut self,
        object: ObjectRef,
        destination: LibraryDestination,
    ) {
        let r = self.state.active_resolution();
        let selection = r.target_library.as_ref().or_rollback("target library");
        if matches!(selection.subject, LibraryChoiceSubject::Attackers(_)) {
            self.choose_attacker_placement(object, destination);
            return;
        }
        assert_eq!(selection.library_choice_object(), Some(object));
        let Some(bound) = selection.first_target() else {
            let item = r.item.clone();
            self.state.active_resolution_mut().target_library = None;
            self.put_death_at_library_destination(&item, TriggerObject::Source, destination);
            self.run_program();
            return;
        };
        if self.valid_library_target(&r.item, bound) {
            let source = selection.source;
            let choice = selection.choice;
            let item = r.item.clone();
            let owner = self.state.objects[object.card as usize].owner;
            let placed = self.move_target_to_library(source, object, destination);
            if let OwnerLibraryChoice::TopOrBottomWithDamage(amount) = choice
                && destination == LibraryDestination::Top
            {
                if placed {
                    let damage = DamageEvent {
                        source: self.program_damage_source(&item),
                        target: Target::Player(owner),
                        amount: i128::from(amount),
                        combat: false,
                        preventable: true,
                    };
                    self.apply_damage_batch(&[damage]);
                } else if self.object_ref(object.card) == object && self.on_battlefield(object.card)
                {
                    self.move_target_to_library(source, object, LibraryDestination::Bottom);
                }
            }
        }
        self.state
            .active_resolution_mut()
            .target_library
            .as_mut()
            .or_rollback("target library")
            .remove_first_target();
        if !self.advance_target_library() {
            self.run_program();
        }
    }
    pub(super) fn target_library_view(&self, viewer: Player) -> Option<TargetLibraryView> {
        let Pending::TargetLibrary { player } = self.state.pending else {
            return None;
        };
        if self.choice_information_player(viewer) != player {
            return None;
        }
        let f = self.state.resolving.as_ref()?.target_library.as_ref()?;
        let target = f.library_choice_object()?;
        let group = match &f.subject {
            LibraryChoiceSubject::Attackers(group) => Some(group),
            _ => None,
        };
        Some(TargetLibraryView {
            source: f.source,
            target,
            player,
            ordering: group.and_then(|g| g.ordering()),
            ordered: group
                .filter(|g| g.ordering().is_some())
                .map_or_else(Vec::new, |g| g.ordered[g.pile].to_vec()),
        })
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn start_attacker_library_placement(&mut self, item: &SpellView) -> bool {
        let Some(source) = item.source else {
            return false;
        };
        let mut group = AttackerPlacement::default();
        let query = self.characteristic_query();
        for owner in [self.state.active, self.state.active.other()] {
            for attacker in &self.state.attackers {
                let id = attacker.card;
                if self.state.objects[id as usize].owner == owner
                    && self.on_battlefield(id)
                    && query.kinds(id) & crate::cards::CREATURE_KIND != 0
                {
                    group.attackers.push(self.object_ref(id));
                }
            }
        }
        drop(query);
        let Some(first) = group.next() else {
            return false;
        };
        if let Some(history) = &mut self.state.library_movements {
            history.attackers = None;
        }
        self.state.active_resolution_mut().target_library = Some(Box::new(TargetLibraryChoice {
            source: source.object,
            controller: item.controller,
            choice: OwnerLibraryChoice::TopOrBottom,
            subject: LibraryChoiceSubject::Attackers(Box::new(group)),
        }));
        self.state.pending = Pending::TargetLibrary {
            player: self.state.objects[first.card as usize].owner,
        };
        true
    }

    fn choose_attacker_placement(&mut self, object: ObjectRef, destination: LibraryDestination) {
        let mut choice = self
            .state
            .active_resolution_mut()
            .target_library
            .take()
            .or_rollback("attacker library placement");
        let LibraryChoiceSubject::Attackers(group) = &mut choice.subject else {
            unreachable!("attacker placement")
        };
        if let Some(side) = group.ordering() {
            assert_eq!(side, destination);
            let remaining = &mut group.remaining[group.pile];
            let index = remaining
                .iter()
                .position(|&r| r == object)
                .or_rollback("unplaced component");
            group.ordered[group.pile].push(remaining.remove(index));
        } else {
            assert_eq!(group.next(), Some(object));
            let row = &self.state.objects[object.card as usize];
            let pile = usize::from(row.owner != self.state.active) * 2
                + usize::from(destination == LibraryDestination::Bottom);
            self.state
                .library_movements
                .get_or_insert_default()
                .attackers
                .get_or_insert_default()
                .push((object, destination));
            group.placed += 1;
            // Tokens choose destinations too, but only physical cards need
            // private ordering. Split merged and melded objects before ordering.
            let meld = self.melded_permanent(object);
            if let Some(merged) = self.merged_permanent(object) {
                group.remaining[pile].extend(merged.physical_components(meld));
            } else if row.is_card() {
                group.remaining[pile].push(object);
                if let Some(meld) = meld {
                    group.remaining[pile].push(meld.companion);
                }
            }
        }
        group.advance();
        let next = group.next();
        self.state.active_resolution_mut().target_library = Some(choice);
        if let Some(next) = next {
            self.state.pending = Pending::TargetLibrary {
                player: self.state.objects[next.card as usize].owner,
            };
        } else {
            self.commit_attacker_placement();
            self.run_program();
        }
    }

    // Replacements may still send an object to another zone. Only suppress
    // redundant component-order prompts for this exact ordered library move.
    pub(super) fn has_attacker_library_order(&self, object: ObjectRef) -> bool {
        self.state
            .resolving
            .as_ref()
            .and_then(|r| r.target_library.as_ref())
            .is_some_and(|f| {
                matches!(&f.subject, LibraryChoiceSubject::Attackers(group)
                if group.pile == 4 && group.attackers.contains(&object))
            })
    }

    fn commit_attacker_placement(&mut self) {
        let selection = self
            .state
            .active_resolution()
            .target_library
            .as_ref()
            .or_rollback("completed attacker placement");
        let LibraryChoiceSubject::Attackers(group) = &selection.subject else {
            unreachable!("completed attacker placement")
        };
        let ids: Vec<_> = group
            .attackers
            .iter()
            .filter(|r| self.object_ref(r.card) == **r && self.on_battlefield(r.card))
            .map(|r| r.card)
            .collect();
        let seats = [self.state.active, self.state.active.other()];
        let known = seats.map(|owner| {
            (
                self.public_library_top(owner),
                [Player::P0, Player::P1].map(|viewer| self.private_library_top(viewer, owner)),
            )
        });
        // Movement and every trigger use public order, never the hidden order.
        let events = self.move_objects_raw(&ids, Zone::Library);
        let choice = self
            .state
            .active_resolution_mut()
            .target_library
            .take()
            .or_rollback("completed placements");
        let LibraryChoiceSubject::Attackers(group) = choice.subject else {
            unreachable!("completed placements")
        };
        let mut arrived = legality_work::table(None, self.state.objects.len());
        for event in &events {
            if event.moved && event.destination == Zone::Library {
                for r in event.objects_after() {
                    if self.object_ref(r.card) == r
                        && self.state.objects[r.card as usize].is_card()
                        && self.state.objects[r.card as usize].zone == Zone::Library
                    {
                        arrived[r.card as usize] = Some(r);
                    }
                }
            }
        }
        for (seat, owner) in seats.into_iter().enumerate() {
            let pile = |n: usize| {
                group.ordered[2 * seat + n]
                    .iter()
                    .filter_map(|r| arrived[r.card as usize])
                    .collect::<Vec<_>>()
            };
            let top = pile(0);
            let bottom = pile(1);
            if top.is_empty() && bottom.is_empty() {
                continue;
            }
            let library = &mut self.state.players[owner.index()].library;
            library.retain(|&id| arrived[id as usize].is_none());
            let mut rebuilt: Vec<_> = bottom.iter().rev().map(|r| r.card).collect();
            rebuilt.extend(library.iter().copied());
            rebuilt.extend(top.iter().rev().map(|r| r.card));
            *library = rebuilt.into();
            let Some(first) = self.top_library_card(owner).map(|id| self.object_ref(id)) else {
                continue;
            };
            let (old_public, private) = known[seat];
            if top.is_empty() && !bottom.contains(&first) {
                if old_public == Some(first) {
                    self.remember_library_top(owner, first);
                }
                for viewer in [Player::P0, Player::P1] {
                    if private[viewer.index()] == Some(first) {
                        self.remember_library_top_witnesses(owner, first, 1 << viewer.index());
                    }
                }
            } else {
                self.forget_library_top_witnesses(owner);
                let first_pile = if top.is_empty() { &bottom } else { &top };
                if first_pile.len() == 1 {
                    self.remember_library_top(owner, first);
                } else {
                    self.remember_private_library_top(owner, owner, first);
                }
            }
        }
        self.finish_zone_events(&events, &[]);
    }
}
