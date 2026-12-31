//! BFZ black spells and permanents with distinctive timing and choice rules.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn draw_triggers(game: &mut Game, expected: usize) {
    assert_eq!(
        game.state.stack.len() + game.state.ordering_triggers.len(),
        expected
    );
    for _ in 0..expected {
        if !matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            break;
        }
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
    settle(game);
}

#[test]
fn ob_nixilis_pays_all_three_loyalty_costs_and_its_emblem_watches_both_players_draw() {
    let p = Player::P1;
    let q = p.other();
    let mut root = scenario(p);
    let walker = put(&mut root, p, "Ob Nixilis Reignited", Zone::Hand);
    let victim = put(&mut root, q, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut root, q, "Swamp", Zone::Battlefield);
    let top = put(&mut root, p, "Mountain", Zone::Library);
    cast(&mut root, walker, None);
    settle(&mut root);
    assert_eq!(root.counter_count(walker, CounterKind::Loyalty), 5);
    let activate = |ability| Action::AnnounceActivate {
        card: walker,
        ability,
        counter_payment: Counters::default(),
    };
    let aim = |target| Action::ChooseTarget { target };
    let pay_if_needed = |game: &mut Game| {
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(game);
        }
    };
    reject(&mut root, activate(2));

    let mut plus = root.clone();
    act(&mut plus, activate(0));
    pay_if_needed(&mut plus);
    assert_eq!(plus.counter_count(walker, CounterKind::Loyalty), 6);
    settle(&mut plus);
    assert_eq!(plus.object_view(top).zone, Zone::Hand);
    assert_eq!(plus.state.players[p.index()].life, 19);

    let mut destroy = root.clone();
    act(&mut destroy, activate(1));
    reject(&mut destroy, aim(Target::Card(land)));
    act(&mut destroy, aim(Target::Card(victim)));
    pay_if_needed(&mut destroy);
    assert_eq!(destroy.counter_count(walker, CounterKind::Loyalty), 2);
    settle(&mut destroy);
    assert_eq!(destroy.object_view(victim).zone, Zone::Graveyard);

    root.add_counter(walker, CounterKind::Loyalty, 3);
    act(&mut root, activate(2));
    reject(&mut root, aim(Target::Player(p)));
    act(&mut root, aim(Target::Player(q)));
    pay_if_needed(&mut root);
    settle(&mut root);
    assert_eq!(root.object_view(walker).zone, Zone::Graveyard);
    let emblems: Vec<_> = root
        .state
        .objects
        .iter()
        .filter(|object| object.zone == Zone::Command)
        .collect();
    assert_eq!(emblems.len(), 1);
    assert_eq!((emblems[0].owner, emblems[0].controller), (q, q));

    for (recipient, expected_life) in [(p, 16), (q, 10)] {
        let draw = put(&mut root, p, "Sign in Blood", Zone::Hand);
        cast(&mut root, draw, Some(Target::Player(recipient)));
        passes(&mut root);
        draw_triggers(&mut root, 2);
        assert_eq!(root.state.players[q.index()].life, expected_life);
    }
    assert_eq!(root.state.players[p.index()].life, 18);
    assert_eq!(root.state.players[q.index()].damage_received_this_turn, 0);
}

#[test]
fn drana_places_counters_before_normal_combat_damage_only_after_hitting_a_player() {
    let p = Player::P0;
    let q = p.other();
    let mut root = scenario(p);
    let drana = put(
        &mut root,
        p,
        "Drana, Liberator of Malakir",
        Zone::Battlefield,
    );
    let second_attacker = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let resting = put(&mut root, p, "Bear Cub", Zone::Battlefield);
    let walker = put(&mut root, q, "Narset, Parter of Veils", Zone::Battlefield);
    root.add_counter(walker, CounterKind::Loyalty, 5);
    assert!(
        root.keywords(drana)
            .contains(Keywords::FLYING.union(Keywords::FIRST_STRIKE))
    );
    for hits_player in [true, false] {
        let mut game = root.clone();
        game.begin_step(Step::BeginCombat);
        game.prepare_triggers();
        passes(&mut game);
        let attack = if hits_player {
            Action::Attack { card: drana }
        } else {
            Action::AttackPlaneswalker {
                card: drana,
                defender: game.object_ref(walker),
            }
        };
        act(&mut game, attack);
        act(
            &mut game,
            Action::Attack {
                card: second_attacker,
            },
        );
        act(&mut game, Action::FinishAttackers);
        passes(&mut game);
        act(&mut game, Action::FinishBlockers);
        passes(&mut game);
        assert_eq!(game.state.step, Step::FirstStrikeDamage);
        settle(&mut game);
        for card in [drana, second_attacker] {
            assert_eq!(
                game.counter_count(card, CounterKind::PlusOne),
                u64::from(hits_player)
            );
        }
        assert_eq!(game.counter_count(resting, CounterKind::PlusOne), 0);
        assert_eq!(
            game.state.players[q.index()].life,
            if hits_player { 18 } else { 20 }
        );
        passes(&mut game);
        assert_eq!(game.state.step, Step::CombatDamage);
        assert_eq!(
            game.state.players[q.index()].life,
            if hits_player { 15 } else { 18 }
        );
        assert_eq!(
            game.counter_count(walker, CounterKind::Loyalty),
            if hits_player { 5 } else { 3 }
        );
    }
}

#[test]
fn transgress_the_mind_reveals_the_hand_and_selects_three_or_greater_even_from_its_caster() {
    let p = Player::P1;
    let q = p.other();
    for victim in [p, q] {
        let mut game = scenario(p);
        let spell = put(&mut game, p, "Transgress the Mind", Zone::Hand);
        let high = put(&mut game, victim, "Colossal Dreadmaw", Zone::Hand);
        let three = put(&mut game, victim, "Divination", Zone::Hand);
        let low = put(&mut game, victim, "Negate", Zone::Hand);
        let land = put(&mut game, victim, "Forest", Zone::Hand);
        cast(&mut game, spell, Some(Target::Player(victim)));
        passes(&mut game);
        let view = game.observe(p);
        let candidates = view.hand_choice.unwrap().candidates;
        assert_eq!(candidates, [game.object_ref(high), game.object_ref(three)]);
        assert!(game.observe(q).hand_choice.is_none());
        for card in [high, three, low, land] {
            assert!(view.known_hand.contains(&game.object_ref(card)));
        }
        for card in [low, land] {
            let wrong = Some(game.object_ref(card));
            reject(&mut game, Action::ChooseHandCard { object: wrong });
        }
        reject(&mut game, Action::ChooseHandCard { object: None });
        let selected = Some(game.object_ref(three));
        act(&mut game, Action::ChooseHandCard { object: selected });
        settle(&mut game);
        assert_eq!(game.object_view(three).zone, Zone::Exile);
        for card in [high, low, land] {
            assert_eq!(game.object_view(card).zone, Zone::Hand);
        }
    }
}

#[test]
fn vampiric_rites_pays_black_mana_and_sacrifices_a_creature_to_gain_life_and_draw() {
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let rites = put(&mut game, p, "Vampiric Rites", Zone::Hand);
    let opposing = put(&mut game, q, "Grizzly Bears", Zone::Battlefield);
    let noncreature = put(&mut game, p, "Manalith", Zone::Battlefield);
    let drawn = put(&mut game, p, "Island", Zone::Library);
    cast(&mut game, rites, None);
    settle(&mut game);

    let announce = Action::AnnounceActivate {
        card: rites,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, announce.clone());
    let donor = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut game, announce.clone());
    game.state.players[p.index()].mana = [0, 0, 1, 0, 0, 1];
    act(&mut game, announce);
    for card in [opposing, noncreature] {
        let object = game.object_ref(card);
        reject(&mut game, Action::ChooseAdditionalCost { object });
    }
    let object = game.object_ref(donor);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    assert_eq!(game.state.players[p.index()].life, 20);
    assert_eq!(game.object_view(drawn).zone, Zone::Library);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 21);
    assert_eq!(game.object_view(drawn).zone, Zone::Hand);
    assert!(game.on_battlefield(opposing));
}
