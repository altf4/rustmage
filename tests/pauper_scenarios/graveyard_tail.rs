//! Snow-land payment, filtered graveyard returns and tapping a player's creatures.
use crate::flows::{apply_raw_and_index, choose_targets};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn start(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

#[test]
fn whiteout_grounds_both_teams_and_needs_a_snow_land_to_return() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Whiteout", Zone::Hand);
    let flyers = [P, Q].map(|p| put(&mut g, p, "Air Elemental", Zone::Battlefield));
    reject(&mut g, start(card, 0));
    cast(&mut g, card, None);
    settle(&mut g);
    for id in flyers {
        assert!(!g.keywords(id).contains(Keywords::FLYING));
    }
    let late = put(&mut g, P, "Air Elemental", Zone::Battlefield);
    assert!(g.keywords(late).contains(Keywords::FLYING));
    let plain = put(&mut g, P, "Island", Zone::Battlefield);
    let other = put(&mut g, Q, "Snow-Covered Island", Zone::Battlefield);
    reject(&mut g, start(card, 0));
    let snow = put(&mut g, P, "Snow-Covered Forest", Zone::Battlefield);
    apply_raw_and_index(&mut g, start(card, 0));
    for land in [plain, other] {
        let object = g.object_ref(land);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let object = g.object_ref(snow);
    apply_raw_and_index(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert_eq!(g.object_view(snow).zone, Zone::Graveyard);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Hand);
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    for id in flyers {
        assert!(g.keywords(id).contains(Keywords::FLYING));
    }
}

#[test]
fn fengraf_returns_only_an_eligible_creature_from_its_controllers_graveyard() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Haunted Fengraf", Zone::Battlefield);
    let mut mana = g.clone();
    mana.state.players[0].mana = [0; 6];
    let production = [0, 0, 0, 0, 0, 1];
    apply_raw_and_index(
        &mut mana,
        Action::ActivateMana {
            card,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production,
        },
    );
    assert_eq!(mana.state.players[0].mana, production);
    assert!(mana.object_view(card).tapped);
    let land = put(&mut g, P, "Forest", Zone::Graveyard);
    let other = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut g, start(card, 1));
    g.state.players[0].mana[5] = 3;
    apply_raw_and_index(&mut g, start(card, 1));
    apply_raw_and_index(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 0, 3],
        },
    );
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    for count in 0..=2 {
        let mut branch = g.clone();
        let eligible = (0..count)
            .map(|_| put(&mut branch, P, "Bear Cub", Zone::Graveyard))
            .collect::<Vec<_>>();
        let mut stream = branch.state.rng;
        let index = if count > 1 {
            stream.below(count) as usize
        } else {
            0
        };
        settle(&mut branch);
        assert_eq!(branch.state.rng, stream);
        for (i, id) in eligible.into_iter().enumerate() {
            assert_eq!(
                branch.object_view(id).zone,
                if i == index {
                    Zone::Hand
                } else {
                    Zone::Graveyard
                }
            );
        }
        for id in [card, land, other] {
            assert_eq!(branch.object_view(id).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn transmogrant_returns_tapped_with_two_entry_counters() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Retrofitted Transmogrant", Zone::Graveyard);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 4];
    reject(&mut g, start(card, 0));
    g.state.players[0].mana = [0, 0, 1, 0, 0, 3];
    apply_raw_and_index(&mut g, start(card, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Battlefield);
    assert_eq!(g.counter_count(card, CounterKind::PlusOne), 2);
    assert!(g.object_view(card).tapped);
    assert_eq!(stats(&g, card), (3, 3));
    reject(&mut g, start(card, 0));
}

#[test]
fn invoker_taps_only_the_targeted_players_creatures() {
    for player in [P, Q] {
        let mut g = scenario(P);
        let card = put(&mut g, P, "Dawnglare Invoker", Zone::Battlefield);
        let ours = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let theirs = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let land = put(&mut g, player, "Forest", Zone::Battlefield);
        assert!(g.keywords(card).contains(Keywords::FLYING));
        g.state.players[0].mana = [0, 0, 0, 0, 0, 8];
        apply_raw_and_index(&mut g, start(card, 0));
        choose_targets(&mut g, &[Target::Player(player)]);
        apply_raw_and_index(
            &mut g,
            Action::PayCosts {
                payment: [0, 0, 0, 0, 0, 8],
            },
        );
        settle(&mut g);
        assert_eq!(g.object_view(card).tapped, player == P);
        assert_eq!(g.object_view(ours).tapped, player == P);
        assert_eq!(g.object_view(theirs).tapped, player == Q);
        assert!(!g.object_view(land).tapped);
    }
}
