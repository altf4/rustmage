use super::interoperability::{continue_decision, finish_resolution, take as choose};
use crate::support::{cast, put, scenario, spawn};
use rustmage_core::{cards::*, engine::*};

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
fn barrowin_checks_dungeon_completion_and_chooses_a_creature_when_its_attack_trigger_resolves() {
    use super::observed::{pass_pair, reach_action};
    for player in [Player::P0, Player::P1] {
        let mut root = scenario(player);
        let land = put(&mut root, player, "Forest", Zone::Battlefield);
        for room in 0..3 {
            let aura = put(&mut root, player, "Find the Path", Zone::Hand);
            cast(&mut root, aura, Some(Target::Card(land)));
            if room == 0 {
                await_dungeon(&mut root);
                choose(
                    &mut root,
                    Action::ChooseDungeon {
                        dungeon: Card::from_catalogue_id(8694),
                    },
                );
            }
            finish_resolution(&mut root);
        }
        assert_eq!(root.dungeons_completed(player, None), 0);
        let cleric = put(
            &mut root,
            player,
            "Barrowin of Clan Undurr",
            Zone::Battlefield,
        );
        let skeletons = put(&mut root, player, "Clattering Skeletons", Zone::Battlefield);
        let bear = put(&mut root, player, "Grizzly Bears", Zone::Battlefield);
        let foreign = put(&mut root, player.other(), "Bear Cub", Zone::Graveyard);
        let shock = put(&mut root, player, "Shock", Zone::Hand);
        let murder = put(&mut root, player, "Murder", Zone::Hand);
        root.state.step = Step::Attackers;
        root.state.pending = Pending::Attackers;
        choose(&mut root, Action::Attack { card: cleric });
        choose(&mut root, Action::FinishAttackers);
        let stack = root.observe(player).stack;
        assert_eq!(stack.len(), 1);
        assert_eq!(stack[0].source().unwrap().object, root.object_ref(cleric));
        assert!(stack[0].targets.is_empty());

        cast(&mut root, shock, Some(Target::Card(bear)));
        pass_pair(&mut root);
        assert_eq!(root.object_view(bear).zone, Zone::Graveyard);
        let mut incomplete = root.clone();
        pass_pair(&mut incomplete);
        assert_eq!(incomplete.object_view(bear).zone, Zone::Graveyard);
        assert!(incomplete.observe(player).stack.is_empty());

        // The Skeletons' death completes the fourth room while Barrowin's ability waits.
        cast(&mut root, murder, Some(Target::Card(skeletons)));
        let selected = Action::SelectGraveyardReturn {
            object: root.object_ref(bear),
        };
        reach_action(&mut root, selected.clone());
        assert_eq!(root.dungeons_completed(player, None), 1);
        let view = root.observe(player);
        for id in [foreign, skeletons] {
            assert!(!view.actions.contains(&Action::SelectGraveyardReturn {
                object: root.object_ref(id)
            }));
        }
        let mut declined = root.clone();
        choose(&mut declined, Action::FinishGraveyardReturn);
        finish_resolution(&mut declined);
        assert_eq!(declined.object_view(bear).zone, Zone::Graveyard);
        choose(&mut root, selected);
        finish_resolution(&mut root);
        assert_eq!(root.object_view(bear).zone, Zone::Battlefield);
    }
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
