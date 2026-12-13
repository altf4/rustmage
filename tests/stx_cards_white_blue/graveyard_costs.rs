use super::*;
use rustmage::CastCostClause;

fn choose_object_cost(game: &mut Game, payer: Player, chosen: CardId, forbidden: &[CardId]) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if game.legal_actions().contains(&Action::BeginOrderedCosts) {
        act(game, Action::BeginOrderedCosts);
        let clauses = game.observe(payer).cast_costs.unwrap();
        let slot = clauses
            .clauses
            .iter()
            .position(|row| row.clause == CastCostClause::Additional)
            .unwrap();
        act(
            game,
            Action::ChooseCastCost {
                clause: slot as u16,
            },
        );
    }
    for &id in forbidden {
        let object = visible(game, payer, id).reference;
        reject(game, Action::ChooseAdditionalCost { object });
    }
    let object = visible(game, payer, chosen).reference;
    act(game, Action::ChooseAdditionalCost { object });
    for _ in 0..8 {
        if game.observe(payer).decision == "priority" || !game.observe(payer).stack.is_empty() {
            break;
        }
        choose(game, |a| {
            matches!(a, Action::PayCosts { .. } | Action::ChooseCastCost { .. })
        });
    }
}

#[test]
fn three_graveyard_activations_have_distinct_costs_conditions_and_destinations() {
    let p = Player::P0;
    for name in [
        "Pilgrim of the Ages",
        "Brackish Trudge",
        "Unwilling Ingredient",
    ] {
        let mut game = scenario(p);
        let living = put(&mut game, p, name, Zone::Battlefield);
        let source = put(&mut game, p, name, Zone::Graveyard);
        let other = put(&mut game, p.other(), name, Zone::Graveyard);
        let option = activate(source, 0);
        reject(&mut game, activate(living, 0));
        reject(&mut game, activate(other, 0));
        if name == "Brackish Trudge" {
            reject(&mut game, option.clone());
            let loss = put(&mut game, p, "Shock", Zone::Hand);
            // A settled life gain, even when followed by a loss, meets the condition.
            let gain = put(&mut game, p, "Environmental Sciences", Zone::Hand);
            cast(&mut game, gain, None);
            passes(&mut game);
            act(&mut game, Action::FinishSearch);
            settle(&mut game);
            cast(&mut game, loss, Some(Target::Player(p)));
            settle(&mut game);
            assert_eq!(game.observe(p).players[p.index()].life, 20);
        }
        if name == "Unwilling Ingredient" {
            assert!(
                visible(&game, p, living)
                    .keywords
                    .contains(Keywords::MENACE)
            );
        }
        act(&mut game, option);
        let price = match name {
            "Pilgrim of the Ages" => [0, 0, 0, 0, 0, 6],
            "Brackish Trudge" => [0, 0, 1, 0, 0, 1],
            _ => [0, 0, 1, 0, 0, 2],
        };
        act(&mut game, Action::PayCosts { payment: price });
        let before = visible(&game, p, source);
        assert_eq!(
            before.zone,
            if name == "Unwilling Ingredient" {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
        settle(&mut game);
        if name == "Unwilling Ingredient" {
            assert_eq!(game.observe(p).players[p.index()].life, 19);
            assert_eq!(game.observe(p).players[p.index()].cards_drawn_this_turn, 1);
        } else {
            assert_eq!(visible(&game, p, source).zone, Zone::Hand);
            if name == "Brackish Trudge" {
                cast(&mut game, source, None);
                settle(&mut game);
                assert!(visible(&game, p, source).tapped);
            }
        }
    }
}

#[test]
fn pilgrim_searches_for_a_basic_plains_and_rescuer_returns_only_an_eligible_own_creature() {
    let p = Player::P1;
    let mut game = scenario(p);
    let pilgrim = put(&mut game, p, "Pilgrim of the Ages", Zone::Hand);
    let plains = put(&mut game, p, "Plains", Zone::Library);
    let other_type = put(&mut game, p, "Island", Zone::Library);
    let nonbasic = put(&mut game, p, "Sacred Foundry", Zone::Library);
    cast(&mut game, pilgrim, None);
    for _ in 0..12 {
        if game
            .legal_actions()
            .contains(&Action::ChooseSearch { card: plains })
        {
            break;
        }
        choose(&mut game, |a| {
            matches!(
                a,
                Action::Pass | Action::ChooseOptional { accept: true } | Action::PutTrigger { .. }
            )
        });
    }
    for id in [other_type, nonbasic] {
        reject(&mut game, Action::ChooseSearch { card: id });
    }
    act(&mut game, Action::ChooseSearch { card: plains });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert!(
        game.observe(p.other())
            .known_hand
            .contains(&visible(&game, p, plains).reference)
    );
    let source = put(&mut game, p, "Pillardrop Rescuer", Zone::Hand);
    let creature = put(&mut game, p, "Pilgrim of the Ages", Zone::Graveyard);
    let expensive = put(&mut game, p, "Hill Giant", Zone::Graveyard);
    let opposing = put(&mut game, p.other(), "Grizzly Bears", Zone::Graveyard);
    let wrong = put(&mut game, p, "Shock", Zone::Graveyard);
    cast(&mut game, source, None);
    reach(&mut game, &target(creature));
    for id in [expensive, opposing, wrong] {
        reject(&mut game, target(id));
    }
    act(&mut game, target(creature));
    finish_if_asked(&mut game);
    settle(&mut game);
    assert_eq!(visible(&game, p, creature).zone, Zone::Hand);
    assert!(
        visible(&game, p, source)
            .keywords
            .contains(Keywords::FLYING)
    );
}

#[test]
fn stonerise_uses_its_own_graveyard_to_give_either_players_creature_flying() {
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let source = put(&mut game, p, "Stonerise Spirit", Zone::Battlefield);
    let victim = put(&mut game, q, "Grizzly Bears", Zone::Battlefield);
    let fuel = put(&mut game, p, "Forest", Zone::Graveyard);
    let other = put(&mut game, q, "Island", Zone::Graveyard);
    assert!(
        visible(&game, p, source)
            .keywords
            .contains(Keywords::FLYING)
    );
    act(&mut game, activate(source, 0));
    act(&mut game, target(victim));
    choose_object_cost(&mut game, p, fuel, &[other]);
    assert_eq!(visible(&game, p, fuel).zone, Zone::Exile);
    assert!(
        !visible(&game, p, victim)
            .keywords
            .contains(Keywords::FLYING)
    );
    settle(&mut game);
    assert!(
        visible(&game, p, victim)
            .keywords
            .contains(Keywords::FLYING)
    );
    next_main(&mut game, q);
    assert!(
        !visible(&game, p, victim)
            .keywords
            .contains(Keywords::FLYING)
    );
}

#[test]
fn a_paid_creature_can_be_the_target_of_fumes_but_a_dissector_cannot_sacrifice_itself() {
    let p = Player::P0;
    let q = p.other();
    for name in ["Necrotic Fumes", "Novice Dissector"] {
        let mut root = scenario(p);
        let fumes = name == "Necrotic Fumes";
        let source = put(
            &mut root,
            p,
            name,
            if fumes { Zone::Hand } else { Zone::Battlefield },
        );
        let enemy = put(&mut root, q, "Grizzly Bears", Zone::Battlefield);
        let land = put(&mut root, p, "Plains", Zone::Battlefield);
        let propose = if fumes {
            Action::AnnounceCast { card: source }
        } else {
            activate(source, 0)
        };
        reject(&mut root, propose.clone());
        let cost = put(&mut root, p, "Goblin Piker", Zone::Battlefield);
        for aimed in [enemy, cost] {
            let mut game = root.clone();
            act(&mut game, propose.clone());
            act(&mut game, target(aimed));
            let mut exclusions = vec![land, enemy];
            if !fumes {
                exclusions.push(source);
            }
            choose_object_cost(&mut game, p, cost, &exclusions);
            assert_eq!(
                visible(&game, p, cost).zone,
                if fumes { Zone::Exile } else { Zone::Graveyard }
            );
            settle(&mut game);
            let other = visible(&game, p, enemy);
            if aimed == enemy && fumes {
                assert_eq!(other.zone, Zone::Exile);
            } else {
                assert_eq!(other.zone, Zone::Battlefield);
                assert_eq!(
                    other.counters.get(CounterKind::PlusOne),
                    u64::from(aimed == enemy)
                );
            }
        }
        if !fumes {
            let instant = put(&mut root, p, "Shock", Zone::Hand);
            cast(&mut root, instant, Some(Target::Player(q)));
            reject(&mut root, propose);
        }
    }
}

#[test]
fn a_students_entry_counter_and_death_transfer_preserve_each_kind_and_the_coach_filters_for_plus() {
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let pupil = put(&mut game, p, "Star Pupil", Zone::Hand);
    let coach = put(&mut game, p, "Dueling Coach", Zone::Battlefield);
    let only_stun = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let other = put(&mut game, q, "Grizzly Bears", Zone::Battlefield);
    let death = put(&mut game, p, "Murder", Zone::Hand);
    cast(&mut game, pupil, None);
    settle(&mut game);
    assert_eq!(
        visible(&game, p, pupil).counters.get(CounterKind::PlusOne),
        1
    );
    game.add_counter(pupil, CounterKind::Stun, 2);
    game.add_counter(only_stun, CounterKind::Stun, 1);
    game.add_counter(other, CounterKind::PlusOne, 1);
    act(&mut game, activate(coach, 0));
    act(
        &mut game,
        Action::PayCosts {
            payment: [1, 0, 0, 0, 0, 4],
        },
    );
    settle(&mut game);
    assert!(visible(&game, p, coach).tapped);
    assert_eq!(
        visible(&game, p, pupil).counters.get(CounterKind::PlusOne),
        2
    );
    for id in [coach, only_stun] {
        assert_eq!(visible(&game, p, id).counters.get(CounterKind::PlusOne), 0);
    }
    assert_eq!(
        visible(&game, p, other).counters.get(CounterKind::PlusOne),
        1
    );
    cast(&mut game, death, Some(Target::Card(pupil)));
    reach(&mut game, &target(coach));
    reject(&mut game, target(other));
    act(&mut game, target(coach));
    finish_if_asked(&mut game);
    settle(&mut game);
    let student = visible(&game, p, coach);
    assert_eq!(student.counters.get(CounterKind::PlusOne), 2);
    assert_eq!(student.counters.get(CounterKind::Stun), 2);
}

#[test]
fn confront_the_past_checks_x_on_graveyard_targets_and_doubles_it_only_for_loyalty_removal() {
    let p = Player::P1;
    let q = p.other();
    let mut root = scenario(p);
    let spell = put(&mut root, p, "Confront the Past", Zone::Hand);
    let buried = put(&mut root, p, "Liliana of the Veil", Zone::Graveyard);
    let expensive = put(&mut root, p, "Karn, Living Legacy", Zone::Graveyard);
    let foreign = put(&mut root, q, "Liliana of the Veil", Zone::Graveyard);
    let own = put(&mut root, p, "Karn, Living Legacy", Zone::Battlefield);
    let enemy = put(&mut root, q, "Karn, Living Legacy", Zone::Battlefield);
    root.add_counter(own, CounterKind::Loyalty, 5);
    root.add_counter(enemy, CounterKind::Loyalty, 5);
    for (index, x) in [(0, 3), (1, 0), (1, 2), (1, 3)] {
        let mut game = root.clone();
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseMode { mode: index });
        act(&mut game, Action::ChooseX { value: x });
        if index == 0 {
            for id in [expensive, foreign] {
                reject(&mut game, target(id));
            }
            act(&mut game, target(buried));
        } else {
            reject(&mut game, target(own));
            act(&mut game, target(enemy));
        }
        finish_targets(&mut game);
        settle(&mut game);
        if index == 0 {
            assert_eq!(visible(&game, p, buried).zone, Zone::Battlefield);
            assert_eq!(
                visible(&game, p, buried).counters.get(CounterKind::Loyalty),
                3
            );
        } else if x == 3 {
            assert_eq!(visible(&game, p, enemy).zone, Zone::Graveyard);
        } else {
            assert_eq!(
                visible(&game, p, enemy).counters.get(CounterKind::Loyalty),
                u64::from(5 - 2 * x)
            );
        }
    }
}
