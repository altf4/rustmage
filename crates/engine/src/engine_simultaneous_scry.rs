//! One-card optional scries with simultaneous private looks and simultaneous moves.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct SimultaneousScry {
    accepted: [Option<bool>; 2],
    looked: [Option<ObjectRef>; 2],
    destinations: [Option<LibraryDestination>; 2],
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, Serialize)]
pub struct SimultaneousScryView {
    pub accepted: [Option<bool>; 2],
    pub destinations: [Option<LibraryDestination>; 2],
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn start_simultaneous_scry(&mut self) {
        let active = self.state.active;
        let resolution = self.state.active_resolution_mut();
        resolution.simultaneous_scry = Some(Box::default());
        self.state.pending = Pending::EffectOptional {
            player: active,
            skip_to: resolution.pc,
        };
    }

    pub(super) fn choose_simultaneous_scry(&mut self, player: Player, accept: bool) -> bool {
        let Some(resolution) = self.state.resolving.as_mut() else {
            return false;
        };
        let Some(scry) = resolution.simultaneous_scry.as_mut() else {
            return false;
        };
        scry.accepted[player.index()] = Some(accept);
        if scry.accepted[player.other().index()].is_none() {
            self.state.pending = Pending::EffectOptional {
                player: player.other(),
                skip_to: resolution.pc,
            };
            return true;
        }
        let accepted = scry.accepted;
        let order = [self.state.active, self.state.active.other()];
        let mut looked = [None; 2];
        for chooser in order {
            if accepted[chooser.index()] == Some(true)
                && let Some(card) = self.top_library_card(chooser)
            {
                let object = self.object_ref(card);
                self.remember_private_library_top(chooser, chooser, object);
                looked[chooser.index()] = Some(object);
            }
        }
        self.state
            .active_resolution_mut()
            .simultaneous_scry
            .as_mut()
            .or_rollback("simultaneous scry")
            .looked = looked;
        self.advance_simultaneous_scry();
        true
    }

    pub(super) fn arrange_simultaneous_scry(
        &mut self,
        player: Player,
        card: CardId,
        destination: LibraryDestination,
    ) -> bool {
        let resolution = self.state.active_resolution_mut();
        let Some(scry) = resolution.simultaneous_scry.as_mut() else {
            return false;
        };
        assert_eq!(
            scry.looked[player.index()].map(|object| object.card),
            Some(card)
        );
        assert!(matches!(
            destination,
            LibraryDestination::Top | LibraryDestination::Bottom
        ));
        scry.destinations[player.index()] = Some(destination);
        resolution.library = None;
        self.advance_simultaneous_scry();
        true
    }

    fn advance_simultaneous_scry(&mut self) {
        let order = [self.state.active, self.state.active.other()];
        let resolution = self.state.active_resolution_mut();
        let scry = resolution
            .simultaneous_scry
            .as_ref()
            .or_rollback("simultaneous scry");
        for player in order {
            let seat = player.index();
            if let Some(object) = scry.looked[seat]
                && scry.destinations[seat].is_none()
            {
                resolution.library =
                    Some(Box::new(programs::LibraryChoice::single_scry(object.card)));
                self.state.pending = Pending::EffectLibrary { player };
                return;
            }
        }
        let scry = resolution
            .simultaneous_scry
            .take()
            .or_rollback("simultaneous scry");
        // Both libraries reach their chosen order before any scry observer runs.
        for player in order {
            let seat = player.index();
            if scry.destinations[seat] == Some(LibraryDestination::Bottom) {
                let object = scry.looked[seat].or_rollback("simultaneous scry card");
                assert_eq!(self.object_ref(object.card), object);
                assert_eq!(self.top_library_card(player), Some(object.card));
                self.place_library_bottom(player, &[object]);
                if self.top_library_card(player) != Some(object.card) {
                    self.forget_library_top(player);
                }
            }
            if scry.accepted[seat] == Some(true) {
                self.state.players[seat].scried_or_surveilled_this_turn = true;
            }
        }
        self.refresh_controllers();
        for player in order {
            let seat = player.index();
            if scry.accepted[seat] == Some(true) {
                let bottom =
                    usize::from(scry.destinations[seat] == Some(LibraryDestination::Bottom));
                self.library_arrangement_completed(player, false, bottom);
            }
        }
        self.run_program();
    }

    pub(super) fn simultaneous_scry_view(&self) -> Option<SimultaneousScryView> {
        let scry = self.state.resolving.as_ref()?.simultaneous_scry.as_ref()?;
        Some(SimultaneousScryView {
            accepted: scry.accepted,
            destinations: scry.destinations,
        })
    }
}
