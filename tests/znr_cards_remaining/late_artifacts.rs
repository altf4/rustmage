use crate::support::*;
use rustmage::ManaRestrictionView;
use rustmage_core::{cards::*, engine::*};

const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];

fn produce(card: CardId, ability: u16, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    }
}

fn kick(game: &mut Game, card: CardId, kicked: bool) {
    act(game, Action::AnnounceCast { card });
    act(game, Action::ChooseKicker { pay: kicked });
    pay(game);
}

#[test]
fn base_camp_produces_either_unrestricted_colorless_or_role_mana() {
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    let camp = put(&mut game, player, "Base Camp", Zone::Hand);
    let ordinary = put(&mut game, player, "Llanowar Elves", Zone::Hand);
    let rogue = put(&mut game, player, "Tajuru Blightblade", Zone::Hand);
    act(&mut game, Action::PlayLand { card: camp });
    assert!(game.object_view(camp).tapped);
    reject(&mut game, produce(camp, 0, COLORLESS));
    game.state.objects[camp as usize].tapped = false;
    let mut free = game.clone();
    act(&mut free, produce(camp, 0, COLORLESS));
    assert_eq!(free.state.players[player.index()].mana, COLORLESS);

    act(&mut game, produce(camp, 1, GREEN));
    assert!(game.observe(player).mana_lots.iter().any(|lot| matches!(
        lot.restriction,
        ManaRestrictionView::AnySubtypeSpellOrBattlefieldActivation(roles)
            if roles == ["Cleric", "Rogue", "Warrior", "Wizard"] && lot.amounts == GREEN
    )));
    reject(&mut game, Action::AnnounceCast { card: ordinary });
    cast(&mut game, rogue, None);
    settle(&mut game);
    assert_eq!(game.object_view(rogue).zone, Zone::Battlefield);
}

#[test]
fn throne_builds_charges_then_spends_exactly_one_to_fund_kicker() {
    let player = Player::P1;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    let throne = put(&mut game, player, "Throne of Makindi", Zone::Hand);
    let colony = put(&mut game, player, "Gnarlid Colony", Zone::Hand);
    act(&mut game, Action::PlayLand { card: throne });
    assert!(!game.object_view(throne).tapped);
    let mut free = game.clone();
    act(&mut free, produce(throne, 0, COLORLESS));
    assert_eq!(free.state.players[player.index()].mana, COLORLESS);
    assert!(!game.legal_actions().iter().any(|action| {
        matches!(action, Action::ActivateMana { card, ability: 2, .. } if *card == throne)
    }));

    game.state.players[player.index()].mana = COLORLESS;
    act(
        &mut game,
        Action::AnnounceActivate {
            card: throne,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(throne, CounterKind::Charge), 1);
    assert!(game.object_view(throne).tapped);
    game.state.objects[throne as usize].tapped = false;
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 3];
    let payment = game
        .legal_actions()
        .into_iter()
        .find(|action| {
            matches!(action, Action::ActivateMana { card, ability: 2, production, .. }
            if *card == throne && *production == [0, 0, 0, 0, 2, 0])
        })
        .unwrap();
    act(&mut game, payment);
    assert_eq!(game.counter_count(throne, CounterKind::Charge), 0);
    assert!(game.observe(player).mana_lots.iter().any(|lot| {
        lot.restriction == ManaRestrictionView::KickedSpell && lot.amounts == [0, 0, 0, 0, 2, 0]
    }));
    act(&mut game, Action::AnnounceCast { card: colony });
    reject(&mut game, Action::ChooseKicker { pay: false });
    act(&mut game, Action::ChooseKicker { pay: true });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(colony).counters.plus_one, 2);
}

#[test]
fn kicked_relic_creates_two_tapped_copies_from_the_exact_entering_source() {
    let player = Player::P0;
    for kicked in [false, true] {
        let mut game = scenario(player);
        let relic = put(&mut game, player, "Skyclave Relic", Zone::Hand);
        kick(&mut game, relic, kicked);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let relic_view = game.object_view(relic);
        assert!(relic_view.keywords.contains(Keywords::INDESTRUCTIBLE));
        assert!(!relic_view.tapped);
        assert_eq!(game.state.stack.len(), usize::from(kicked));

        if kicked {
            let mut departed = game.clone();
            departed.move_object(relic, Zone::Exile);
            settle(&mut departed);
            assert_eq!(departed.controlled_token_ids(player).count(), 2);
        }
        settle(&mut game);
        let copies: Vec<_> = game.controlled_token_ids(player).collect();
        assert_eq!(copies.len(), if kicked { 2 } else { 0 });
        for id in copies {
            let copy = game.object_view(id);
            assert_eq!(copy.card, relic_view.card);
            assert!(copy.tapped && copy.keywords.contains(Keywords::INDESTRUCTIBLE));
            reject(&mut game, produce(id, 0, GREEN));
        }
        let mut expected = game.state.players[player.index()].mana;
        expected[4] += 1;
        act(&mut game, produce(relic, 0, GREEN));
        assert_eq!(game.state.players[player.index()].mana, expected);
    }
}

#[test]
fn sentinels_attack_with_plus_one_counters_while_keeping_defender() {
    let player = Player::P1;
    for kicked in [false, true] {
        let mut game = scenario(player);
        let sentinel = put(&mut game, player, "Skyclave Sentinel", Zone::Hand);
        kick(&mut game, sentinel, kicked);
        settle(&mut game);
        let object = game.object_view(sentinel);
        assert!(
            object
                .keywords
                .contains(Keywords::DEFENDER.union(Keywords::FLYING))
        );
        assert_eq!(object.counters.plus_one, if kicked { 2 } else { 0 });
        game.state.objects[sentinel as usize].summoning_sick = false;
        for _ in 0..16 {
            if game.state.pending == Pending::Attackers {
                break;
            }
            act(&mut game, Action::Pass);
        }
        let attack = Action::Attack { card: sentinel };
        if kicked {
            act(&mut game, attack);
        } else {
            reject(&mut game, attack.clone());
            game.add_counter(sentinel, CounterKind::Charge, 1);
            reject(&mut game, attack.clone());
            game.add_counter(sentinel, CounterKind::PlusOne, 1);
            act(&mut game, attack);
        }
    }
}

#[test]
fn monument_boosts_live_colorless_creatures_adds_colorless_mana_and_gains_life() {
    let player = Player::P0;
    let mut game = scenario(player);
    let golem = put(&mut game, player, "Meteor Golem", Zone::Battlefield);
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let foreign = put(&mut game, player.other(), "Meteor Golem", Zone::Battlefield);
    let archive = put(&mut game, player, "Hedron Archive", Zone::Battlefield);
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    let provider = put(&mut game, player, "Forsaken Monument", Zone::Hand);
    cast(&mut game, provider, None);
    settle(&mut game);
    assert_eq!(stats(&game, golem), (5, 5));
    assert_eq!(stats(&game, bear), (2, 2));
    assert_eq!(stats(&game, foreign), (3, 3));
    assert_eq!(game.state.players[player.index()].life, 20);

    let mut expected = game.state.players[player.index()].mana;
    act(&mut game, produce(archive, 0, [0, 0, 0, 0, 0, 2]));
    expected[5] += 3;
    assert_eq!(game.state.players[player.index()].mana, expected);
    act(&mut game, Action::TapMana { card: forest });
    expected[4] += 1;
    assert_eq!(game.state.players[player.index()].mana, expected);

    let spare = put(&mut game, player, "Spare Supplies", Zone::Hand);
    let colored = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    cast(&mut game, spare, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
    cast(&mut game, colored, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
}
