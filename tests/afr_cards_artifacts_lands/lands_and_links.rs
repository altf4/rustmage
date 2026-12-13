use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn apply_indexed(game: &mut Game, action: &Action) {
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == action)
        .unwrap();
    game.apply_index(game.actor().unwrap(), game.revision(), index)
        .unwrap();
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn mana(card: CardId, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    }
}

fn entry_color(color: ChoiceColor) -> Action {
    Action::ChooseEntryValue {
        value: EntryChoiceValue::Color(color),
    }
}

const BLUE: Mana = [0, 1, 0, 0, 0, 0];

#[test]
fn competing_discard_triggers_link_to_one_incarnation_and_its_paid_return_survives_reentry() {
    for p in [Player::P0, Player::P1] {
        let mut root = scenario(p);
        let a = put(&mut root, p, "Bag of Holding", Zone::Battlefield);
        let b = put(&mut root, p, "Bag of Holding", Zone::Battlefield);
        let discard = put(&mut root, p, "Opt", Zone::Hand);
        root.state.players[p.index()].mana = [0, 0, 0, 0, 0, 8];
        root.discard_batch(&[discard], None);
        root.prepare_triggers();
        let saved = root.snapshot();
        for (first_to_stack, winner) in [(a, b), (b, a)] {
            let mut game = root.clone();
            let first = game
                .state
                .ordering_triggers
                .iter()
                .find(|t| t.source.is_some_and(|s| s.id == first_to_stack))
                .unwrap()
                .id;
            let action = Action::PutTrigger { id: first };
            let mut replay = game.clone();
            apply_indexed(&mut replay, &action);
            act(&mut game, action);
            assert_eq!(game.snapshot(), replay.snapshot());
            while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
                choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
            }
            settle(&mut game);
            let linked = game.observe(p.other()).linked_exile;
            assert_eq!(linked.len(), 1);
            assert_eq!(linked[0].source, game.object_ref(winner));
            assert_eq!(linked[0].exiled, game.object_ref(discard));
            act(&mut game, activate(first_to_stack, 1));
            pay(&mut game);
            settle(&mut game);
            assert_eq!(game.object_view(discard).zone, Zone::Exile);
            let incarnation = game.object_ref(winner);
            act(&mut game, activate(winner, 1));
            pay(&mut game);
            assert_eq!(game.object_view(winner).zone, Zone::Graveyard);
            assert_eq!(game.state.players[p.index()].mana, [0; 6]);
            game.move_object(winner, Zone::Battlefield);
            assert_ne!(game.object_ref(winner), incarnation);
            settle(&mut game);
            assert_eq!(game.object_view(discard).zone, Zone::Hand);
            replay.restore(&saved).unwrap();
            assert_eq!(replay.snapshot(), root.snapshot());
        }
    }
}

#[test]
fn the_reveal_is_optional_even_with_a_dragon_and_the_chosen_color_lasts_for_one_incarnation() {
    let p = Player::P1;
    for (board, hand, reveal, tapped) in [
        (false, false, false, true),
        (false, true, false, true),
        (false, true, true, false),
        (true, true, false, false),
        (true, true, true, false),
    ] {
        let mut game = scenario(p);
        if board {
            put(&mut game, p, "Shivan Dragon", Zone::Battlefield);
        }
        put(&mut game, p.other(), "Shivan Dragon", Zone::Battlefield);
        let dragon = hand.then(|| put(&mut game, p, "Shivan Dragon", Zone::Hand));
        let land = put(&mut game, p, "Temple of the Dragon Queen", Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        let chosen = dragon.map(|id| game.object_ref(id)).filter(|_| reveal);
        act(&mut game, Action::ChooseEntryBehold { object: chosen });
        for color in ChoiceColor::ALL {
            assert!(game.legal_actions().contains(&entry_color(color)));
        }
        act(&mut game, entry_color(ChoiceColor::Blue));
        assert_eq!(game.object_view(land).tapped, tapped);
        if let Some(id) = dragon {
            assert_eq!(
                game.observe(p.other())
                    .known_hand
                    .contains(&game.object_ref(id)),
                reveal
            );
        }
        if tapped {
            reject(&mut game, mana(land, BLUE));
            game.untap_objects(&[land], untap_rules::UntapCause::Effect);
        }
        reject(&mut game, mana(land, [1, 0, 0, 0, 0, 0]));
        act(&mut game, mana(land, BLUE));
        let original = game.object_ref(land);
        game.move_object(land, Zone::Exile);
        let movement = game.entry_move(land, Zone::Battlefield, true);
        game.stage_entries(vec![movement], None);
        assert!(game.advance_entries());
        act(&mut game, Action::ChooseEntryBehold { object: None });
        act(&mut game, entry_color(ChoiceColor::Green));
        assert_ne!(game.object_ref(land), original);
        assert!(game.object_view(land).tapped);
        game.untap_objects(&[land], untap_rules::UntapCause::Effect);
        reject(&mut game, mana(land, BLUE));
        act(&mut game, mana(land, [0, 0, 0, 0, 1, 0]));
    }
}

#[test]
fn each_attack_grant_creates_a_tapped_goblin_with_an_independent_defender_and_no_declaration() {
    let p = Player::P1;
    let mut game = scenario(p);
    let land = put(&mut game, p, "Den of the Bugbear", Zone::Battlefield);
    let walker = put(
        &mut game,
        p.other(),
        "Kaito, Cunning Infiltrator",
        Zone::Battlefield,
    );
    game.set_counters(walker, Counters::of(CounterKind::Loyalty, 4));
    for _ in 0..2 {
        act(&mut game, activate(land, 1));
        pay(&mut game);
        settle(&mut game);
    }
    game.begin_step(Step::BeginCombat);
    pass_pair(&mut game);
    act(&mut game, Action::Attack { card: land });
    act(&mut game, Action::FinishAttackers);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    assert_eq!(game.state.stack.len(), 2);
    let defenders = [
        CombatDefender::Planeswalker(game.object_ref(walker)),
        CombatDefender::Player(p.other()),
    ];
    for defender in defenders {
        pass_pair(&mut game);
        act(&mut game, Action::ChooseMobilizeDefender { defender });
    }
    let mut tokens = game.state.attackers.iter().filter(|a| a.card != land);
    for defender in defenders {
        let attacker = tokens.next().expect("one token from each grant");
        assert_eq!(attacker.defender, Some(defender));
        assert!(game.object_view(attacker.card).tapped);
        assert!(game.has_subtype(attacker.card, "Goblin"));
        assert_eq!(stats(&game, attacker.card), (1, 1));
        assert_eq!(game.object_view(attacker.card).colors, 8);
    }
    assert!(tokens.next().is_none());
    assert_eq!(game.declared_attackers_this_turn(p), 1);
    assert!(game.state.stack.is_empty());
}

fn put_triggers(g: &mut Game) {
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(g, |a| matches!(a, Action::PutTrigger { .. }));
    }
}

fn animate_twice(g: &mut Game, card: CardId) {
    for _ in 0..2 {
        act(g, activate(card, 1));
        pay(g);
        settle(g);
    }
}

#[test]
fn each_animation_grants_an_independent_ward_against_the_opponents_spell() {
    for player in [Player::P0, Player::P1] {
        let mut g = scenario(player);
        let land = put(&mut g, player, "Hall of Storm Giants", Zone::Battlefield);
        animate_twice(&mut g, land);
        let mut own = g.clone();
        let own_spell = put(&mut own, player, "Unsummon", Zone::Hand);
        cast(&mut own, own_spell, Some(Target::Card(land)));
        assert_eq!(own.state.stack.len(), 1);
        act(&mut g, Action::Pass);
        let bounce = put(&mut g, player.other(), "Unsummon", Zone::Hand);
        cast(&mut g, bounce, Some(Target::Card(land)));
        put_triggers(&mut g);
        assert_eq!(g.state.stack.len(), 3);
        for pay_ward in [true, false] {
            act(&mut g, Action::Pass);
            act(&mut g, Action::Pass);
            assert_eq!(
                g.observe(player.other())
                    .resolution_payment
                    .unwrap()
                    .cost
                    .generic,
                3
            );
            if pay_ward {
                choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
            } else {
                act(&mut g, Action::DeclineResolutionMana);
            }
        }
        assert!(g.on_battlefield(land));
        assert_eq!(g.object_view(bounce).zone, Zone::Graveyard);
    }
}

#[test]
fn repeated_attacking_land_grants_target_only_the_original_defenders_graveyard() {
    for player in [Player::P0, Player::P1] {
        let mut g = scenario(player);
        let land = put(&mut g, player, "Hive of the Eye Tyrant", Zone::Battlefield);
        let own = put(&mut g, player, "Forest", Zone::Graveyard);
        let first = put(&mut g, player.other(), "Forest", Zone::Graveyard);
        let second = put(&mut g, player.other(), "Murder", Zone::Graveyard);
        animate_twice(&mut g, land);
        g.begin_step(Step::BeginCombat);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Attack { card: land });
        act(&mut g, Action::FinishAttackers);
        for card in [first, second] {
            put_triggers(&mut g);
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(own),
                },
            );
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(card),
                },
            );
        }
        assert_eq!(g.state.stack.len(), 2);
        g.move_object(second, Zone::Hand);
        settle(&mut g);
        assert_eq!(g.object_view(first).zone, Zone::Exile);
        assert_eq!(g.object_view(second).zone, Zone::Hand);
        assert_eq!(g.object_view(own).zone, Zone::Graveyard);
    }
}

#[test]
fn reactivation_replaces_the_positive_x_base_and_preserves_land_mana_until_cleanup() {
    for player in [Player::P0, Player::P1] {
        let mut g = scenario(player);
        let land = put(&mut g, player, "Lair of the Hydra", Zone::Battlefield);
        for x in [4, 1] {
            act(&mut g, activate(land, 1));
            reject(&mut g, Action::ChooseX { value: 0 });
            act(&mut g, Action::ChooseX { value: x });
            pay(&mut g);
            settle(&mut g);
            let view = g.object_view(land);
            assert_eq!(view.kinds & 3, 3);
            assert_eq!(view.colors, 16);
            assert!(g.has_subtype(land, "Hydra"));
            assert_eq!(stats(&g, land), (i128::from(x), i128::from(x)));
            assert!(
                g.legal_actions()
                    .iter()
                    .any(|a| matches!(a, Action::ActivateMana { card, ability: 0, .. } if *card == land))
            );
        }
        g.finish_cleanup();
        assert_eq!(g.object_view(land).kinds & 3, 2);
        assert!(!g.has_subtype(land, "Hydra"));
    }
}
