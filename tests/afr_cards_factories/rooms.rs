use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const MAGE: Card = Card::from_catalogue_id(8693);
const MINE: Card = Card::from_catalogue_id(8694);
const TOMB: Card = Card::from_catalogue_id(8695);

fn pass(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn room(g: &mut Game, p: Player, dungeon: Card, index: u16) {
    let id = g.create_command_object(p, dungeon);
    g.record_dungeon_room(p, g.object_ref(id), dungeon, index);
    g.give_priority();
    g.prepare_triggers();
}
#[test]
fn maps_mana_and_venture_advance_one_legal_arrow_and_record_an_owned_completion() {
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let map = put(&mut g, p, "Dungeon Map", Zone::Battlefield);
        let original = g.snapshot();
        choose(
            &mut g,
            |a| matches!(a,Action::ActivateMana{card,production,..} if *card==map && *production==[0,0,0,0,0,1]),
        );
        assert_eq!(g.state.players[p.index()].mana[5], 9);
        g.restore(&original).unwrap();
        for (index, next) in [(0, None), (1, Some(1)), (4, Some(4)), (6, None)] {
            g.untap_objects(&[map], untap_rules::UntapCause::Effect);
            act(
                &mut g,
                Action::AnnounceActivate {
                    card: map,
                    ability: 1,
                    counter_payment: Counters::default(),
                },
            );
            pay(&mut g);
            pass(&mut g);
            if index == 0 {
                assert_eq!(
                    g.legal_actions()
                        .iter()
                        .filter(|a| matches!(a, Action::ChooseDungeon { .. }))
                        .count(),
                    3
                );
                act(&mut g, Action::ChooseDungeon { dungeon: MINE });
            } else if let Some(room) = next {
                reject(&mut g, Action::ChooseDungeonRoom { room: 0 });
                act(&mut g, Action::ChooseDungeonRoom { room });
            }
            assert_eq!(g.dungeon_position(p).unwrap().room, index);
            pass(&mut g);
            if index == 0 {
                assert!(g.observe(p.other()).library_choice.is_none());
                let c = g.observe(p).library_choice.unwrap().remaining[0].id;
                act(
                    &mut g,
                    Action::ArrangeLibrary {
                        card: c,
                        destination: LibraryDestination::Top,
                    },
                );
            }
        }
        assert_eq!(g.dungeons_completed(p, Some(MINE)), 1);
        assert_eq!(g.dungeons_completed(p.other(), None), 0);
        assert_eq!(g.hand_count(p), 1);
        assert_eq!(g.state.players[p.index()].life, 21);
        assert_eq!(g.state.players[p.other().index()].life, 19);
        assert_eq!(
            g.controlled_token_ids(p)
                .filter(|&id| g.has_subtype(id, "Goblin"))
                .count(),
            1
        );
    }
}
#[test]
fn mage_and_mine_rooms_apply_their_individual_amounts_and_target_durations() {
    for (dungeon, index) in [
        (MAGE, 0),
        (MAGE, 1),
        (MAGE, 2),
        (MAGE, 3),
        (MAGE, 4),
        (MAGE, 5),
        (MAGE, 6),
        (MAGE, 7),
        (MAGE, 8),
        (MINE, 2),
        (MINE, 3),
        (MINE, 5),
    ] {
        let p = Player::P0;
        let mut g = scenario(p);
        let target = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let spell = put(&mut g, p, "Bear Cub", Zone::Library);
        let land = put(&mut g, p, "Plains", Zone::Library);
        room(&mut g, p, dungeon, index);
        if matches!((dungeon, index), (MAGE, 3) | (MINE, 3) | (MINE, 5)) {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(target),
                },
            );
        }
        pass(&mut g);
        match (dungeon, index) {
            (MAGE, 0) => assert_eq!(g.state.players[p.index()].life, 21),
            (MAGE, 1 | 4 | 7) => {
                let n = match index {
                    1 => 1,
                    4 => 2,
                    _ => 3,
                };
                assert_eq!(g.observe(p).library_choice.unwrap().remaining.len(), n);
                assert!(g.observe(p.other()).library_choice.is_none());
            }
            (MAGE, 2) | (MINE, 2) => {
                let ids: Vec<_> = g.controlled_token_ids(p).collect();
                assert_eq!(ids.len(), 1);
                assert!(g.object_view(ids[0]).has_subtype("Treasure"));
            }
            (MAGE, 3) => {
                assert!(g.combat_restricted(target, true));
                assert!(!g.combat_restricted(target, false));
                g.finish_cleanup();
                assert!(g.combat_restricted(target, true));
                g.finish_cleanup();
                assert!(!g.combat_restricted(target, true));
            }
            (MAGE, 5) => {
                assert_eq!(g.object_view(land).zone, Zone::Exile);
                assert_eq!(g.object_view(spell).zone, Zone::Exile);
                let action = Action::CastExiledDuringResolution {
                    object: g.object_ref(spell),
                    face: CastFace::Normal,
                };
                act(&mut g, action);
                pay(&mut g);
                assert_eq!(
                    g.state
                        .stack
                        .last()
                        .unwrap()
                        .cast
                        .unwrap()
                        .payment
                        .iter()
                        .sum::<u32>(),
                    2
                );
                act(&mut g, Action::FinishResolutionCasts);
                settle(&mut g);
                assert!(g.on_battlefield(spell));
            }
            (MAGE, 6) => assert_eq!(
                g.controlled_token_ids(p)
                    .filter(|&id| g.has_subtype(id, "Skeleton") && stats(&g, id) == (1, 1))
                    .count(),
                2
            ),
            (MAGE, 8) => {
                assert_eq!(g.hand_count(p), 3);
                assert!(
                    g.observe(p.other())
                        .known_hand
                        .contains(&g.object_ref(spell))
                );
                let action = Action::CastFreeDuringResolution {
                    object: g.object_ref(spell),
                    face: CastFace::Normal,
                };
                act(&mut g, action);
                pay(&mut g);
                assert_eq!(g.state.stack.last().unwrap().cast.unwrap().payment, [0; 6]);
                act(&mut g, Action::FinishResolutionCasts);
                settle(&mut g);
                assert!(g.on_battlefield(spell));
                assert_eq!(g.dungeons_completed(p, Some(MAGE)), 1);
            }
            (MINE, 3) => assert_eq!(stats(&g, target), (4, 4)),
            (MINE, 5) => {
                assert_eq!(stats(&g, target), (-1, 3));
                g.finish_cleanup();
                assert_eq!(stats(&g, target), (-1, 3));
                g.finish_cleanup();
                assert_eq!(stats(&g, target), (3, 3));
            }
            _ => unreachable!(),
        }
    }
}
#[test]
fn tomb_rooms_change_life_discard_and_sacrifice_before_making_the_atropal() {
    for index in 0..5 {
        let p = Player::P1;
        let mut g = scenario(p);
        let card = put(&mut g, p, "Opt", Zone::Hand);
        let opp = put(&mut g, p.other(), "Opt", Zone::Hand);
        let permanent = put(&mut g, p, "Forest", Zone::Battlefield);
        let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let gear = put(&mut g, p, "Short Bow", Zone::Battlefield);
        room(&mut g, p, TOMB, index);
        pass(&mut g);
        match index {
            0 => assert!(g.state.players.iter().all(|pl| pl.life == 19)),
            1 => {
                act(&mut g, Action::Discard { card });
                act(&mut g, Action::ChooseOptional { accept: false });
                assert_eq!(g.object_view(card).zone, Zone::Graveyard);
                assert_eq!(g.object_view(opp).zone, Zone::Hand);
                assert_eq!(g.state.players[p.other().index()].life, 18);
            }
            2 => {
                act(&mut g, Action::Discard { card });
                for id in [gear, bear, permanent] {
                    let object = g.object_ref(id);
                    act(&mut g, Action::Sacrifice { object });
                }
                assert!(
                    [card, gear, bear, permanent]
                        .iter()
                        .all(|&id| g.object_view(id).zone == Zone::Graveyard)
                );
            }
            3 => {
                let object = g.object_ref(permanent);
                act(&mut g, Action::Sacrifice { object });
                if g.legal_actions().contains(&Action::DeclineEffectPayment) {
                    act(&mut g, Action::DeclineEffectPayment);
                }
                assert_eq!(g.object_view(permanent).zone, Zone::Graveyard);
                assert_eq!(g.state.players[p.other().index()].life, 18);
            }
            4 => {
                let id = g.controlled_token_ids(p).next().unwrap();
                assert_eq!(g.object_view(id).name(), "The Atropal");
                assert_eq!(g.dungeons_completed(p, Some(TOMB)), 1);
            }
            _ => unreachable!(),
        }
    }
}
#[test]
fn two_different_completions_count_separately_for_ellywicks_emblem() {
    let p = Player::P1;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.create_emblem(p, Card::from_catalogue_id(8689));
    g.create_emblem(p, Card::from_catalogue_id(8691));
    assert!(g.observe(p).players[p.index()].no_maximum_hand_size);
    assert!(!g.observe(p).players[p.other().index()].no_maximum_hand_size);
    assert!(
        g.object_view(bear)
            .keywords
            .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
    );
    for (dungeon, index, size) in [(MINE, 6, 4), (MINE, 6, 4), (TOMB, 4, 6)] {
        room(&mut g, p, dungeon, index);
        pass(&mut g);
        assert_eq!(stats(&g, bear), (size, size));
        assert_eq!(stats(&g, other), (2, 2));
    }
}
