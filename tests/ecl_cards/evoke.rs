//! Evoke is an alternative cast cost; colored mana qualification uses actual payment.
use crate::ecl_scenarios::{checked, named, setup};
use rustmage_core::cards::*;
use rustmage_core::engine::*;
fn cast_route(g: &mut Game, id: CardId, cost: ManaCost) {
    checked(g, Action::AnnounceCast { card: id });
    let choice = g
        .observe(g.actor().unwrap())
        .cost_choices
        .into_iter()
        .find(|c| c.cost == cost)
        .unwrap();
    checked(g, Action::ChooseSpellCost { cost: choice.index });
    let action = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::PayCosts { .. }))
        .unwrap();
    checked(g, action);
}

// All five Elementals have the sacrifice trigger in slot 2. With a split
// payment it is the only trigger and goes straight onto the stack.
fn evoke_both_ways(mut staged: Game, card: CardId, payment: Mana) -> [Game; 2] {
    let player = staged.actor().unwrap();
    staged.state.players[player.index()].mana = payment;
    let mut direct = staged.clone();
    checked(
        &mut direct,
        Action::Cast {
            card,
            target: None,
            payment,
        },
    );
    cast_route(
        &mut staged,
        card,
        ManaCost {
            colored: payment,
            generic: 0,
        },
    );
    for g in [&mut direct, &mut staged] {
        let cast = g.state.stack.last().unwrap().cast.unwrap();
        assert!(cast.evoked);
        assert_eq!(cast.payment, payment);
        assert_eq!(g.state.players[player.index()].mana, [0; 6]);
        enter(g, card);
        let sacrifice = StackKind::TriggeredAbility { ability: 2 };
        if payment.contains(&2) {
            assert_eq!(g.state.pending, Pending::OrderTriggers { player });
            assert_eq!(g.state.ordering_triggers.len(), 2);
            assert!(
                g.state
                    .ordering_triggers
                    .iter()
                    .any(|t| t.kind == sacrifice)
            );
        } else {
            assert_eq!(g.state.stack.len(), 1);
            assert_eq!(g.state.stack[0].kind, sacrifice);
        }
    }
    [direct, staged]
}

#[test]
fn ecl_evoke_vibrance_three_routes_and_both_seats() {
    for p in [Player::P0, Player::P1] {
        for (r, green) in [(2, 0), (1, 1), (0, 2)] {
            let mut g = setup(p);
            let id = named(&mut g, p, "Vibrance", Zone::Hand);
            for mut g in evoke_both_ways(g, id, [0, 0, 0, r, green, 0]) {
                resolve(&mut g, Some(Target::Player(p.other())), None);
                assert_eq!(g.state.objects[id as usize].zone, Zone::Graveyard);
                assert_eq!(
                    g.state.players[p.index()].life,
                    if green == 2 { 22 } else { 20 }
                );
                assert_eq!(
                    g.state.players[p.other().index()].life,
                    if r == 2 { 17 } else { 20 }
                );
            }
        }
    }
}
#[test]
fn ecl_evoke_normal_generic_payment_can_qualify_both_entry_abilities() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let id = named(&mut g, p, "Vibrance", Zone::Hand);
        g.state.players[p.index()].mana = [0, 0, 0, 2, 3, 0];
        cast_route(
            &mut g,
            id,
            ManaCost {
                colored: [0, 0, 0, 0, 2, 0],
                generic: 3,
            },
        );
        assert!(!g.state.stack.last().unwrap().cast.unwrap().evoked);
        assert_eq!(
            g.state.stack.last().unwrap().cast.unwrap().payment,
            [0, 0, 0, 2, 3, 0]
        );
        resolve(&mut g, Some(Target::Player(p.other())), None);
        assert_eq!(g.state.objects[id as usize].zone, Zone::Battlefield);
        assert_eq!(g.state.players[p.index()].life, 22);
        assert_eq!(g.state.players[p.other().index()].life, 17);
    }
}
#[test]
fn ecl_evoke_uncast_entries_do_not_inherit_cast_qualification() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let id = named(&mut g, p, "Vibrance", Zone::Hand);
        g.move_object(id, Zone::Battlefield);
        resolve(&mut g, Some(Target::Player(p.other())), None);
        assert_eq!(g.state.objects[id as usize].zone, Zone::Battlefield);
        assert_eq!(g.state.players[p.index()].life, 20);
        assert_eq!(g.state.players[p.other().index()].life, 20);
    }
}

fn resolve(g: &mut Game, target: Option<Target>, search: Option<CardId>) {
    g.prepare_triggers();
    for _ in 0..100 {
        if g.state.pending == Pending::Priority
            && g.state.stack.is_empty()
            && g.state.pending_triggers.is_empty()
            && g.state.resolving.is_none()
            && g.state.announcing.is_none()
        {
            return;
        }
        let actions = g.legal_actions();
        let chosen = target
            .map(|target| Action::ChooseTarget { target })
            .filter(|a| actions.contains(a));
        let searched = search
            .map(|card| Action::ChooseSearch { card })
            .filter(|a| actions.contains(a));
        let action = chosen.or(searched).unwrap_or_else(|| {
            if g.state.pending == Pending::Priority {
                Action::Pass
            } else {
                actions
                    .iter()
                    .find(|a| matches!(a, Action::FinishTargets | Action::FinishSearch))
                    .or_else(|| actions.iter().find(|a| !matches!(a, Action::Concede)))
                    .unwrap()
                    .clone()
            }
        });
        checked(g, action);
    }
    panic!("unsettled {:?}", g.state.pending);
}
#[test]
fn ecl_evoke_catharsis_three_payments_token_and_haste_branches() {
    for p in [Player::P0, Player::P1] {
        for w in 0..=2 {
            let mut g = setup(p);
            let body = named(&mut g, p, "Hill Giant", Zone::Battlefield);
            let id = named(&mut g, p, "Catharsis", Zone::Hand);
            for mut g in evoke_both_ways(g, id, [w, 0, 0, 2 - w, 0, 0]) {
                resolve(&mut g, None, None);
                assert_eq!(g.state.objects[id as usize].zone, Zone::Graveyard);
                assert_eq!(g.stats(body).power, if w == 0 { 4 } else { 3 });
                assert_eq!(g.keywords(body).contains(Keywords::HASTE), w == 0);
                let tokens = g
                    .state
                    .objects
                    .iter()
                    .filter(|o| {
                        o.zone == Zone::Battlefield
                            && o.controller == p
                            && o.is_token()
                            && o.card == Card::from_name("@token/c48e9e904360e4cee1deeed8").unwrap()
                    })
                    .count();
                assert_eq!(tokens, if w == 2 { 2 } else { 0 });
                g.finish_cleanup();
                assert_eq!(g.stats(body).power, 3);
                assert!(!g.keywords(body).contains(Keywords::HASTE));
            }
        }
    }
}

#[test]
fn ecl_evoke_emptiness_reanimates_small_creature_or_puts_three_counters() {
    for p in [Player::P0, Player::P1] {
        for (white, first) in [
            (0, Some(1)),
            (0, Some(2)),
            (1, None),
            (2, Some(0)),
            (2, Some(2)),
        ] {
            let mut g = setup(p);
            let grave = named(&mut g, p, "Bear Cub", Zone::Graveyard);
            let foe = named(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
            let id = named(&mut g, p, "Emptiness", Zone::Hand);
            for mut g in evoke_both_ways(g, id, [white, 0, 2 - white, 0, 0, 0]) {
                if let Some(ability) = first {
                    let trigger = g
                        .state
                        .ordering_triggers
                        .iter()
                        .find(|t| t.kind == StackKind::TriggeredAbility { ability })
                        .unwrap()
                        .id;
                    checked(&mut g, Action::PutTrigger { id: trigger });
                }
                resolve(
                    &mut g,
                    Some(Target::Card(if white == 2 { grave } else { foe })),
                    None,
                );
                assert_eq!(g.on_battlefield(grave), white == 2);
                assert_eq!(
                    g.counter_count(foe, CounterKind::MinusOne),
                    if white == 0 { 3 } else { 0 }
                );
                assert_eq!(g.state.objects[id as usize].zone, Zone::Graveyard);
            }
        }
    }
}

#[test]
fn ecl_evoke_uses_the_actual_colors_spent_with_vizier_of_the_menagerie() {
    let p = Player::P0;
    let mut g = setup(p);
    named(&mut g, p, "Vizier of the Menagerie", Zone::Battlefield);
    let card = named(&mut g, p, "Emptiness", Zone::Hand);
    let payment = [0, 2, 0, 0, 0, 0];
    g.state.players[p.index()].mana = payment;
    // All three evoke assignments accept {U}{U} and agree on the choice.
    // The blue mana qualifies for neither colored entry ability.
    checked(
        &mut g,
        Action::Cast {
            card,
            target: None,
            payment,
        },
    );
    let cast = g.state.stack.last().unwrap().cast.unwrap();
    assert!(cast.evoked);
    assert_eq!(cast.payment, payment);
    enter(&mut g, card);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(
        g.state.stack[0].kind,
        StackKind::TriggeredAbility { ability: 2 }
    );
    resolve(&mut g, None, None);
    assert_eq!(g.state.objects[card as usize].zone, Zone::Graveyard);
}

#[test]
fn ecl_evoke_emptiness_reduced_normal_cost_requires_an_explicit_choice() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let card = named(&mut g, p, "Emptiness", Zone::Hand);
        let foe = named(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let black = [0, 0, 2, 0, 0, 0];
        // Each Drover discounts the six-mana spell by two, even when evoked.
        for generic in [4, 2, 0] {
            if generic != 4 {
                named(&mut g, p, "Krosan Drover", Zone::Battlefield);
            }
            let payment = [0, 0, 2, 0, 0, generic];
            g.state.players[p.index()].mana = payment;
            let direct = Action::Cast {
                card,
                target: None,
                payment,
            };
            let mut other = g.clone();
            if generic == 0 {
                assert!(!g.legal_actions().contains(&direct));
                crate::support::reject(&mut g, direct);
                cast_route(
                    &mut other,
                    card,
                    ManaCost {
                        colored: black,
                        generic: 0,
                    },
                );
            } else {
                checked(&mut other, direct);
            }
            let mut normal = g.clone();
            cast_route(
                &mut normal,
                card,
                ManaCost {
                    colored: black,
                    generic: 4,
                },
            );
            for (mut branch, evoked) in [(normal, false), (other, generic == 0)] {
                let cast = branch.state.stack.last().unwrap().cast.unwrap();
                assert_eq!(cast.payment, payment);
                assert_eq!(cast.evoked, evoked);
                resolve(&mut branch, Some(Target::Card(foe)), None);
                assert_eq!(branch.state.objects[foe as usize].zone, Zone::Graveyard);
                assert_eq!(
                    branch.state.objects[card as usize].zone,
                    if evoked {
                        Zone::Graveyard
                    } else {
                        Zone::Battlefield
                    }
                );
            }
        }
    }
}

#[test]
fn ecl_evoke_deceit_bounces_other_permanent_or_reveals_and_discards_nonland() {
    for p in [Player::P0, Player::P1] {
        for blue in 0..=2 {
            let mut g = setup(p);
            let foe = named(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
            let discard = named(&mut g, p.other(), "Bear Cub", Zone::Hand);
            let land = named(&mut g, p.other(), "Forest", Zone::Hand);
            let id = named(&mut g, p, "Deceit", Zone::Hand);
            for mut g in evoke_both_ways(g, id, [0, blue, 2 - blue, 0, 0, 0]) {
                resolve(
                    &mut g,
                    Some(if blue == 2 {
                        Target::Card(foe)
                    } else {
                        Target::Player(p.other())
                    }),
                    None,
                );
                assert_eq!(
                    g.state.objects[foe as usize].zone,
                    if blue == 2 {
                        Zone::Hand
                    } else {
                        Zone::Battlefield
                    }
                );
                assert_eq!(
                    g.state.objects[discard as usize].zone,
                    if blue == 0 {
                        Zone::Graveyard
                    } else {
                        Zone::Hand
                    }
                );
                assert_eq!(g.state.objects[land as usize].zone, Zone::Hand);
                assert_eq!(g.state.objects[id as usize].zone, Zone::Graveyard);
            }
        }
    }
}
#[test]
fn ecl_evoke_wistfulness_exiles_opponents_artifact_or_draws_then_discards() {
    for p in [Player::P0, Player::P1] {
        for blue in 0..=2 {
            let mut g = setup(p);
            let foe = named(&mut g, p.other(), "Hedron Archive", Zone::Battlefield);
            let id = named(&mut g, p, "Wistfulness", Zone::Hand);
            let hand = g.hand_count(p);
            for mut g in evoke_both_ways(g, id, [0, blue, 0, 0, 2 - blue, 0]) {
                resolve(&mut g, Some(Target::Card(foe)), None);
                assert_eq!(
                    g.state.objects[foe as usize].zone,
                    if blue == 0 {
                        Zone::Exile
                    } else {
                        Zone::Battlefield
                    }
                );
                assert_eq!(g.hand_count(p), if blue == 2 { hand } else { hand - 1 });
                assert_eq!(g.state.objects[id as usize].zone, Zone::Graveyard);
            }
        }
    }
}

#[test]
fn ecl_evoke_free_casts_cannot_use_a_second_alternative_or_inherit_payment() {
    for p in [Player::P0, Player::P1] {
        for name in [
            "Vibrance",
            "Catharsis",
            "Deceit",
            "Emptiness",
            "Wistfulness",
        ] {
            let mut g = setup(p);
            named(&mut g, p, "Omniscience", Zone::Battlefield);
            let id = named(&mut g, p, name, Zone::Hand);
            g.state.players[p.index()].mana = [0; 6];
            checked(
                &mut g,
                Action::AnnounceFree {
                    card: id,
                    face: CastFace::Normal,
                    flash_surcharge: false,
                },
            );
            assert!(
                !g.legal_actions()
                    .iter()
                    .any(|a| matches!(a, Action::ChooseSpellCost { .. }))
            );
            let action = g
                .legal_actions()
                .into_iter()
                .find(|a| matches!(a, Action::PayCosts { .. }))
                .unwrap();
            checked(&mut g, action);
            let cast = g.state.stack.last().unwrap().cast.unwrap();
            assert!(!cast.evoked);
            assert_eq!(cast.payment, [0; 6]);
            resolve(&mut g, None, None);
            assert_eq!(g.state.objects[id as usize].zone, Zone::Battlefield);
            assert_eq!(g.state.players[p.index()].life, 20);
            assert_eq!(g.state.players[p.other().index()].life, 20);
        }
    }
}
fn enter(g: &mut Game, id: CardId) {
    for _ in 0..8 {
        if g.on_battlefield(id) {
            return;
        }
        checked(g, Action::Pass);
    }
    panic!("missing entry");
}
#[test]
fn ecl_evoke_exact_entry_sacrifice_follows_current_controller_and_never_rebinds() {
    for p in [Player::P0, Player::P1] {
        for reenter in [true, false] {
            let mut g = setup(p);
            let id = named(&mut g, p, "Vibrance", Zone::Hand);
            g.state.players[p.index()].mana = [0, 0, 0, 1, 1, 0];
            cast_route(
                &mut g,
                id,
                ManaCost {
                    colored: [0, 0, 0, 1, 1, 0],
                    generic: 0,
                },
            );
            enter(&mut g, id);
            if reenter {
                g.move_object(id, Zone::Exile);
                g.move_object(id, Zone::Battlefield);
            } else {
                let object = g.object_ref(id);
                g.change_controller(object, p.other());
            }
            resolve(&mut g, None, None);
            assert_eq!(
                g.state.objects[id as usize].zone,
                if reenter {
                    Zone::Battlefield
                } else {
                    Zone::Graveyard
                }
            );
        }
    }
}
#[test]
fn ecl_evoke_red_damage_can_resolve_after_its_source_has_been_sacrificed() {
    for p in [Player::P0, Player::P1] {
        let mut g = setup(p);
        let id = named(&mut g, p, "Vibrance", Zone::Hand);
        g.state.players[p.index()].mana = [0, 0, 0, 2, 0, 0];
        cast_route(
            &mut g,
            id,
            ManaCost {
                colored: [0, 0, 0, 2, 0, 0],
                generic: 0,
            },
        );
        enter(&mut g, id);
        let damage = g
            .state
            .ordering_triggers
            .iter()
            .find(|t| t.kind == StackKind::TriggeredAbility { ability: 0 })
            .unwrap()
            .id;
        checked(&mut g, Action::PutTrigger { id: damage });
        checked(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(p.other()),
            },
        );
        assert_eq!(
            g.state.stack.last().unwrap().kind,
            StackKind::TriggeredAbility { ability: 2 }
        );
        checked(&mut g, Action::Pass);
        checked(&mut g, Action::Pass);
        assert_eq!(g.state.objects[id as usize].zone, Zone::Graveyard);
        assert_eq!(g.state.players[p.other().index()].life, 20);
        resolve(&mut g, None, None);
        assert_eq!(g.state.players[p.other().index()].life, 17);
    }
}
#[test]
fn ecl_evoke_vibrance_search_is_private_reveals_selection_and_gains_life_after_decline() {
    for p in [Player::P0, Player::P1] {
        for find in [true, false] {
            let mut g = setup(p);
            let land = named(&mut g, p, "Forest", Zone::Library);
            let bad = named(&mut g, p, "Bear Cub", Zone::Library);
            let id = named(&mut g, p, "Vibrance", Zone::Hand);
            g.state.players[p.index()].mana = [0, 0, 0, 0, 2, 0];
            cast_route(
                &mut g,
                id,
                ManaCost {
                    colored: [0, 0, 0, 0, 2, 0],
                    generic: 0,
                },
            );
            for _ in 0..30 {
                if matches!(g.state.pending, Pending::EffectSearch { .. }) {
                    break;
                }
                let actions = g.legal_actions();
                let a = if g.state.pending == Pending::Priority {
                    Action::Pass
                } else {
                    actions
                        .into_iter()
                        .find(|a| matches!(a, Action::PutTrigger { .. }))
                        .unwrap()
                };
                checked(&mut g, a);
            }
            assert!(g.observe(p.other()).search_choice.is_none());
            assert!(
                !g.legal_actions()
                    .contains(&Action::ChooseSearch { card: bad })
            );
            if find {
                checked(&mut g, Action::ChooseSearch { card: land });
            }
            checked(&mut g, Action::FinishSearch);
            resolve(&mut g, None, None);
            assert_eq!(
                g.state.objects[land as usize].zone,
                if find { Zone::Hand } else { Zone::Library }
            );
            assert_eq!(g.state.players[p.index()].life, 22);
            if find {
                assert!(
                    g.observe(p.other())
                        .known_hand
                        .iter()
                        .any(|o| o.card == land)
                );
            }
        }
    }
}

#[test]
fn ecl_evoke_catharsis_normal_cost_both_colors_allows_both_trigger_orders() {
    for p in [Player::P0, Player::P1] {
        for tokens_first in [true, false] {
            let mut g = setup(p);
            let id = named(&mut g, p, "Catharsis", Zone::Hand);
            g.state.players[p.index()].mana = [2, 0, 0, 2, 0, 2];
            cast_route(
                &mut g,
                id,
                ManaCost {
                    colored: [0, 0, 0, 2, 0, 0],
                    generic: 4,
                },
            );
            enter(&mut g, id);
            assert!(
                !g.state
                    .stack
                    .iter()
                    .any(|t| t.kind == StackKind::TriggeredAbility { ability: 2 })
            );
            let ability = if tokens_first { 1 } else { 0 };
            let first = g
                .state
                .ordering_triggers
                .iter()
                .find(|t| t.kind == StackKind::TriggeredAbility { ability })
                .unwrap()
                .id;
            checked(&mut g, Action::PutTrigger { id: first });
            resolve(&mut g, None, None);
            let tokens: Vec<_> = g
                .state
                .objects
                .iter()
                .enumerate()
                .filter(|(_, o)| {
                    o.zone == Zone::Battlefield
                        && o.controller == p
                        && o.is_token()
                        && o.card == Card::from_name("@token/c48e9e904360e4cee1deeed8").unwrap()
                })
                .map(|(i, _)| i as CardId)
                .collect();
            assert_eq!(tokens.len(), 2);
            for token in tokens {
                assert_eq!(g.stats(token).power, if tokens_first { 2 } else { 1 });
                assert_eq!(g.keywords(token).contains(Keywords::HASTE), tokens_first);
            }
            assert_eq!(
                g.stats(id),
                Stats {
                    power: 4,
                    toughness: 5
                }
            );
        }
    }
}
