//! Actual Core Set 2020 card wiring and cross-card interactions.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn advance(game: &mut Game, condition: impl Fn(&Game) -> bool) {
    for _ in 0..32 {
        if condition(game) {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("M20 choice or resolution exceeded 32 actions");
}

fn resolve(game: &mut Game) {
    advance(game, |game| {
        game.state.pending == Pending::Priority
            && game.state.stack.is_empty()
            && game.state.pending_triggers.is_empty()
            && game.state.resolving.is_none()
    });
}

fn announce_ability(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn pay_if_needed(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn green_and_multicolor_creature_stats_and_intrinsic_keywords_enter_through_a_cast() {
    let player = Player::P0;
    let rows = [
        ("Canopy Spider", (1, 3), Keywords::REACH),
        ("Centaur Courser", (3, 3), Keywords::NONE),
        ("Greenwood Sentinel", (2, 2), Keywords::VIGILANCE),
        ("Mammoth Spider", (3, 5), Keywords::REACH),
        ("Sedge Scorpion", (1, 1), Keywords::DEATHTOUCH),
        (
            "Lightning Stormkin",
            (2, 2),
            Keywords::FLYING.union(Keywords::HASTE),
        ),
        ("Woodland Mystic", (1, 1), Keywords::NONE),
    ];
    for (name, expected, keywords) in rows {
        let mut game = scenario(player);
        let card = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, card, None);
        settle(&mut game);
        assert!(game.on_battlefield(card), "{name}");
        assert_eq!(stats(&game, card), expected, "{name}");
        assert_eq!(game.keywords(card), keywords, "{name}");
        if name == "Woodland Mystic" {
            game.state.objects[card as usize].summoning_sick = false;
            game.state.players[player.index()].mana = [0; 6];
            let production = [0, 0, 0, 0, 1, 0];
            choose(&mut game, |action| {
                matches!(action, Action::ActivateMana { card: source, production: mana, .. } if *source == card && *mana == production)
                    || matches!(action, Action::TapMana { card: source } if *source == card)
            });
            assert_eq!(game.state.players[player.index()].mana, production);
            assert!(game.object_view(card).tapped);
        }
    }
}

#[test]
fn wolf_producers_grow_woodland_champion_and_the_saddle_attaches_to_its_wolf() {
    let player = Player::P1;
    let mut game = scenario(player);
    let champion = put(&mut game, player, "Woodland Champion", Zone::Hand);
    cast(&mut game, champion, None);
    settle(&mut game);

    let wolf_count = |game: &Game| {
        game.observe(player)
            .objects
            .iter()
            .filter(|object| {
                object.zone == Zone::Battlefield
                    && object.controller == player
                    && object.is_token()
                    && object.has_subtype("Wolf")
            })
            .count()
    };
    let pup = put(&mut game, player, "Ferocious Pup", Zone::Hand);
    cast(&mut game, pup, None);
    resolve(&mut game);
    assert_eq!((wolf_count(&game), stats(&game, pup)), (1, (0, 1)));
    assert_eq!(game.counter_count(champion, CounterKind::PlusOne), 1);

    let giant = put(&mut game, player, "Howling Giant", Zone::Hand);
    cast(&mut game, giant, None);
    resolve(&mut game);
    assert_eq!(wolf_count(&game), 3);
    assert!(game.keywords(giant).contains(Keywords::REACH));
    assert_eq!(game.counter_count(champion, CounterKind::PlusOne), 3);

    let aura = put(&mut game, player, "Wolfkin Bond", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(pup)));
    resolve(&mut game);
    assert_eq!(wolf_count(&game), 4);
    assert_eq!(stats(&game, pup), (2, 3));
    assert_eq!(game.counter_count(champion, CounterKind::PlusOne), 4);

    let saddle = put(&mut game, player, "Wolfrider's Saddle", Zone::Hand);
    cast(&mut game, saddle, None);
    resolve(&mut game);
    assert_eq!(wolf_count(&game), 5);
    assert_eq!(game.counter_count(champion, CounterKind::PlusOne), 5);
    let wolf = game.state.objects[saddle as usize]
        .attached_to
        .unwrap()
        .card;
    assert!(game.object_view(wolf).is_token());
    assert!(game.has_subtype(wolf, "Wolf"));
    assert_eq!(stats(&game, wolf), (3, 3));
    assert!(game.keywords(wolf).contains(Keywords::MAX_ONE_BLOCKER));

    act(&mut game, announce_ability(saddle, 0));
    act(&mut game, target(champion));
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, wolf), (2, 2));
    assert_eq!(stats(&game, champion), (8, 8));
    assert!(game.keywords(champion).contains(Keywords::MAX_ONE_BLOCKER));
}

#[test]
fn healer_natural_end_and_pulse_apply_their_life_gain_and_zone_changes() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let healer = put(&mut game, player, "Healer of the Glade", Zone::Hand);
    cast(&mut game, healer, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 23);

    let equipment = put(&mut game, opponent, "Short Bow", Zone::Battlefield);
    let destroy = put(&mut game, player, "Natural End", Zone::Hand);
    cast(&mut game, destroy, Some(Target::Card(equipment)));
    settle(&mut game);
    assert_eq!(game.object_view(equipment).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 26);

    let land = put(&mut game, opponent, "Forest", Zone::Graveyard);
    let pulse = put(&mut game, player, "Pulse of Murasa", Zone::Hand);
    cast(&mut game, pulse, Some(Target::Card(land)));
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    assert_eq!(game.object_view(land).owner, opponent);
    assert_eq!(game.state.players[player.index()].life, 32);
    assert_eq!(game.hand_count(opponent), 1);
}

#[test]
fn feral_invocation_casts_at_instant_speed_while_oakenform_waits_for_main_phase() {
    let player = Player::P0;
    let mut game = scenario(player.other());
    game.state.step = Step::End;
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let flash = put(&mut game, player, "Feral Invocation", Zone::Hand);
    let aura = put(&mut game, player, "Oakenform", Zone::Hand);
    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceCast { card: aura });
    cast(&mut game, flash, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(stats(&game, creature), (4, 4));
    pass_pair(&mut game);
    assert_eq!(game.state.active, player);
    advance(&mut game, |game| game.state.step == Step::Main1);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 2];
    cast(&mut game, aura, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(stats(&game, creature), (7, 7));
}

#[test]
fn barkhide_troll_spends_its_counter_and_sandwalla_observes_its_turn_limit() {
    let player = Player::P0;
    let mut game = scenario(player);
    let troll = put(&mut game, player, "Barkhide Troll", Zone::Hand);
    let lizard = put(&mut game, player, "Frilled Sandwalla", Zone::Hand);
    for card in [troll, lizard] {
        cast(&mut game, card, None);
        settle(&mut game);
    }
    assert_eq!(game.counter_count(troll, CounterKind::PlusOne), 1);
    let protection = Action::AnnounceActivate {
        card: troll,
        ability: 0,
        counter_payment: Counters::of(CounterKind::PlusOne, 1),
    };
    act(&mut game, protection.clone());
    pay_if_needed(&mut game);
    assert_eq!(game.counter_count(troll, CounterKind::PlusOne), 0);
    assert!(!game.keywords(troll).contains(Keywords::HEXPROOF));
    settle(&mut game);
    assert!(game.keywords(troll).contains(Keywords::HEXPROOF));
    reject(&mut game, protection);

    let pump = announce_ability(lizard, 0);
    act(&mut game, pump.clone());
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, lizard), (3, 3));
    reject(&mut game, pump.clone());
    game.state.step = Step::End;
    pass_pair(&mut game);
    assert_eq!(game.state.active, player.other());
    assert_eq!(stats(&game, lizard), (1, 1));
    assert!(!game.keywords(troll).contains(Keywords::HEXPROOF));
    act(&mut game, Action::Pass);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 1];
    assert!(game.legal_actions().contains(&pump));
}
