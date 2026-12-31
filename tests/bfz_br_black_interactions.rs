//! BFZ black spells and permanents with distinctive timing and choice rules.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn settle_counted_triggers(game: &mut Game, expected: usize) {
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
        settle_counted_triggers(&mut root, 2);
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
    game.state.objects[noncreature as usize].tapped = true;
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

#[test]
fn black_life_gain_triggers_keep_their_printed_amounts_targets_and_duration() {
    let p = Player::P0;
    let q = p.other();
    for name in ["Bloodbond Vampire", "Defiant Bloodlord", "Malakir Familiar"] {
        let mut game = scenario(p);
        let source = put(&mut game, p, name, Zone::Battlefield);
        for index in 1..=2 {
            let spell = put(&mut game, p, "Revitalize", Zone::Hand);
            cast(&mut game, spell, None);
            passes(&mut game);
            if name == "Defiant Bloodlord" {
                reject(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Player(p),
                    },
                );
                act(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Player(q),
                    },
                );
            }
            settle(&mut game);
            assert_eq!(game.state.players[p.index()].life, 20 + 3 * index);
            match name {
                "Bloodbond Vampire" => assert_eq!(
                    game.counter_count(source, CounterKind::PlusOne),
                    index as u64
                ),
                "Defiant Bloodlord" => {
                    assert!(game.keywords(source).contains(Keywords::FLYING));
                    assert_eq!(game.state.players[q.index()].life, 20 - 3 * index);
                    assert_eq!(game.state.players[q.index()].damage_received_this_turn, 0);
                }
                "Malakir Familiar" => {
                    assert!(
                        game.keywords(source)
                            .contains(Keywords::FLYING.union(Keywords::DEATHTOUCH))
                    );
                    assert_eq!(stats(&game, source), (2 + index, 1 + index));
                }
                _ => unreachable!(),
            }
        }
        game.finish_cleanup();
        match name {
            "Bloodbond Vampire" => assert_eq!(stats(&game, source), (5, 5)),
            "Malakir Familiar" => assert_eq!(stats(&game, source), (2, 1)),
            _ => (),
        }
    }
}

#[test]
fn hagra_sharpshooter_pays_four_and_black_to_shrink_a_creature_until_cleanup() {
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let sharpshooter = put(&mut game, p, "Hagra Sharpshooter", Zone::Battlefield);
    let target = put(&mut game, q, "Hill Giant", Zone::Battlefield);
    let announce = Action::AnnounceActivate {
        card: sharpshooter,
        ability: 0,
        counter_payment: Counters::default(),
    };
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 5];
    reject(&mut game, announce.clone());
    game.state.players[p.index()].mana = [0, 0, 1, 0, 0, 4];
    act(&mut game, announce);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    assert_eq!(stats(&game, target), (2, 2));
    game.finish_cleanup();
    assert_eq!(stats(&game, target), (3, 3));
}

#[test]
fn silent_skimmer_makes_the_defending_player_lose_life_even_when_attacking_a_planeswalker() {
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let skimmer = put(&mut game, p, "Silent Skimmer", Zone::Battlefield);
    let walker = put(&mut game, q, "Narset, Parter of Veils", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 5);
    assert_eq!(stats(&game, skimmer), (0, 4));
    assert!(game.keywords(skimmer).contains(Keywords::FLYING));
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    passes(&mut game);
    let defender = game.object_ref(walker);
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: skimmer,
            defender,
        },
    );
    act(&mut game, Action::FinishAttackers);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 5);
    assert_eq!(game.state.players[q.index()].life, 18);
    assert_eq!(game.state.players[q.index()].damage_received_this_turn, 0);
}

#[test]
fn skitterskin_can_regenerate_only_if_it_has_another_colorless_creature_when_activated() {
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let skin = put(&mut game, p, "Skitterskin", Zone::Battlefield);
    put(&mut game, p, "Bear Cub", Zone::Battlefield);
    put(&mut game, p, "Manalith", Zone::Battlefield);
    assert!(game.keywords(skin).contains(Keywords::CANT_BLOCK));
    let activate = Action::AnnounceActivate {
        card: skin,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, activate.clone());
    let donor = put(&mut game, p, "Ornithopter", Zone::Battlefield);
    game.state.players[p.index()].mana = [0, 0, 1, 0, 0, 1];
    game.state.objects[skin as usize].damage = 2;
    act(&mut game, activate.clone());
    pay(&mut game);
    act(&mut game, Action::Pass);
    let bounce = put(&mut game, q, "Unsummon", Zone::Hand);
    cast(&mut game, bounce, Some(Target::Card(donor)));
    settle(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Hand);

    game.state.players[p.index()].mana = [0, 0, 2, 0, 0, 1];
    reject(&mut game, activate);
    let murder = put(&mut game, p, "Murder", Zone::Hand);
    cast(&mut game, murder, Some(Target::Card(skin)));
    settle(&mut game);
    assert!(game.on_battlefield(skin));
    assert!(game.object_view(skin).tapped);
    assert_eq!(game.object_view(skin).damage, 0);
}

#[test]
fn smothering_abomination_draws_for_actual_sacrifices_including_itself() {
    let p = Player::P0;
    let mut root = scenario(p);
    let source = put(&mut root, p, "Smothering Abomination", Zone::Battlefield);
    let donor = put(&mut root, p, "Bear Cub", Zone::Battlefield);
    assert!(root.keywords(source).contains(Keywords::FLYING));
    let drawn = put(&mut root, p, "Island", Zone::Library);

    let mut destruction = root.clone();
    let murder = put(&mut destruction, p, "Murder", Zone::Hand);
    cast(&mut destruction, murder, Some(Target::Card(donor)));
    settle(&mut destruction);
    assert_eq!(destruction.object_view(drawn).zone, Zone::Library);

    root.begin_step(Step::Upkeep);
    root.prepare_triggers();
    passes(&mut root);
    for sacrificed in [donor, source] {
        let mut game = root.clone();
        let object = game.object_ref(sacrificed);
        act(&mut game, Action::Sacrifice { object });
        settle(&mut game);
        assert_eq!(game.object_view(sacrificed).zone, Zone::Graveyard);
        assert_eq!(game.object_view(drawn).zone, Zone::Hand);
        assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    }
}

#[test]
fn zulaport_cutthroat_counts_itself_and_other_own_creatures_that_die_together() {
    let p = Player::P0;
    let q = p.other();
    let mut root = scenario(p);
    let cutthroat = put(&mut root, p, "Zulaport Cutthroat", Zone::Battlefield);
    let own = put(&mut root, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut root, q, "Grizzly Bears", Zone::Battlefield);
    let destroy = put(&mut root, p, "Day of Judgment", Zone::Hand);
    for replaced in [false, true] {
        let mut game = root.clone();
        if replaced {
            let rest = put(&mut game, p, "Rest in Peace", Zone::Hand);
            cast(&mut game, rest, None);
            settle(&mut game);
        }
        cast(&mut game, destroy, None);
        passes(&mut game);
        settle_counted_triggers(&mut game, if replaced { 0 } else { 2 });
        for card in [cutthroat, own, enemy] {
            assert_eq!(
                game.object_view(card).zone,
                if replaced {
                    Zone::Exile
                } else {
                    Zone::Graveyard
                }
            );
        }
        let change = if replaced { 0 } else { 2 };
        assert_eq!(game.state.players[p.index()].life, 20 + change);
        assert_eq!(game.state.players[q.index()].life, 20 - change);
        assert_eq!(game.state.players[q.index()].damage_received_this_turn, 0);
    }
}
