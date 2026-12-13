use super::*;

fn choose_discard(g: &mut Game, card: CardId) {
    let object = g.object_ref(card);
    choose(g, |a| {
        matches!(a,Action::ChooseAdditionalCost{object:chosen} if *chosen==object)
            || matches!(a,Action::Discard{card:chosen} if *chosen==card)
    });
}

#[test]
fn the_same_physical_card_can_return_a_nonlegendary_creature_or_trade_three_creatures_for_an_avatar()
 {
    let p = Player::P1;
    let mut g = scenario(p);
    let front = spawn(&mut g, p, identity(8845), Zone::Hand);
    let mut front_game = g.clone();
    cast(&mut front_game, front, None);
    settle(&mut front_game);
    assert!(
        front_game
            .object_view(front)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    let ordinary = put(&mut front_game, p, "Bear Cub", Zone::Graveyard);
    let legendary = spawn(&mut front_game, p, identity(8843), Zone::Graveyard);
    let theirs = put(&mut front_game, p.other(), "Bear Cub", Zone::Graveyard);
    let shock = put(&mut front_game, p, "Shock", Zone::Hand);
    cast(&mut front_game, shock, Some(Target::Player(p.other())));
    until(&mut front_game, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    for id in [theirs, legendary] {
        reject(
            &mut front_game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    branch_choice(
        &mut front_game,
        Action::ChooseTarget {
            target: Target::Card(ordinary),
        },
    );
    settle(&mut front_game);
    assert_eq!(front_game.object_view(ordinary).zone, Zone::Hand);
    let ours = [(); 3].map(|_| put(&mut g, p, "Bear Cub", Zone::Battlefield));
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let enemy_other = put(&mut g, p.other(), "Goblin Piker", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 0, 1, 1, 0, 0];
    act(&mut g, Action::AnnounceBack { card: front });
    reject(&mut g, Action::ChooseX { value: 2 });
    act(&mut g, Action::ChooseX { value: 3 });
    act(&mut g, Action::BeginOrderedCosts);
    for wanted in [CastCostClause::Additional, CastCostClause::Mana] {
        let clause = g
            .observe(p)
            .cast_costs
            .unwrap()
            .clauses
            .iter()
            .position(|c| c.clause == wanted && !c.paid)
            .unwrap() as u16;
        act(&mut g, Action::ChooseCastCost { clause });
        if wanted == CastCostClause::Additional {
            let wrong = g.object_ref(enemy);
            reject(&mut g, Action::ChooseAdditionalCost { object: wrong });
            for card in ours {
                let object = g.object_ref(card);
                act(&mut g, Action::ChooseAdditionalCost { object });
            }
        } else {
            pay(&mut g);
        }
    }
    assert_eq!(
        g.state.stack.last().unwrap().cast.unwrap().payment,
        [0, 0, 1, 1, 0, 0]
    );
    assert!(
        ours.iter()
            .all(|&id| g.object_view(id).zone == Zone::Graveyard)
    );
    pass_pair(&mut g);
    let object = g.object_ref(enemy);
    assert_eq!(g.actor(), Some(p.other()));
    branch_choice(&mut g, Action::Sacrifice { object });
    settle(&mut g);
    assert!(g.on_battlefield(enemy_other));
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
    let avatar = active_tokens(&g, p, identity(8982))[0];
    assert_eq!(stats(&g, avatar), (3, 6));
    assert!(g.object_view(avatar).keywords.contains(Keywords::HASTE));
}

#[test]
fn a_cauldron_counts_life_gained_after_life_is_lost_and_its_reverse_side_can_return_two_types() {
    let p = Player::P0;
    let mut g = scenario(p);
    let cauldron = spawn(&mut g, p, identity(8855), Zone::Battlefield);
    let burst = spawn(&mut g, p, identity(8855), Zone::Hand);
    let land = put(&mut g, p, "Forest", Zone::Graveyard);
    let creature = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let wrong = put(&mut g, p, "Divination", Zone::Graveyard);
    let theirs = put(&mut g, p.other(), "Bear Cub", Zone::Graveyard);
    act(&mut g, Action::AnnounceBack { card: burst });
    for invalid in [wrong, theirs] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(invalid),
            },
        );
    }
    let mut empty = g.clone();
    act(&mut empty, Action::FinishTargets);
    pay(&mut empty);
    settle(&mut empty);
    assert_eq!(empty.state.players[p.index()].life, 24);
    assert_eq!(empty.object_view(land).zone, Zone::Graveyard);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    finish_targets(&mut g);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 24);
    assert_eq!(g.object_view(burst).zone, Zone::Exile);
    assert_eq!(g.object_view(land).zone, Zone::Hand);
    assert_eq!(g.object_view(creature).zone, Zone::Hand);
    let mut mill = g.clone();
    let shock = put(&mut mill, p, "Shock", Zone::Hand);
    cast(&mut mill, shock, Some(Target::Player(p)));
    settle(&mut mill);
    let library = mill.state.players[p.other().index()].library.clone();
    act(&mut mill, activation(cauldron, 1));
    pay(&mut mill);
    settle(&mut mill);
    assert_eq!(mill.state.players[p.index()].life, 22);
    assert_eq!(
        mill.state.players[p.other().index()].library.len(),
        library.len() - 4
    );
    assert!(
        library
            .iter()
            .rev()
            .take(4)
            .all(|&id| mill.object_view(id).zone == Zone::Graveyard)
    );
    let mut make_pest = g.clone();
    act(&mut make_pest, activation(cauldron, 0));
    choose_discard(&mut make_pest, land);
    pay_activation(&mut make_pest);
    assert_eq!(make_pest.object_view(land).zone, Zone::Graveyard);
    settle(&mut make_pest);
    assert_eq!(active_tokens(&make_pest, p, identity(8985)).len(), 1);
    let targets = [(); 3].map(|_| put(&mut g, p.other(), "Forest", Zone::Graveyard));
    act(&mut g, activation(cauldron, 2));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(theirs),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(wrong),
        },
    );
    for card in targets {
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    finish_targets(&mut g);
    pay(&mut g);
    g.move_object(targets[0], Zone::Hand);
    settle(&mut g);
    for id in [theirs, targets[1], targets[2]] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
}

#[test]
fn one_dean_offers_only_the_first_qualifying_reveal_and_the_other_can_reassign_taps_during_an_attack()
 {
    let p = Player::P0;
    let mut g = scenario(p);
    let dean = spawn(&mut g, p, identity(8857), Zone::Hand);
    let mut attacking = g.clone();
    back(&mut attacking, dean, &[]);
    settle(&mut attacking);
    let attacker = put(&mut attacking, p, "Goblin Piker", Zone::Battlefield);
    let idle = put(&mut attacking, p, "Bear Cub", Zone::Battlefield);
    let foreign = put(&mut attacking, p.other(), "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&attacking, dean), (1, 3));
    assert_eq!(stats(&attacking, attacker), (2, 2));
    attacking.state.objects[idle as usize].tapped = true;
    assert_eq!(stats(&attacking, idle), (3, 2));
    attacking.state.step = Step::Attackers;
    attacking.state.pending = Pending::Attackers;
    act(&mut attacking, Action::Attack { card: attacker });
    act(&mut attacking, Action::FinishAttackers);
    until(&mut attacking, |g| {
        g.legal_actions().contains(&Action::FinishEffectChoice)
    });
    assert!(!attacking.object_view(attacker).tapped && !attacking.object_view(idle).tapped);
    let wrong = choose_object(&attacking, foreign);
    reject(&mut attacking, wrong);
    let right = choose_object(&attacking, idle);
    branch_choice(&mut attacking, right);
    act(&mut attacking, Action::FinishEffectChoice);
    settle(&mut attacking);
    assert_eq!(stats(&attacking, idle), (3, 2));
    assert_eq!(stats(&attacking, attacker), (2, 2));
    assert!(attacking.object_view(idle).tapped && !attacking.object_view(attacker).tapped);
    cast(&mut g, dean, None);
    settle(&mut g);
    g.state.objects[dean as usize].summoning_sick = false;
    let mut loot = g.clone();
    let discarded = put(&mut loot, p, "Forest", Zone::Hand);
    act(&mut loot, activation(dean, 0));
    choose_discard(&mut loot, discarded);
    pay_activation(&mut loot);
    assert!(loot.object_view(dean).tapped);
    settle(&mut loot);
    assert_eq!(loot.state.players[p.index()].cards_drawn_this_turn, 1);
    let hit = put(&mut g, p, "Bear Cub", Zone::Library);
    let costly = put(&mut g, p, "Hill Giant", Zone::Library);
    let legendary = spawn(&mut g, p, identity(8843), Zone::Library);
    let land = put(&mut g, p, "Mountain", Zone::Library);
    act(&mut g, activation(dean, 1));
    pay(&mut g);
    until(&mut g, |g| {
        matches!(g.state.pending, Pending::ResolutionCasts { .. })
    });
    for viewer in [p, p.other()] {
        let view = g.observe(viewer).library_cast_look.unwrap();
        assert!(view.public);
        assert_eq!(
            view.cards.iter().map(|v| v.id).collect::<Vec<_>>(),
            [land, legendary, costly, hit]
        );
    }
    let cast = Action::CastRevealedDuringResolution {
        object: g.object_ref(hit),
        face: CastFace::Normal,
    };
    branch_choice(&mut g, cast);
    pay_activation(&mut g);
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().payment, [0; 6]);
    if g.legal_actions().contains(&Action::FinishResolutionCasts) {
        act(&mut g, Action::FinishResolutionCasts);
    }
    settle(&mut g);
    assert!(g.on_battlefield(hit));
    assert!(
        [land, legendary, costly]
            .iter()
            .all(|card| g.state.players[p.index()].library[..3].contains(card))
    );
}

#[test]
fn a_fox_protects_each_walker_from_a_single_attack_and_draws_for_an_opponents_target_only() {
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(q);
    let fox = spawn(&mut g, p, identity(8853), Zone::Battlefield);
    let rowan = spawn(&mut g, p, identity(8859), Zone::Battlefield);
    let liliana = put(&mut g, p, "Liliana of the Veil", Zone::Battlefield);
    for walker in [rowan, liliana] {
        g.add_counter(walker, CounterKind::Loyalty, 3);
    }
    let a = put(&mut g, q, "Hill Giant", Zone::Battlefield);
    let b = put(&mut g, q, "Bear Cub", Zone::Battlefield);
    let targeting = put(&mut g, q, "Shock", Zone::Hand);
    cast(&mut g, targeting, Some(Target::Card(fox)));
    until(&mut g, |g| {
        g.legal_actions()
            .contains(&Action::ChooseOptional { accept: true })
    });
    assert_eq!(g.actor(), Some(p));
    let mut declined = g.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert_eq!(declined.state.players[p.index()].cards_drawn_this_turn, 0);
    branch_choice(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    assert_eq!(g.object_view(fox).damage, 2);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    let defender = g.object_ref(rowan);
    act(&mut g, Action::AttackPlaneswalker { card: a, defender });
    act(&mut g, Action::AttackPlaneswalker { card: b, defender });
    act(&mut g, Action::FinishAttackers);
    settle(&mut g);
    for walker in [rowan, liliana] {
        assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 4);
    }
}

#[test]
fn a_bonders_discard_distinguishes_types_and_reanimation_keeps_haste_through_the_opponents_upkeep()
{
    let p = Player::P1;
    let mut g = scenario(p);
    let lukka = spawn(&mut g, p, identity(8853), Zone::Hand);
    back(&mut g, lukka, &[]);
    settle(&mut g);
    assert_eq!(g.counter_count(lukka, CounterKind::Loyalty), 5);
    let land = put(&mut g, p, "Forest", Zone::Hand);
    let creature = put(&mut g, p, "Bear Cub", Zone::Hand);
    for (discarded, drawn) in [(None, 0), (Some(land), 1), (Some(creature), 2)] {
        let mut branch = g.clone();
        act(&mut branch, activation(lukka, 0));
        pay_activation(&mut branch);
        assert_eq!(branch.counter_count(lukka, CounterKind::Loyalty), 6);
        pass_pair(&mut branch);
        branch_choice(
            &mut branch,
            Action::ChooseOptional {
                accept: discarded.is_some(),
            },
        );
        if let Some(card) = discarded {
            assert!(
                !branch
                    .observe(p.other())
                    .objects
                    .iter()
                    .any(|v| v.id == card)
            );
            reject(&mut branch, Action::ChooseOptional { accept: false });
            branch_choice(&mut branch, Action::Discard { card });
            assert_eq!(branch.object_view(card).zone, Zone::Graveyard);
        }
        settle(&mut branch);
        assert_eq!(branch.state.players[p.index()].cards_drawn_this_turn, drawn);
        reject(&mut branch, activation(lukka, 1));
    }
    let reviving = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    act(&mut g, activation(lukka, 1));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(reviving),
        },
    );
    pay_activation(&mut g);
    settle(&mut g);
    assert_eq!(g.counter_count(lukka, CounterKind::Loyalty), 3);
    assert!(
        g.on_battlefield(reviving) && g.object_view(reviving).keywords.contains(Keywords::HASTE)
    );
    g.move_object(lukka, Zone::Hand);
    g.state.step = Step::Main2;
    let turn = g.state.turn;
    until(&mut g, |g| g.state.turn != turn);
    assert!(
        g.on_battlefield(reviving) && g.object_view(reviving).keywords.contains(Keywords::HASTE)
    );
    g.state.active = p.other();
    g.begin_step(Step::Upkeep);
    g.give_priority();
    settle(&mut g);
    assert!(g.on_battlefield(reviving));
    g.state.active = p;
    g.begin_step(Step::Upkeep);
    g.give_priority();
    until(&mut g, |g| g.object_view(reviving).zone == Zone::Exile);
}

#[test]
fn either_scholar_reduces_its_owners_spell_while_their_loyalty_abilities_observe_distinct_durations()
 {
    let p = Player::P0;
    for reverse in [false, true] {
        let mut g = scenario(p);
        let walker = spawn(&mut g, p, identity(8859), Zone::Hand);
        if reverse {
            back(&mut g, walker, &[]);
        } else {
            cast(&mut g, walker, None);
        }
        settle(&mut g);
        assert_eq!(
            g.counter_count(walker, CounterKind::Loyalty),
            if reverse { 4 } else { 2 }
        );
        let div = put(&mut g, p, "Divination", Zone::Hand);
        let mut cheap = g.clone();
        cheap.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
        cast(&mut cheap, div, None);
        settle(&mut cheap);
        assert_eq!(cheap.state.players[p.index()].cards_drawn_this_turn, 2);
        assert_eq!(cheap.state.players[p.index()].mana, [0; 6]);
        if reverse {
            let giant = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
            g.add_counter(giant, CounterKind::PlusOne, 1);
            let mut cards = g.clone();
            act(&mut cards, activation(walker, 1));
            pay_activation(&mut cards);
            settle(&mut cards);
            assert_eq!(cards.state.players[p.index()].cards_drawn_this_turn, 2);
            assert_eq!(cards.counter_count(walker, CounterKind::Loyalty), 1);
            act(&mut g, activation(walker, 0));
            let mut zero = g.clone();
            act(&mut zero, Action::FinishTargets);
            pay_activation(&mut zero);
            settle(&mut zero);
            assert_eq!(stats(&zero, giant), (4, 4));
            branch_choice(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(giant),
                },
            );
            finish_targets(&mut g);
            pay_activation(&mut g);
            settle(&mut g);
            assert_eq!(stats(&g, giant), (1, 3));
            g.state.step = Step::Main2;
            let turn = g.state.turn;
            until(&mut g, |g| g.state.turn != turn);
            assert_eq!(stats(&g, giant), (1, 3));
            g.state.step = Step::Main2;
            let turn = g.state.turn;
            until(&mut g, |g| g.state.turn != turn);
            assert_eq!(stats(&g, giant), (4, 4));
        } else {
            for (prior, damage) in [(2, 1), (3, 3)] {
                let mut branch = g.clone();
                branch.state.players[p.index()].cards_drawn_this_turn = prior;
                act(&mut branch, activation(walker, 0));
                pay_activation(&mut branch);
                settle(&mut branch);
                assert_eq!(branch.counter_count(walker, CounterKind::Loyalty), 3);
                assert_eq!(branch.state.players[p.other().index()].life, 20 - damage);
            }
        }
    }
}
