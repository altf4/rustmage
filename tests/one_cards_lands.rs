use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];

fn colored(color: usize) -> Mana {
    let mut result = [0; 6];
    result[color] = 1;
    result
}

fn mana(card: CardId, ability: u16, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    }
}

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn pay_if_needed(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn one_lands_fast_duals_use_other_lands_and_offer_each_printed_color() {
    let cases = [
        ("Blackcleave Cliffs", [2, 3]),
        ("Copperline Gorge", [3, 4]),
        ("Darkslick Shores", [1, 2]),
        ("Razorverge Thicket", [4, 0]),
        ("Seachrome Coast", [0, 1]),
    ];
    let player = Player::P0;
    for (name, colors) in cases {
        let mut early = scenario(player);
        let land = put(&mut early, player, name, Zone::Hand);
        for controller in [
            player,
            player,
            player.other(),
            player.other(),
            player.other(),
        ] {
            put(&mut early, controller, "Forest", Zone::Battlefield);
        }
        let mut late = early.clone();
        put(&mut late, player, "Forest", Zone::Battlefield);
        act(&mut late, Action::PlayLand { card: land });
        assert!(late.object_view(land).tapped, "{name}");
        assert!(
            !late
                .legal_actions()
                .contains(&mana(land, 0, colored(colors[0])))
        );
        act(&mut early, Action::PlayLand { card: land });
        assert!(!early.object_view(land).tapped, "{name}");
        for color in 0..6 {
            let action = mana(land, 0, colored(color));
            if colors.contains(&color) {
                let mut branch = early.clone();
                let before = branch.state.players[player.index()].mana[color];
                act(&mut branch, action);
                assert_eq!(branch.state.players[player.index()].mana[color], before + 1);
                assert!(branch.object_view(land).tapped, "{name}");
            } else {
                assert!(
                    !early.legal_actions().contains(&action),
                    "{name} offers color {color}"
                );
            }
        }
    }
}

#[test]
fn one_lands_spheres_enter_tapped_and_draw_after_paying_and_sacrificing() {
    let cases = [
        ("The Fair Basilica", 0),
        ("The Surgical Bay", 1),
        ("The Dross Pits", 2),
        ("The Autonomous Furnace", 3),
        ("The Hunter Maze", 4),
    ];
    let player = Player::P1;
    for (name, color) in cases {
        let mut game = scenario(player);
        let land = put(&mut game, player, name, Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        assert!(game.object_view(land).tapped, "{name}");
        game.state.objects[land as usize].tapped = false;
        let mut mana_branch = game.clone();
        let before = mana_branch.state.players[player.index()].mana[color];
        act(&mut mana_branch, mana(land, 0, colored(color)));
        assert_eq!(
            mana_branch.state.players[player.index()].mana[color],
            before + 1
        );
        game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
        reject(&mut game, activate(land, 1));
        game.state.players[player.index()].mana[color] = 1;
        act(&mut game, activate(land, 1));
        pay(&mut game);
        assert_eq!(game.object_view(land).zone, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    }
}

#[test]
fn one_lands_mirrex_has_entry_turn_mana_and_can_create_a_mite_later() {
    let player = Player::P0;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Mirrex", Zone::Hand);
    act(&mut game, Action::PlayLand { card: land });
    act(&mut game.clone(), mana(land, 0, COLORLESS));
    for color in 0..5 {
        act(&mut game.clone(), mana(land, 1, colored(color)));
    }
    game.state.turn += 1;
    game.state.entered_this_turn = None;
    reject(&mut game, mana(land, 1, colored(0)));
    act(&mut game, activate(land, 2));
    pay(&mut game);
    settle(&mut game);
    let token = game.controlled_token_ids(player).next().unwrap();
    let mite = game.object_view(token);
    assert_eq!(mite.name, "Phyrexian Mite Token");
    assert_eq!(mite.toxic, 1);
    assert_eq!(mite.keywords, Keywords::CANT_BLOCK);
}

#[test]
fn one_lands_facade_pays_only_oil_and_targets_a_controlled_artifact_or_creature() {
    let player = Player::P1;
    let mut game = scenario(player);
    let land = put(&mut game, player, "The Monumental Facade", Zone::Hand);
    let friend = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);
    act(&mut game, Action::PlayLand { card: land });
    assert_eq!(game.counter_count(land, CounterKind::Oil), 2);
    act(&mut game.clone(), mana(land, 0, COLORLESS));
    let cost = Action::AnnounceActivate {
        card: land,
        ability: 1,
        counter_payment: Counters::of(CounterKind::Oil, 1),
    };
    let mut combat = game.clone();
    combat.state.step = Step::BeginCombat;
    reject(&mut combat, cost.clone());
    act(&mut game, cost);
    reject(&mut game, target(enemy));
    act(&mut game, target(friend));
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(land, CounterKind::Oil), 1);
    assert_eq!(game.counter_count(friend, CounterKind::Oil), 1);
}

#[test]
fn one_lands_gardens_copy_keeps_incarnation_and_checks_exact_mana_value() {
    let player = Player::P0;
    let mut game = scenario(player);
    let garden = put(
        &mut game,
        player,
        "The Mycosynth Gardens",
        Zone::Battlefield,
    );
    let candy = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let prism = put(&mut game, player, "Prophetic Prism", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);
    let original = game.object_ref(garden);
    act(&mut game.clone(), mana(garden, 0, COLORLESS));
    choose(&mut game.clone(), |action| {
        matches!(action,
            Action::ActivateMana { card, ability: 1, production: [0, 1, 0, 0, 0, 0], .. } if *card == garden
        )
    });
    act(&mut game, activate(garden, 2));
    act(&mut game, Action::ChooseX { value: 1 });
    reject(&mut game, target(prism));
    reject(&mut game, target(enemy));
    act(&mut game, target(candy));
    pay(&mut game);
    let mut departed = game.clone();
    departed.move_object(candy, Zone::Exile);
    settle(&mut departed);
    assert_eq!(departed.object_view(garden).name, "The Mycosynth Gardens");
    settle(&mut game);
    assert_eq!(game.object_ref(garden), original);
    assert_eq!(game.object_view(garden).name, "Candy Trail");
    assert!(game.object_view(garden).tapped);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
}

#[test]
fn one_lands_seedcore_mana_checks_spell_type_and_boost_checks_both_stats() {
    let player = Player::P1;
    let mut game = scenario(player);
    let land = put(&mut game, player, "The Seedcore", Zone::Battlefield);
    let phyrexian = put(&mut game, player, "Ovika, Enigma Goliath", Zone::Hand);
    let nonphyrexian = put(&mut game, player, "Hill Giant", Zone::Hand);
    let instant = put(&mut game, player, "Shock", Zone::Hand);
    let one = put(
        &mut game,
        player.other(),
        "Llanowar Elves",
        Zone::Battlefield,
    );
    let oversized = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
    game.add_counter(oversized, CounterKind::PlusOne, 1);
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 5];
    act(&mut game.clone(), mana(land, 0, COLORLESS));
    let mut restricted = game.clone();
    act(&mut restricted, mana(land, 1, colored(3)));
    reject(&mut restricted, Action::AnnounceCast { card: nonphyrexian });
    reject(&mut restricted, Action::AnnounceCast { card: instant });
    cast(&mut restricted, phyrexian, None);
    settle(&mut restricted);
    assert_eq!(restricted.object_view(phyrexian).zone, Zone::Battlefield);

    game.state.players[player.other().index()].poison_counters = 2;
    reject(&mut game, activate(land, 2));
    game.state.players[player.other().index()].poison_counters = 3;
    act(&mut game, activate(land, 2));
    reject(&mut game, target(oversized));
    act(&mut game, target(one));
    pay_if_needed(&mut game);
    game.state.players[player.other().index()].poison_counters = 2;
    settle(&mut game);
    assert_eq!(stats(&game, one), (3, 2));
}
