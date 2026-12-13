use super::*;

fn declare(g: &mut Game, cards: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in cards {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}

#[test]
fn optional_reach_changes_whether_a_block_is_required_and_a_monitor_can_remove_the_block() {
    let p = Player::P1;
    let mut g = scenario(p);
    let flyer = put(&mut g, p, "Shivan Dragon", Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let monitor = spawn(&mut g, p, identity(8799), Zone::Hand);
    cast(&mut g, monitor, None);
    settle(&mut g);
    assert!(g.object_view(monitor).keywords.contains(Keywords::HASTE));
    let dispute = spawn(&mut g, p, identity(8785), Zone::Hand);
    cast(&mut g, dispute, Some(Target::Card(blocker)));
    pass_pair(&mut g);
    for (reach, prevent) in [(false, false), (true, false), (true, true)] {
        let mut b = g.clone();
        branch_choice(&mut b, Action::ChooseOptional { accept: reach });
        until(&mut b, |g| {
            g.legal_actions().contains(&Action::DeclineOutsideCards)
        });
        act(&mut b, Action::DeclineOutsideCards);
        settle(&mut b);
        assert_eq!(
            b.object_view(blocker).keywords.contains(Keywords::REACH),
            reach
        );
        if prevent {
            act(&mut b, activation(monitor, 0));
            act(
                &mut b,
                Action::ChooseTarget {
                    target: Target::Card(blocker),
                },
            );
            pay(&mut b);
            settle(&mut b);
            assert!(b.object_view(monitor).tapped);
        }
        declare(&mut b, &[flyer]);
        until(&mut b, |g| matches!(g.state.pending, Pending::Blockers));
        let block = Action::Block {
            blocker,
            attacker: flyer,
        };
        if reach && !prevent {
            reject(&mut b, Action::FinishBlockers);
            act(&mut b, block);
        } else {
            reject(&mut b, block);
        }
        act(&mut b, Action::FinishBlockers);
    }
}

#[test]
fn new_creatures_can_attack_immediately_and_an_opposing_general_boosts_attacking_spirits() {
    let p = Player::P0;
    let mut g = scenario(p);
    let sym = spawn(&mut g, p, identity(8832), Zone::Battlefield);
    let opposing = spawn(&mut g, p.other(), identity(8787), Zone::Battlefield);
    let lesson = spawn(&mut g, p, identity(8796), Zone::Hand);
    cast(&mut g, lesson, None);
    until(&mut g, |g| {
        g.legal_actions().contains(&Action::DeclineOutsideCards)
    });
    act(&mut g, Action::DeclineOutsideCards);
    settle(&mut g);
    let spirit = spawn(&mut g, p, identity(8787), Zone::Hand);
    let dwarf = spawn(&mut g, p, identity(8812), Zone::Hand);
    for card in [spirit, dwarf] {
        cast(&mut g, card, None);
        settle(&mut g);
        assert_eq!(g.counter_count(card, CounterKind::PlusOne), 1);
        assert!(g.object_view(card).keywords.contains(Keywords::HASTE));
    }
    assert_eq!(g.counter_count(sym, CounterKind::PlusOne), 0);
    assert!(
        g.object_view(dwarf)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    assert!(g.object_view(sym).keywords.contains(Keywords::REACH));
    declare(&mut g, &[spirit, dwarf]);
    settle(&mut g);
    assert!(g.object_view(spirit).keywords.contains(Keywords::TRAMPLE));
    assert!(!g.object_view(dwarf).keywords.contains(Keywords::TRAMPLE));
    act(&mut g, Action::Pass);
    assert_eq!(g.actor(), Some(p.other()));
    act(&mut g, activation(opposing, 0));
    pay_activation(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, spirit), (4, 3));
    assert_eq!(stats(&g, dwarf), (2, 3));
    assert_eq!(stats(&g, opposing), (2, 2));
}

#[test]
fn producing_a_tapped_spirit_makes_a_one_red_steal_legal_and_only_that_target_can_be_funded() {
    let p = Player::P1;
    let mut g = scenario(p);
    let hist = spawn(&mut g, p.other(), identity(8803), Zone::Graveyard);
    let physical = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let steal = spawn(&mut g, p, identity(8804), Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    reject(&mut g, Action::AnnounceCast { card: steal });
    act(&mut g, Action::Pass);
    act(&mut g, activation(hist, 0));
    pay(&mut g);
    assert_eq!(g.object_view(hist).zone, Zone::Exile);
    settle(&mut g);
    let token = active_tokens(&g, p.other(), identity(5472))[0];
    assert!(g.object_view(token).tapped && g.object_view(token).has_subtype("Spirit"));
    act(&mut g, Action::AnnounceCast { card: steal });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(physical),
        },
    );
    branch_choice(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(token),
        },
    );
    pay(&mut g);
    settle(&mut g);
    let v = g.object_view(token);
    assert_eq!(v.controller, p);
    assert!(!v.tapped && v.keywords.contains(Keywords::HASTE));
    assert_eq!(stats(&g, token), (5, 2));
    g.state.step = Step::Main2;
    let turn = g.state.turn;
    until(&mut g, |g| g.state.turn != turn);
    assert_eq!(g.object_view(token).controller, p.other());
    assert_eq!(stats(&g, token), (3, 2));
}

#[test]
fn an_exiled_activation_cost_triggers_the_effigy_before_the_hasty_wolf_receives_its_counter() {
    let p = Player::P0;
    let mut g = scenario(p);
    spawn(&mut g, p, identity(8797), Zone::Battlefield);
    let wolf = spawn(&mut g, p, identity(8811), Zone::Hand);
    cast(&mut g, wolf, None);
    settle(&mut g);
    assert!(g.object_view(wolf).keywords.contains(Keywords::HASTE));
    let wrong = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Shock", Zone::Graveyard);
    reject(&mut g, activation(wolf, 0));
    let shock = put(&mut g, p, "Shock", Zone::Graveyard);
    act(&mut g, activation(wolf, 0));
    for card in [wrong, foreign] {
        let object = g.object_ref(card);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let object = g.object_ref(shock);
    branch_choice(&mut g, Action::ChooseAdditionalCost { object });
    pay_activation(&mut g);
    assert!(g.object_view(wolf).tapped);
    assert_eq!(g.object_view(shock).zone, Zone::Exile);
    until(&mut g, |g| g.state.players[p.other().index()].life == 19);
    assert_eq!(g.counter_count(wolf, CounterKind::PlusOne), 0);
    settle(&mut g);
    assert_eq!(g.counter_count(wolf, CounterKind::PlusOne), 1);
}

#[test]
fn a_discard_batch_builds_the_graveyard_threshold_before_the_chosen_nonland_leaves_it() {
    let p = Player::P0;
    let mut g = scenario(p);
    let watcher = spawn(&mut g, p, identity(8788), Zone::Battlefield);
    assert_eq!(stats(&g, watcher), (2, 2));
    let previous = put(&mut g, p, "Shock", Zone::Graveyard);
    for _ in 0..4 {
        put(&mut g, p, "Island", Zone::Graveyard);
    }
    let bear = put(&mut g, p, "Bear Cub", Zone::Hand);
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    let lesson = spawn(&mut g, p, identity(8802), Zone::Hand);
    cast(&mut g, lesson, None);
    pass_pair(&mut g);
    let mut zero = g.clone();
    act(&mut zero, Action::DeclineEffectPayment);
    settle(&mut zero);
    assert_eq!(zero.state.players[p.index()].cards_drawn_this_turn, 0);
    assert!(active_tokens(&zero, p, identity(5472)).is_empty());
    act(&mut g, Action::Discard { card: bear });
    act(&mut g, Action::Discard { card: shock });
    if g.legal_actions().contains(&Action::DeclineEffectPayment) {
        act(&mut g, Action::DeclineEffectPayment);
    }
    until(&mut g, |g| {
        matches!(g.state.pending, Pending::EffectChoice { .. })
    });
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    let new = active_tokens(&g, p, identity(5472));
    assert_eq!(new.len(), 1);
    assert_eq!(stats(&g, new[0]), (3, 2));
    assert!(!g.object_view(new[0]).tapped);
    let old = choose_object(&g, previous);
    reject(&mut g, old);
    let take = choose_object(&g, shock);
    branch_choice(&mut g, take);
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(g.object_view(shock).zone, Zone::Exile);
    let grant = g
        .observe(p.other())
        .exile_permissions
        .into_iter()
        .find(|r| r.object == g.object_ref(shock))
        .unwrap();
    assert!(grant.cast_only);
    act(&mut g, Action::AnnounceExile { card: shock });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 18);
}

#[test]
fn an_attacking_dustspeaker_can_buy_a_land_play_by_putting_an_owned_spell_on_the_bottom() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, identity(8786), Zone::Battlefield);
    let cost = put(&mut g, p, "Divination", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Divination", Zone::Graveyard);
    let top = put(&mut g, p, "Mountain", Zone::Library);
    let second = put(&mut g, p, "Negate", Zone::Library);
    declare(&mut g, &[source]);
    until(&mut g, |g| {
        matches!(g.state.pending, Pending::EffectChoice { .. })
    });
    let wrong = choose_object(&g, foreign);
    reject(&mut g, wrong);
    let mut declined = g.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert_eq!(declined.object_view(top).zone, Zone::Library);
    let payment = choose_object(&g, cost);
    branch_choice(&mut g, payment);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].library.first(), Some(&cost));
    for id in [top, second] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
        let grant = g
            .observe(p.other())
            .exile_permissions
            .into_iter()
            .find(|r| r.object == g.object_ref(id))
            .unwrap();
        assert!(!grant.cast_only);
    }
    g.state.step = Step::Main2;
    act(&mut g, Action::PlayLand { card: top });
    assert!(g.on_battlefield(top));
    let turn = g.state.turn;
    until(&mut g, |g| g.state.turn != turn);
    assert!(
        !g.observe(p)
            .exile_permissions
            .iter()
            .any(|r| r.object == g.object_ref(second))
    );
}

#[test]
fn the_theorists_attack_spends_mana_and_the_private_discard_together_before_offering_the_discarded_spell()
 {
    let p = Player::P1;
    let mut g = scenario(p);
    let attacker = spawn(&mut g, p, identity(8788), Zone::Battlefield);
    let held = put(&mut g, p, "Shock", Zone::Hand);
    let foreign = put(&mut g, p.other(), "Shock", Zone::Hand);
    let payment = [0, 0, 0, 0, 0, 1];
    g.state.players[p.index()].mana = payment;
    declare(&mut g, &[attacker]);
    until(&mut g, |g| {
        g.legal_actions().contains(&Action::DeclineResolutionMana)
    });
    let mut declined = g.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    settle(&mut declined);
    assert_eq!(declined.object_view(held).zone, Zone::Hand);
    assert_eq!(declined.state.players[p.index()].mana, payment);
    assert_eq!(declined.state.players[p.index()].cards_drawn_this_turn, 0);
    let wrong = g.object_ref(foreign);
    reject(&mut g, Action::ChooseAdditionalCost { object: wrong });
    let object = g.object_ref(held);
    act(&mut g, Action::ChooseAdditionalCost { object });
    assert_eq!(g.object_view(held).zone, Zone::Hand);
    assert!(!g.observe(p.other()).objects.iter().any(|o| o.id == held));
    branch_choice(&mut g, Action::PayResolutionMana { payment });
    until(&mut g, |g| {
        matches!(g.state.pending, Pending::EffectChoice { .. })
    });
    assert_eq!(g.object_view(held).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    let arrival = choose_object(&g, held);
    act(&mut g, arrival);
    settle(&mut g);
    assert_eq!(g.object_view(held).zone, Zone::Exile);
    let permit = g
        .observe(p.other())
        .exile_permissions
        .into_iter()
        .find(|grant| grant.object == g.object_ref(held))
        .unwrap();
    assert_eq!(permit.player, p);
    assert!(permit.cast_only);
}

#[test]
fn ward_charges_an_opponent_two_and_heated_debate_still_resolves_after_declining() {
    let p = Player::P0;
    let mut g = scenario(p.other());
    let sculptor = spawn(&mut g, p, identity(8865), Zone::Battlefield);
    let removal = put(&mut g, p.other(), "Murder", Zone::Hand);
    let uncounterable = spawn(&mut g, p.other(), identity(8800), Zone::Hand);
    for spell in [removal, uncounterable] {
        let mut branch = g.clone();
        cast(&mut branch, spell, Some(Target::Card(sculptor)));
        until(&mut branch, |g| {
            g.legal_actions().contains(&Action::DeclineResolutionMana)
        });
        assert_eq!(branch.actor(), Some(p.other()));
        let insufficient = [0, 0, 0, 0, 0, 1];
        reject(
            &mut branch,
            Action::PayResolutionMana {
                payment: insufficient,
            },
        );
        let mut paid = branch.clone();
        choose(
            &mut paid,
            |a| matches!(a,Action::PayResolutionMana{payment} if payment.iter().sum::<u32>() == 2),
        );
        settle(&mut paid);
        assert_eq!(paid.object_view(sculptor).zone, Zone::Graveyard);
        branch_choice(&mut branch, Action::DeclineResolutionMana);
        settle(&mut branch);
        assert_eq!(branch.on_battlefield(sculptor), spell == removal);
    }
}

#[test]
fn both_combat_hits_can_offer_a_graveyard_spell_and_only_the_cast_card_leaves_for_exile() {
    let p = Player::P0;
    let mut g = scenario(p);
    let efreet = spawn(&mut g, p, identity(8792), Zone::Battlefield);
    let spell = put(&mut g, p, "Divination", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Divination", Zone::Graveyard);
    let wrong = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    assert!(
        g.object_view(efreet)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    declare(&mut g, &[efreet]);
    until(&mut g, |g| g.state.pending == Pending::Blockers);
    act(&mut g, Action::FinishBlockers);
    for hit in 1..=2 {
        until(&mut g, |g| {
            matches!(g.state.pending, Pending::Targets { .. })
        });
        assert_eq!(g.state.players[p.other().index()].life, 20 - hit);
        for id in [wrong, foreign] {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(id),
                },
            );
        }
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(spell),
            },
        );
        finish_targets(&mut g);
        until(&mut g, |g| {
            matches!(g.state.pending, Pending::ResolutionCasts { .. })
        });
        if hit == 1 {
            act(&mut g, Action::FinishResolutionCasts);
            assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
        } else {
            let cast = Action::CastExiledDuringResolution {
                object: g.object_ref(spell),
                face: CastFace::Normal,
            };
            branch_choice(&mut g, cast);
            pay_activation(&mut g);
            if g.legal_actions().contains(&Action::FinishResolutionCasts) {
                act(&mut g, Action::FinishResolutionCasts);
            }
            assert_eq!(g.state.stack.last().unwrap().cast.unwrap().payment, [0; 6]);
            settle(&mut g);
            assert_eq!(g.object_view(spell).zone, Zone::Exile);
            assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
        }
    }
}

#[test]
fn magecraft_resolves_before_two_independent_damage_amounts_and_the_caster_receives_red_mana() {
    let p = Player::P1;
    let mut g = scenario(p);
    spawn(&mut g, p, identity(8829), Zone::Battlefield);
    let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let welcome = spawn(&mut g, p, identity(8794), Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 7];
    act(&mut g, Action::AnnounceCast { card: welcome });
    let first = Action::ChooseTarget {
        target: Target::Player(p.other()),
    };
    act(&mut g, first.clone());
    reject(&mut g, first);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(giant),
        },
    );
    finish_targets(&mut g);
    pay(&mut g);
    until(&mut g, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    branch_choice(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(giant),
        },
    );
    until(&mut g, |g| {
        g.counter_count(giant, CounterKind::PlusOne) == 1
    });
    assert_eq!(g.object_view(giant).damage, 0);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(stats(&g, giant), (4, 4));
    assert_eq!(g.object_view(giant).damage, 3);
    assert_eq!(g.state.players[p.other().index()].life, 15);
    assert_eq!(g.state.players[p.index()].mana, [0, 0, 0, 3, 0, 0]);
}

#[test]
fn each_modal_target_domain_and_artifact_size_are_independent_of_whether_destruction_succeeds() {
    let p = Player::P0;
    let mut g = scenario(p);
    let flyer = put(&mut g, p.other(), "Shivan Dragon", Zone::Battlefield);
    let ground = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let rock = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let large = put(&mut g, p.other(), "Gilded Lotus", Zone::Battlefield);
    for (identity_id, damage) in [(8808, 1), (8839, 5)] {
        let card = spawn(&mut g, p, identity(identity_id), Zone::Hand);
        for mode in 0..2 {
            let mut branch = g.clone();
            act(&mut branch, Action::AnnounceCast { card });
            branch_choice(&mut branch, Action::ChooseMode { mode });
            let target = if mode == 1 { rock } else { flyer };
            if mode == 1 || identity_id == 8839 {
                for invalid in [Target::Player(p.other()), Target::Card(ground)] {
                    reject(&mut branch, Action::ChooseTarget { target: invalid });
                }
            }
            act(
                &mut branch,
                Action::ChooseTarget {
                    target: Target::Card(target),
                },
            );
            pay(&mut branch);
            settle(&mut branch);
            if mode == 1 {
                assert_eq!(branch.object_view(rock).zone, Zone::Graveyard);
            } else if damage == 5 {
                assert_eq!(branch.object_view(flyer).zone, Zone::Graveyard);
            } else {
                assert_eq!(branch.object_view(flyer).damage, 1);
            }
        }
    }
    let break_it = spawn(&mut g, p, identity(8819), Zone::Hand);
    g.state.objects[rock as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    for target in [rock, large] {
        let mut branch = g.clone();
        cast(&mut branch, break_it, Some(Target::Card(target)));
        settle(&mut branch);
        assert_eq!(branch.on_battlefield(target), target == rock);
        assert_eq!(
            active_tokens(&branch, p, identity(8985)).len(),
            usize::from(target == rock)
        );
    }
}
