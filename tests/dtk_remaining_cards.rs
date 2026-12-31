use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn select_target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn produce(card: CardId, ability: u16, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability,
        production,
        payment: [0; 6],
        counter_payment: Counters::default(),
    }
}

#[test]
fn each_monument_produces_its_two_colors_and_temporarily_becomes_its_dragon() {
    for (name, first, second) in [
        ("Atarka Monument", 3, 4),
        ("Dromoka Monument", 4, 0),
        ("Kolaghan Monument", 2, 3),
        ("Ojutai Monument", 0, 1),
        ("Silumgar Monument", 1, 2),
    ] {
        let mut game = scenario(P);
        let source = put(&mut game, P, name, Zone::Battlefield);
        let reference = game.object_ref(source);
        for (ability, color) in [(0, first), (1, second)] {
            let mut branch = game.clone();
            branch.state.players[P.index()].mana = [0; 6];
            let mut expected = [0; 6];
            expected[color] = 1;
            act(&mut branch, produce(source, ability, expected));
            assert_eq!(branch.state.players[P.index()].mana, expected, "{name}");
            assert!(branch.object_view(source).tapped);
        }
        let mut payment = [0; 6];
        payment[5] = 5;
        payment[second] = 1;
        game.state.players[P.index()].mana = payment;
        reject(&mut game, activation(source, 2));
        payment[first] = 1;
        payment[5] = 4;
        game.state.players[P.index()].mana = payment;
        act(&mut game, activation(source, 2));
        act(&mut game, Action::PayCosts { payment });
        settle(&mut game);
        let dragon = game.object_view(source);
        assert_eq!(dragon.reference, reference);
        assert_eq!(dragon.kinds, ARTIFACT_KIND | CREATURE_KIND, "{name}");
        assert_eq!(dragon.colors, (1 << first) | (1 << second));
        assert_eq!((dragon.power, dragon.toughness), (4, 4));
        assert!(dragon.has_subtype("Dragon"));
        assert!(dragon.keywords.contains(Keywords::FLYING));
        game.finish_cleanup();
        assert_eq!(game.object_view(source).kinds, ARTIFACT_KIND);
        assert!(!game.object_view(source).keywords.contains(Keywords::FLYING));
    }
}

#[test]
fn dragonloft_idol_uses_the_live_presence_of_a_controlled_dragon_once() {
    let mut game = scenario(P);
    let idol = put(&mut game, P, "Dragonloft Idol", Zone::Battlefield);
    let hostile = put(&mut game, Q, "Shivan Dragon", Zone::Battlefield);
    let bonus = Keywords::FLYING.union(Keywords::TRAMPLE);
    assert_eq!(stats(&game, idol), (3, 3));
    assert!(!game.keywords(idol).intersects(bonus));
    let own = put(&mut game, P, "Shivan Dragon", Zone::Battlefield);
    game.change_controller(game.object_ref(hostile), P);
    assert_eq!(stats(&game, idol), (4, 4));
    assert!(game.keywords(idol).contains(bonus));
    game.move_object(own, Zone::Graveyard);
    assert_eq!(stats(&game, idol), (4, 4));
    game.change_controller(game.object_ref(hostile), Q);
    assert_eq!(stats(&game, idol), (3, 3));
    assert!(!game.keywords(idol).intersects(bonus));
}

#[test]
fn gate_smasher_equips_for_three_and_only_stays_on_a_large_creature() {
    let mut game = scenario(P);
    let gear = put(&mut game, P, "Gate Smasher", Zone::Battlefield);
    let small = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let large = put(&mut game, P, "Giant Spider", Zone::Battlefield);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut game, activation(gear, 0));
    game.state.players[P.index()].mana[5] = 3;
    let mut unsuitable = game.clone();
    act(&mut unsuitable, activation(gear, 0));
    select_target(&mut unsuitable, small);
    pay(&mut unsuitable);
    settle(&mut unsuitable);
    assert_eq!(unsuitable.object_view(gear).attached_to, None);

    act(&mut game, activation(gear, 0));
    select_target(&mut game, large);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(
        game.object_view(gear).attached_to,
        Some(game.object_ref(large))
    );
    assert_eq!(stats(&game, large), (5, 4));
    assert!(game.keywords(large).contains(Keywords::TRAMPLE));
    game.add_counter(large, CounterKind::MinusOne, 1);
    game.state_based_actions();
    assert_eq!(stats(&game, large), (1, 3));
    assert!(!game.keywords(large).contains(Keywords::TRAMPLE));
    assert_eq!(game.object_view(gear).attached_to, None);
}

#[test]
fn haven_keeps_its_dragon_mana_restricted_and_recovers_either_owned_type() {
    let mut game = scenario(P);
    let land = put(
        &mut game,
        P,
        "Haven of the Spirit Dragon",
        Zone::Battlefield,
    );
    let dragon_spell = put(&mut game, P, "Dragon Egg", Zone::Hand);
    let non_dragon = put(&mut game, P, "Vampire Nighthawk", Zone::Hand);
    let dragon_card = put(&mut game, P, "Shivan Dragon", Zone::Graveyard);
    let ugin = put(&mut game, P, "Ugin, the Spirit Dragon", Zone::Graveyard);
    let wrong = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let hostile = put(&mut game, Q, "Dragon Egg", Zone::Graveyard);
    game.state.players[P.index()].mana = [0; 6];
    let mut colorless = game.clone();
    act(&mut colorless, produce(land, 0, [0, 0, 0, 0, 0, 1]));
    assert_eq!(colorless.state.players[P.index()].mana, [0, 0, 0, 0, 0, 1]);
    assert!(colorless.observe(P).mana_lots.is_empty());
    for color in 0..5 {
        let mut branch = game.clone();
        let mut production = [0; 6];
        production[color] = 1;
        act(&mut branch, produce(land, 1, production));
        assert_eq!(branch.observe(P).mana_lots.len(), 1);
        assert_eq!(branch.observe(P).mana_lots[0].amounts, production);
    }

    let mut black = game.clone();
    black.state.players[P.index()].mana = [0, 0, 1, 0, 0, 2];
    act(&mut black, produce(land, 1, [0, 0, 1, 0, 0, 0]));
    reject(&mut black, Action::AnnounceCast { card: non_dragon });

    let mut mana = game.clone();
    mana.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    act(&mut mana, produce(land, 1, [0, 0, 0, 1, 0, 0]));
    cast(&mut mana, dragon_spell, None);
    settle(&mut mana);
    assert!(mana.on_battlefield(dragon_spell));

    for recipient in [dragon_card, ugin] {
        let mut branch = game.clone();
        branch.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
        act(&mut branch, activation(land, 2));
        for ineligible in [wrong, hostile] {
            reject(
                &mut branch,
                Action::ChooseTarget {
                    target: Target::Card(ineligible),
                },
            );
        }
        select_target(&mut branch, recipient);
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(branch.object_view(recipient).zone, Zone::Hand);
        assert_eq!(branch.object_view(land).zone, Zone::Graveyard);
    }
}

#[test]
fn stormrider_rig_can_attach_to_the_exact_entrant_or_equip_normally() {
    let mut game = scenario(P);
    let rig = put(&mut game, P, "Stormrider Rig", Zone::Battlefield);
    let incumbent = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let entrant = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    act(&mut game, activation(rig, 0));
    select_target(&mut game, incumbent);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, incumbent), (3, 3));
    cast(&mut game, entrant, None);
    passes(&mut game);
    passes(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(
        decline.object_view(rig).attached_to,
        Some(decline.object_ref(incumbent))
    );
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(
        game.object_view(rig).attached_to,
        Some(game.object_ref(entrant))
    );
    assert_eq!(stats(&game, entrant), (3, 3));
    assert_eq!(stats(&game, incumbent), (2, 2));
}

#[test]
fn tapestry_needs_an_actual_noncreature_cast_and_pays_to_tap_for_one_card() {
    let mut game = scenario(P);
    let source = put(&mut game, P, "Tapestry of the Ages", Zone::Battlefield);
    let bear = put(&mut game, P, "Bear Cub", Zone::Hand);
    let growth = put(&mut game, P, "Giant Growth", Zone::Hand);
    reject(&mut game, activation(source, 0));
    cast(&mut game, bear, None);
    settle(&mut game);
    reject(&mut game, activation(source, 0));
    cast(&mut game, growth, Some(Target::Card(bear)));
    settle(&mut game);
    let before = game.hand_count(P);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 2];
    act(&mut game, activation(source, 0));
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(source).tapped);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    assert_eq!(game.hand_count(P), before + 1);
}
