//! Exact target-owner destinations suspended inside the owned resolution.
use super::*;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TargetLibraryChoice {
    pub source: ObjectRef,
    pub controller: Player,
    pub second_from_top: bool,
    /// Damage on an actual top placement; None is the ordinary owner choice.
    pub top_damage: Option<u16>,
    pub targets: legality_work::Rows<BoundTarget>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl TargetLibraryChoice {
    pub fn destinations(&self) -> [LibraryDestination; 2] {
        [
            if self.second_from_top {
                LibraryDestination::SecondFromTop
            } else {
                LibraryDestination::Top
            },
            LibraryDestination::Bottom,
        ]
    }
    pub fn bytes(&self) -> usize {
        std::mem::size_of::<Self>() + self.targets.len() * std::mem::size_of::<BoundTarget>()
    }
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Serialize)]
pub struct TargetLibraryView {
    pub source: ObjectRef,
    pub target: ObjectRef,
    pub player: Player,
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
    pub(super) fn put_departed_source_on_library_bottom(&mut self, item: &SpellView) -> bool {
        let Some(movement) = item.source_move.as_ref() else {
            return false;
        };
        let cards = self.departed_source_in_graveyard(item).collect();
        self.put_departed_components_in_library(
            movement.before,
            movement.merged_after.is_some(),
            cards,
            LibraryDestination::Bottom,
        )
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
                LibraryDestination::NthFromTop(position),
            );
        }
    }

    pub(super) fn put_death_event_on_library_bottom(&mut self, item: &SpellView) {
        let Some(event) = item.event_object.as_ref() else {
            return;
        };
        let EventObjectFacts::DepartureQuantities(facts) = &event.facts else {
            return;
        };
        let cards = event
            .graveyard_objects()
            .filter_map(|reference| {
                let object = &self.state.objects[reference.card as usize];
                (object.zone == Zone::Graveyard
                    && object.is_card()
                    && object.generation == reference.generation)
                    .then_some(reference.card)
            })
            .collect();
        self.put_departed_components_in_library(
            event.object,
            !facts.merged_arrivals.is_empty(),
            cards,
            LibraryDestination::Bottom,
        );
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
    pub(super) fn put_ordered_graveyard_cards_on_top(
        &mut self,
        owner: Player,
        cards: &[ObjectRef],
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
        let events = self.move_objects_raw(&ids, Zone::Library);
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
        self.state.last_target_library_move = Some(Box::new(TargetLibraryMovement {
            source,
            card,
            target_before: object,
            target_after: event.after,
            owner: event.before.owner,
            destination,
        }));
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
                    self.library_card_position(owner, usize::from(n - 2))
                        .unwrap_or(0),
                )
            }
            _ => unreachable!("a fixed library position"),
        }
    }

    pub(super) fn put_source_on_library_bottom(&mut self, item: &SpellView) {
        let Some(source) = item.source else { return };
        if self.object_ref(source.id) != source.object {
            return;
        }
        let object = &self.state.objects[source.id as usize];
        let physical_spell = item.kind == StackKind::Spell
            && !item.is_copy
            && object.zone == Zone::Stack
            && object.copy_kind == CopyKind::None;
        if self.on_battlefield(source.id) || physical_spell {
            self.move_object_to_library_position(source.object, LibraryDestination::Bottom);
        }
    }

    pub(super) fn put_targets_nth_from_top(&mut self, item: &SpellView, n: u16) {
        assert!(n > 0, "library positions are one-based");
        let Some(source) = item.source else { return };
        let targets: Vec<_> = item
            .targets
            .iter()
            .copied()
            .filter(|b| self.valid_library_target(item, *b))
            .collect();
        for target in targets {
            if let Some(object) = target.object {
                self.move_target_to_library(
                    source.object,
                    object,
                    LibraryDestination::NthFromTop(n),
                );
            }
        }
    }
    /// A source move has no target and never publishes a target-movement payload.
    pub(super) fn put_source_at_library_position(
        &mut self,
        item: &SpellView,
        origin: Zone,
        destination: LibraryDestination,
    ) {
        if let Some(source) = item.source
            && self.object_ref(source.id) == source.object
            && self.state.objects[source.id as usize].zone == origin
            && (origin != Zone::Battlefield || self.on_battlefield(source.id))
        {
            self.move_object_to_library_position(source.object, destination);
        }
    }
    pub(super) fn start_target_library(&mut self, item: &SpellView, second_from_top: bool) -> bool {
        self.start_target_library_inner(item, second_from_top, None)
    }
    pub(super) fn start_target_library_damage(&mut self, item: &SpellView, damage: u16) -> bool {
        self.start_target_library_inner(item, false, Some(damage))
    }
    fn start_target_library_inner(
        &mut self,
        item: &SpellView,
        second_from_top: bool,
        top_damage: Option<u16>,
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
            second_from_top,
            top_damage,
            targets: targets.into(),
        }));
        self.advance_target_library()
    }
    fn advance_target_library(&mut self) -> bool {
        loop {
            let r = self.state.active_resolution();
            let f = r.target_library.as_ref().or_rollback("target library");
            let Some(&bound) = f.targets.first() else {
                self.state.active_resolution_mut().target_library = None;
                return false;
            };
            if self.valid_library_target(&r.item, bound) {
                self.state.pending = Pending::TargetLibrary {
                    player: self.state.objects[bound.object.or_rollback("object").card as usize]
                        .owner,
                };
                return true;
            }
            self.state
                .active_resolution_mut()
                .target_library
                .as_mut()
                .or_rollback("target library")
                .targets
                .remove(0);
        }
    }
    pub(super) fn choose_library_destination(
        &mut self,
        object: ObjectRef,
        destination: LibraryDestination,
    ) {
        let r = self.state.active_resolution();
        let bound = r
            .target_library
            .as_ref()
            .or_rollback("target library")
            .targets[0];
        assert_eq!(bound.object, Some(object));
        if self.valid_library_target(&r.item, bound) {
            let source = r
                .target_library
                .as_ref()
                .or_rollback("target library")
                .source;
            let top_damage = r
                .target_library
                .as_ref()
                .or_rollback("target library")
                .top_damage;
            let item = r.item.clone();
            let owner = self.state.objects[object.card as usize].owner;
            let placed = self.move_target_to_library(source, object, destination);
            if let Some(amount) = top_damage.filter(|_| destination == LibraryDestination::Top) {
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
            .targets
            .remove(0);
        if !self.advance_target_library() {
            self.run_program();
        }
    }
    pub(super) fn target_library_view(&self, viewer: Player) -> Option<TargetLibraryView> {
        let viewer = self.choice_information_player(viewer);
        if self.semantic_actor() != Some(viewer) {
            return None;
        }
        let f = self.state.resolving.as_ref()?.target_library.as_ref()?;
        let target = f.targets.first()?.object?;
        if self.state.objects[target.card as usize].owner != viewer {
            return None;
        }
        Some(TargetLibraryView {
            source: f.source,
            target,
            player: viewer,
        })
    }
}
