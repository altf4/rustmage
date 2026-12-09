use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn announce_ability(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}
fn activate(g: &mut Game, card: CardId, ability: u16) {
    act(g, announce_ability(card, ability));
    pay(g);
}
fn mana(g: &mut Game, card: CardId, ability: u16, idx: usize) {
    let mut col = [0; 6];
    col[idx] = 1;
    choose(
        g,
        |a| matches!(a,Action::ActivateMana{card:c,ability:n,production,..} if *c==card && *n==ability && *production==col),
    );
}
#[test]
fn each_painland_offers_its_two_colors_and_its_painless_colorless_mana() {
    let p = Player::P0;
    for (name, idxs) in [
        ("Battlefield Forge", [0, 3]),
        ("Brushland", [0, 4]),
        ("Llanowar Wastes", [2, 4]),
        ("Underground River", [1, 2]),
    ] {
        let mut game = scenario(p);
        let land = put(&mut game, p, name, Zone::Battlefield);
        game.state.players[p.index()].mana = [0; 6];
        for idx in idxs.into_iter().chain([5]) {
            let mut branch = game.clone();
            mana(&mut branch, land, u16::from(idx != 5), idx);
            assert_eq!(branch.state.players[p.index()].mana[idx], 1);
            assert_eq!(
                branch.state.players[p.index()].life,
                if idx == 5 { 20 } else { 19 }
            );
            assert!(branch.object_view(land).tapped);
        }
        let wrong = (0..5).find(|i| !idxs.contains(i)).unwrap();
        assert!(!game.legal_actions().iter().any(|a| matches!(a,Action::ActivateMana{card,production,..} if *card==land && production[wrong]!=0)));
    }
}
#[test]
fn argoth_entry_and_sorcery_create_a_bear_then_mill_three() {
    let p = Player::P1;
    for legend in [false, true] {
        let mut game = scenario(p);
        if legend {
            put(&mut game, p, "Thrun, Breaker of Silence", Zone::Battlefield);
        }
        let land = put(&mut game, p, "Argoth, Sanctum of Nature", Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        assert_eq!(game.object_view(land).tapped, !legend);
        if !legend {
            continue;
        }
        let mut main = game.clone();
        mana(&mut main, land, 0, 4);
        let start = game.state.players[p.index()].library.len();
        let mut response = game.clone();
        response.state.step = Step::Upkeep;
        reject(&mut response, announce_ability(land, 1));
        activate(&mut game, land, 1);
        settle(&mut game);
        let bear = game
            .controlled_token_ids(p)
            .find(|&c| game.has_subtype(c, "Bear"))
            .unwrap();
        assert_eq!(stats(&game, bear), (2, 2));
        assert_eq!(game.object_view(bear).colors, 16);
        assert_eq!(game.state.players[p.index()].library.len(), start - 3);
        assert_eq!(
            game.state
                .objects
                .iter()
                .filter(|c| c.owner == p && c.zone == Zone::Graveyard)
                .count(),
            3
        );
    }
}
#[test]
fn blast_zone_enters_charged_and_uses_its_last_charge_count_after_sacrifice() {
    let p = Player::P0;
    let mut game = scenario(p);
    let land = put(&mut game, p, "Blast Zone", Zone::Hand);
    act(&mut game, Action::PlayLand { card: land });
    assert_eq!(game.counter_count(land, CounterKind::Charge), 1);
    let two = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let one = put(&mut game, p, "Candy Trail", Zone::Battlefield);
    let forest = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    act(&mut game, announce_ability(land, 1));
    act(&mut game, Action::ChooseX { value: 1 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(land, CounterKind::Charge), 2);
    game.state.objects[land as usize].tapped = false;
    activate(&mut game, land, 2);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(two).zone, Zone::Graveyard);
    for id in [one, forest] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }
}
#[test]
fn fortified_beachhead_accepts_a_hand_reveal_and_only_pumps_its_controllers_soldiers() {
    let p = Player::P0;
    let mut game = scenario(p);
    let soldier = put(&mut game, p, "Yotian Medic", Zone::Hand);
    let land = put(&mut game, p, "Fortified Beachhead", Zone::Hand);
    act(&mut game, Action::PlayLand { card: land });
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseEntryBehold { object: None });
    assert!(decline.object_view(land).tapped);
    let object = game.object_ref(soldier);
    act(
        &mut game,
        Action::ChooseEntryBehold {
            object: Some(object),
        },
    );
    assert!(!game.object_view(land).tapped);
    assert!(game.observe(p.other()).known_hand.contains(&object));
    for idx in [0, 1] {
        let mut color = game.clone();
        mana(&mut color, land, 0, idx);
    }
    game.move_object(soldier, Zone::Battlefield);
    let foe = put(
        &mut game,
        p.other(),
        "Yotian Medic",
        Zone::Battlefield,
    );
    let own = stats(&game, soldier);
    let enemy = stats(&game, foe);
    activate(&mut game, land, 1);
    settle(&mut game);
    assert_eq!(stats(&game, soldier), (own.0 + 1, own.1 + 1));
    assert_eq!(stats(&game, foe), enemy);
}
#[test]
fn hall_filters_all_five_colors_and_makes_a_tapped_powerstone() {
    let p = Player::P1;
    let mut game = scenario(p);
    let hall = put(&mut game, p, "Hall of Tagsin", Zone::Battlefield);
    for idx in 0..6 {
        let mut branch = game.clone();
        branch.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
        mana(&mut branch, hall, if idx == 5 { 0 } else { 1 }, idx);
        assert_eq!(
            branch.state.players[p.index()].mana[idx],
            if idx == 5 { 2 } else { 1 }
        );
    }
    activate(&mut game, hall, 2);
    settle(&mut game);
    let stone = game.controlled_token_ids(p).next().unwrap();
    assert!(game.has_subtype(stone, "Powerstone"));
    assert!(game.object_view(stone).tapped);
}
#[test]
fn dig_site_surveillance_is_private_and_can_move_the_top_card_to_the_graveyard() {
    let p = Player::P1;
    let mut game = scenario(p);
    let site = put(&mut game, p, "Tocasia's Dig Site", Zone::Battlefield);
    let card = put(&mut game, p, "Grizzly Bears", Zone::Library);
    let mut color = game.clone();
    mana(&mut color, site, 0, 5);
    activate(&mut game, site, 1);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.observe(p.other()).library_choice.is_none());
    act(
        &mut game,
        Action::ArrangeLibrary {
            card,
            destination: LibraryDestination::Graveyard,
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Graveyard);
}
#[test]
fn foundry_animates_then_an_opposing_foundry_can_pump_the_attacking_worker() {
    let p = Player::P0;
    let mut game = scenario(p);
    let foundry = put(&mut game, p, "Mishra's Foundry", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Mishra's Foundry", Zone::Battlefield);
    activate(&mut game, foundry, 1);
    settle(&mut game);
    assert_eq!(stats(&game, foundry), (2, 2));
    assert_eq!(game.object_view(foundry).kinds & 19, 19);
    assert!(game.has_subtype(foundry, "Assembly-Worker"));
    for _ in 0..6 {
        if game.state.pending == Pending::Attackers {
            break;
        }
        act(&mut game, Action::Pass);
    }
    act(&mut game, Action::Attack { card: foundry });
    act(&mut game, Action::FinishAttackers);
    if game.state.priority != p.other() {
        act(&mut game, Action::Pass);
    }
    game.state.players[p.other().index()].mana[5] = 1;
    act(&mut game, announce_ability(enemy, 2));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(foundry),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, foundry), (4, 4));
}
