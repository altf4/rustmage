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
    pub targets: Vec<BoundTarget>,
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
pub(super) struct LibraryTopKnowledge {
    public: Option<ObjectRef>,
    private: Option<(ObjectRef, u8)>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn capture_library_top_knowledge(&self, owner: Player) -> LibraryTopKnowledge {
        LibraryTopKnowledge {
            public: self.public_library_top(owner),
            private: self
                .state
                .library_top
                .as_ref()
                .and_then(|state| state.private_known_top.as_ref())
                .and_then(|tops| tops[owner.index()]),
        }
    }
    pub(super) fn restore_library_top_knowledge(
        &mut self,
        owner: Player,
        prior: LibraryTopKnowledge,
    ) {
        let still_top = |game: &Game, object: ObjectRef| {
            game.top_library_card(owner) == Some(object.card)
                && game.object_ref(object.card) == object
        };
        if let Some(object) = prior.public
            && still_top(self, object)
        {
            self.remember_library_top(owner, object);
        }
        if let Some((object, viewers)) = prior.private
            && still_top(self, object)
        {
            for viewer in [Player::P0, Player::P1] {
                if viewers & (1 << viewer.index()) != 0 {
                    self.remember_private_library_top(owner, viewer, object);
                }
            }
        }
    }
    pub(super) fn put_departed_source_on_library_bottom(&mut self, item: &SpellView) -> bool {
        let mut cards: Vec<_> = self.departed_source_in_graveyard(item).collect();
        let Some(&first) = cards.first() else {
            return false;
        };
        let owner = self.state.objects[first as usize].owner;
        if let &[first, second] = cards.as_slice() {
            // A single melded permanent can yield both physical cards. They
            // enter the same library together in their owner's private order.
            let components = [self.object_ref(first), self.object_ref(second)];
            let chosen = self.order_meld_components(MeldOrderingChoice {
                permanent: item.source_move.as_ref().unwrap().before,
                destination: Zone::Library,
                player: owner,
                components,
                front_cards: [first, second].map(|id| self.state.objects[id as usize].card),
            });
            if chosen == components[1] {
                cards.swap(0, 1);
            }
        }
        let prior = self.capture_library_top_knowledge(owner);
        let prior_top = self.top_library_card(owner);
        let events = self.move_objects_raw(&cards, Zone::Library);
        let moved: Vec<_> = events
            .iter()
            .filter(|event| event.moved && event.destination == Zone::Library)
            .map(|event| event.after)
            .collect();
        if !moved.is_empty() {
            self.place_library_bottom(owner, &moved);
            if prior_top.is_none() {
                if moved.len() == 1 {
                    self.remember_library_top(owner, moved[0]);
                } else {
                    self.remember_private_library_top(owner, owner, moved[0]);
                }
            }
            self.restore_library_top_knowledge(owner, prior);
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
        assert!(matches!(
            destination,
            LibraryDestination::Top
                | LibraryDestination::Bottom
                | LibraryDestination::SecondFromTop
                | LibraryDestination::NthFromTop(_)
        ));
        let owner = self.state.objects[object.card as usize].owner;
        let physical = self.state.objects[object.card as usize].is_card();
        let prior = self.capture_library_top_knowledge(owner);
        let nth_position = if let LibraryDestination::NthFromTop(n) = destination {
            assert!(n > 0, "library positions are one-based");
            self.state.players[owner.index()]
                .library
                .iter()
                .enumerate()
                .rev()
                .filter(|(_, id)| self.state.objects[**id as usize].is_card())
                .nth(usize::from(n.saturating_sub(2)))
                .map(|(index, _)| index)
        } else {
            None
        };
        let old_top_position = self.state.players[owner.index()]
            .library
            .iter()
            .rposition(|&id| self.state.objects[id as usize].is_card());
        let event = self.move_object(object.card, Zone::Library);
        let placed = event.moved && event.destination == Zone::Library;
        if placed {
            let library = &mut self.state.players[owner.index()].library;
            if physical
                && matches!(
                    destination,
                    LibraryDestination::Bottom
                        | LibraryDestination::SecondFromTop
                        | LibraryDestination::NthFromTop(_)
                )
            {
                let count = event.objects_after().count();
                let index = if let LibraryDestination::NthFromTop(n) = destination {
                    if n == 1 {
                        library.len() - count
                    } else {
                        nth_position.unwrap_or(0)
                    }
                } else if destination == LibraryDestination::SecondFromTop {
                    old_top_position.unwrap_or(0)
                } else {
                    0
                };
                library[index..].rotate_right(count);
            }
            if event.was_card
                && (destination == LibraryDestination::Top
                    || matches!(destination, LibraryDestination::NthFromTop(1))
                    || old_top_position.is_none())
            {
                if let Some([first, _]) = event.melded_after {
                    self.remember_private_library_top(owner, owner, first);
                } else {
                    self.remember_library_top(owner, event.after);
                }
            }
            self.restore_library_top_knowledge(owner, prior);
        }
        placed.then_some(event)
    }

    pub(super) fn put_source_on_library_bottom(&mut self, item: &SpellView) {
        if let Some(source) = item.source
            && self.on_battlefield(source.id)
            && self.object_ref(source.id) == source.object
        {
            let _ = self.move_object_to_library_position(source.object, LibraryDestination::Bottom);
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
    pub(super) fn put_source_third_from_top(&mut self, item: &SpellView) {
        let Some(source) = item.source else { return };
        let reference = source.object;
        if !self.on_battlefield(reference.card) || self.object_ref(reference.card) != reference {
            return;
        }
        let owner = self.state.objects[reference.card as usize].owner;
        let token = self.state.objects[reference.card as usize].is_token();
        let previous_top = self.public_library_top(owner);
        let second = self.state.players[owner.index()]
            .library
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, id)| self.state.objects[**id as usize].is_card())
            .nth(1)
            .map(|(index, _)| index);
        let event = self.move_object(reference.card, Zone::Library);
        if !event.moved || event.destination != Zone::Library || token {
            return;
        }
        let library = &mut self.state.players[owner.index()].library;
        assert_eq!(library.pop(), Some(reference.card));
        library.insert(second.unwrap_or(0), reference.card);
        if let Some(prior) = previous_top
            && self.top_library_card(owner) == Some(prior.card)
            && self.object_ref(prior.card) == prior
        {
            self.remember_library_top(owner, prior);
        } else if self.top_library_card(owner) == Some(reference.card) {
            self.remember_library_top(owner, event.after);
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
        self.state.resolving.as_mut().unwrap().target_library =
            Some(Box::new(TargetLibraryChoice {
                source: item.target_source(),
                controller: item.controller,
                second_from_top,
                top_damage,
                targets,
            }));
        self.advance_target_library()
    }
    fn advance_target_library(&mut self) -> bool {
        loop {
            let r = self.state.resolving.as_ref().unwrap();
            let f = r.target_library.as_ref().unwrap();
            let Some(&bound) = f.targets.first() else {
                self.state.resolving.as_mut().unwrap().target_library = None;
                return false;
            };
            if self.valid_library_target(&r.item, bound) {
                self.state.pending = Pending::TargetLibrary {
                    player: self.state.objects[bound.object.unwrap().card as usize].owner,
                };
                return true;
            }
            self.state
                .resolving
                .as_mut()
                .unwrap()
                .target_library
                .as_mut()
                .unwrap()
                .targets
                .remove(0);
        }
    }
    pub(super) fn choose_library_destination(
        &mut self,
        object: ObjectRef,
        destination: LibraryDestination,
    ) {
        let r = self.state.resolving.as_ref().unwrap();
        let bound = r.target_library.as_ref().unwrap().targets[0];
        assert_eq!(bound.object, Some(object));
        if self.valid_library_target(&r.item, bound) {
            let source = r.target_library.as_ref().unwrap().source;
            let top_damage = r.target_library.as_ref().unwrap().top_damage;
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
            .resolving
            .as_mut()
            .unwrap()
            .target_library
            .as_mut()
            .unwrap()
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
