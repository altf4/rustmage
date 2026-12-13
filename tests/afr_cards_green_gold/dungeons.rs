use crate::interoperability::{apply_observed, continue_decision, finish_resolution};
use crate::support::{cast, put, scenario, spawn};
use rustmage_core::{cards::*, engine::*};

fn choose(game: &mut Game, action: Action) {
    let view = game.observe(game.actor().unwrap());
    let index = view
        .actions
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap();
    apply_observed(game, &view, index);
}

fn await_dungeon(game: &mut Game) {
    for _ in 0..16 {
        let view = game.observe(game.actor().unwrap());
        if view.dungeon_choice.is_some() {
            return;
        }
        assert!(!view.stack.is_empty() || view.resolving.is_some() || view.decision != "priority");
        continue_decision(game, &view);
    }
    panic!("venture yielded no dungeon choice");
}

#[test]
fn each_dungeon_identity_places_a_public_command_object_and_counts_its_owners_room_abilities() {
    let player = Player::P1;
    for provider in [player, player.other()] {
        let mut root = scenario(player);
        spawn(
            &mut root,
            provider,
            Card::from_catalogue_id(8643),
            Zone::Battlefield,
        );
        let cleric = spawn(&mut root, player, Card::from_catalogue_id(8637), Zone::Hand);
        cast(&mut root, cleric, None);
        await_dungeon(&mut root);
        let private = root.observe(player);
        let dungeon_ids: Vec<_> = private
            .actions
            .iter()
            .filter_map(|action| {
                if let Action::ChooseDungeon { dungeon } = action {
                    Some(*dungeon)
                } else {
                    None
                }
            })
            .collect();
        let expected = [8693, 8694, 8695].map(Card::from_catalogue_id);
        assert_eq!(dungeon_ids.len(), expected.len());
        assert!(expected.iter().all(|id| dungeon_ids.contains(id)));
        assert!(root.observe(player.other()).dungeon_choice.is_none());
        let saved = root.snapshot();
        for dungeon in expected {
            let mut branch = root.clone();
            choose(&mut branch, Action::ChooseDungeon { dungeon });
            let public = branch.observe(player);
            let state = public.dungeons.unwrap();
            assert_eq!(Some(state.clone()), branch.observe(player.other()).dungeons);
            let position = state[player.index()].current.unwrap();
            assert_eq!((position.dungeon, position.room), (dungeon, 0));
            assert!(state[player.index()].ventured_this_turn);
            assert!(state[player.other().index()].current.is_none());
            assert!(public.objects.iter().any(|o| o.reference == position.object
                && o.card == dungeon
                && o.owner == player
                && o.zone == Zone::Command));
            for _ in 0..8 {
                let view = branch.observe(branch.actor().unwrap());
                if view.decision == "priority" {
                    break;
                }
                continue_decision(&mut branch, &view);
            }
            let public = branch.observe(player.other());
            assert_eq!(
                public
                    .stack
                    .iter()
                    .filter(|packet| {
                        packet.source().is_some_and(|s| s.object == position.object)
                    })
                    .count(),
                1 + usize::from(provider == player)
            );
            finish_resolution(&mut branch);
            assert_eq!(
                branch.observe(player).dungeons.unwrap()[player.index()].current,
                Some(position)
            );
            assert_eq!(root.snapshot(), saved);
        }
    }
}

#[test]
fn declaration_and_end_step_observers_request_venture_only_for_the_qualifying_action() {
    let player = Player::P0;
    for (physical, unassisted) in [(8611, false), (8656, true)] {
        let mut root = scenario(player);
        let candidate = spawn(
            &mut root,
            player,
            Card::from_catalogue_id(physical),
            Zone::Battlefield,
        );
        let partner = put(&mut root, player, "Shivan Dragon", Zone::Battlefield);
        root.state.step = Step::Attackers;
        root.state.pending = Pending::Attackers;
        for (selected, accompanied) in [(true, false), (false, true), (true, true)] {
            let mut branch = root.clone();
            if selected {
                choose(&mut branch, Action::Attack { card: candidate });
            }
            if accompanied {
                choose(&mut branch, Action::Attack { card: partner });
            }
            choose(&mut branch, Action::FinishAttackers);
            let expected = selected && (unassisted || accompanied);
            assert_eq!(
                branch.observe(player).stack.iter().any(|p| {
                    p.source()
                        .is_some_and(|s| s.object == branch.object_ref(candidate))
                }),
                expected
            );
            if expected {
                await_dungeon(&mut branch);
                assert!(branch.observe(player.other()).dungeon_choice.is_none());
            }
        }
    }

    let mut root = scenario(player);
    root.state.step = Step::Main2;
    let bard = spawn(
        &mut root,
        player,
        Card::from_catalogue_id(8629),
        Zone::Battlefield,
    );
    let land = put(&mut root, player, "Forest", Zone::Hand);
    for land_enters in [false, true] {
        let mut branch = root.clone();
        if land_enters {
            choose(&mut branch, Action::PlayLand { card: land });
        }
        choose(&mut branch, Action::Pass);
        choose(&mut branch, Action::Pass);
        assert_eq!(branch.observe(player).step, Step::End);
        assert_eq!(
            branch.observe(player).stack.iter().any(|packet| {
                packet
                    .source()
                    .is_some_and(|s| s.object == branch.object_ref(bard))
            }),
            land_enters
        );
        if land_enters {
            await_dungeon(&mut branch);
        }
    }
}
