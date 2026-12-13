use super::*;
use rustmage::{AdditionalCostRoute, PaidCastOrigin};

fn printed(game: &Game, card: CardId, cost: ManaCost) -> Action {
    Action::AnnouncePrintedManaAlternative {
        object: game.object_ref(card),
        face: CastFace::Normal,
        cost,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    }
}

#[test]
fn three_extra_mana_or_a_controlled_creature_are_distinct_even_when_the_spell_cost_is_waived() {
    let p = Player::P0;
    for free in [true, false] {
        let mut g = scenario(p);
        let card = spawn(
            &mut g,
            p,
            identity(8815),
            if free { Zone::Exile } else { Zone::Hand },
        );
        let announce = if free {
            g.grant_exile_free_permission_until_end(p, g.object_ref(card));
            Action::AnnounceExileFree {
                card,
                face: CastFace::Normal,
                flash_surcharge: false,
            }
        } else {
            Action::AnnounceCast { card }
        };
        let base = if free { [0; 6] } else { [0, 0, 0, 0, 1, 1] };
        g.state.players[p.index()].mana = base;
        reject(&mut g, announce.clone());
        let payable = spawn(&mut g, p, identity(8837), Zone::Battlefield);
        let other = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        g.state.players[p.index()].mana[5] += 3;
        act(&mut g, announce);
        assert!(g.observe(p.other()).cost_choices.is_empty());
        for want in [AdditionalCostRoute::Nonmana, AdditionalCostRoute::Mana] {
            let mut branch = g.clone();
            let cost = branch
                .observe(p)
                .cost_choices
                .iter()
                .find(|r| r.additional_cost_route == Some(want))
                .unwrap()
                .index;
            branch_choice(&mut branch, Action::ChooseSpellCost { cost });
            let mut mana = base;
            if want == AdditionalCostRoute::Mana {
                mana[5] += 3;
            }
            for _ in 0..10 {
                match branch.state.pending {
                    Pending::Priority => break,
                    Pending::CastCosts { .. } => {
                        choose(&mut branch, |a| matches!(a, Action::ChooseCastCost { .. }))
                    }
                    Pending::PayCosts { .. } => {
                        act(&mut branch, Action::PayCosts { payment: mana })
                    }
                    Pending::AdditionalCost { .. } => {
                        let object = branch.object_ref(other);
                        reject(&mut branch, Action::ChooseAdditionalCost { object });
                        let object = branch.object_ref(payable);
                        act(&mut branch, Action::ChooseAdditionalCost { object });
                    }
                    ref pending => panic!("unexpected payment choice {pending:?}"),
                }
            }
            assert_eq!(
                branch
                    .state
                    .stack
                    .last()
                    .unwrap()
                    .cast
                    .unwrap()
                    .additional_cost_route,
                Some(want)
            );
            assert_eq!(
                branch.object_view(payable).zone == Zone::Graveyard,
                want == AdditionalCostRoute::Nonmana
            );
            settle(&mut branch);
            assert_eq!(stats(&branch, card), (5, 4));
        }
    }
}

#[test]
fn two_different_colored_hybrid_symbols_can_pay_any_of_the_five_mixed_combinations() {
    let p = Player::P0;
    for (identity_id, left, right, expected) in
        [(8874, 0usize, 3usize, (2, 3)), (8883, 2, 4, (11, 10))]
    {
        for amount in 0..=4 {
            let mut g = scenario(p);
            let card = spawn(&mut g, p, identity(identity_id), Zone::Hand);
            let mut pool = [0; 6];
            pool[left] = amount;
            pool[right] = 4 - amount;
            g.state.players[p.index()].mana = pool;
            act(&mut g, Action::AnnounceCast { card });
            if matches!(g.state.pending, Pending::SpellCost { .. }) {
                choose(&mut g, |a| matches!(a, Action::ChooseSpellCost { .. }));
            }
            act(&mut g, Action::PayCosts { payment: pool });
            settle(&mut g);
            assert_eq!(stats(&g, card), expected);
            if identity_id == 8874 {
                let attacker = put(&mut g, p, "Hill Giant", Zone::Battlefield);
                g.state.step = Step::Attackers;
                g.state.pending = Pending::Attackers;
                assert!(
                    !g.object_view(attacker)
                        .keywords
                        .contains(Keywords::DOUBLE_STRIKE)
                );
                act(&mut g, Action::Attack { card: attacker });
                act(&mut g, Action::FinishAttackers);
                assert!(
                    g.object_view(attacker)
                        .keywords
                        .contains(Keywords::DOUBLE_STRIKE)
                );
            } else {
                let fodder = put(&mut g, p, "Goblin Piker", Zone::Battlefield);
                g.state.objects[card as usize].summoning_sick = false;
                g.state.step = Step::Attackers;
                g.state.pending = Pending::Attackers;
                act(&mut g, Action::Attack { card });
                act(&mut g, Action::FinishAttackers);
                let object = g.object_ref(fodder);
                until(&mut g, |g| {
                    g.legal_actions().contains(&Action::Sacrifice { object })
                });
                act(&mut g, Action::Sacrifice { object });
                assert_eq!(g.object_view(fodder).zone, Zone::Graveyard);
            }
        }
    }
}

#[test]
fn the_alt_cost_exchanges_an_opponents_hand_before_the_caster_selects_private_search_cards() {
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let spell = spawn(&mut g, p, identity(8795), Zone::Hand);
    let discard = put(&mut g, q, "Forest", Zone::Hand);
    let old = put(&mut g, p, "Hill Giant", Zone::Hand);
    let found = ["Swamp", "Island", "Mountain"].map(|name| put(&mut g, p, name, Zone::Library));
    let cost = ManaCost {
        colored: [0, 0, 0, 2, 0, 0],
        generic: 2,
    };
    let action = printed(&g, spell, cost);
    act(&mut g, action);
    pay(&mut g);
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(q));
    assert!(!g.observe(p).objects.iter().any(|o| o.id == discard));
    branch_choice(&mut g, Action::Discard { card: discard });
    if g.legal_actions().contains(&Action::DeclineEffectPayment) {
        act(&mut g, Action::DeclineEffectPayment);
    }
    assert_eq!(g.actor(), Some(p));
    assert!(g.observe(q).search_choice.is_none());
    assert_eq!(g.state.players[q.index()].cards_drawn_this_turn, 1);
    for card in found {
        act(&mut g, Action::ChooseSearch { card });
    }
    if g.legal_actions().contains(&Action::FinishSearch) {
        branch_choice(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert_eq!(
        found
            .into_iter()
            .chain([old])
            .filter(|&id| g.object_view(id).zone == Zone::Graveyard)
            .count(),
        3
    );
}

#[test]
fn the_opponent_only_chooses_among_the_revealed_distinct_names_after_both_private_zones_are_searched()
 {
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let spell = spawn(&mut g, p, identity(8822), Zone::Hand);
    let one = spawn(&mut g, p, identity(8799), Zone::Library);
    let twin = spawn(&mut g, p, identity(8799), Zone::Graveyard);
    let two = spawn(&mut g, p, identity(8787), Zone::Graveyard);
    let three = put(&mut g, p, "Bear Cub", Zone::Library);
    let four = put(&mut g, p, "Hill Giant", Zone::Library);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, Action::ChooseX { value: 2 });
    pay(&mut g);
    pass_pair(&mut g);
    reject(&mut g, Action::ChooseSearch { card: four });
    act(&mut g, Action::ChooseSearch { card: one });
    reject(&mut g, Action::ChooseSearch { card: twin });
    assert!(g.observe(q).search_choice.is_none());
    for card in [two, three] {
        act(&mut g, Action::ChooseSearch { card });
    }
    act(&mut g, Action::FinishSearch);
    assert_eq!(g.actor(), Some(q));
    let wrong = g.object_ref(twin);
    reject(&mut g, Action::ChooseSearchShuffle { object: wrong });
    for card in [one, two] {
        let object = g.object_ref(card);
        branch_choice(&mut g, Action::ChooseSearchShuffle { object });
    }
    settle(&mut g);
    assert_eq!(g.object_view(three).zone, Zone::Battlefield);
    assert_eq!(g.object_view(two).zone, Zone::Library);
    assert_eq!(g.object_view(twin).zone, Zone::Graveyard);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
}

#[test]
fn paying_the_land_masterys_alternate_price_gives_the_opponent_an_actual_tapped_land() {
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = spawn(&mut game, p, identity(8840), Zone::Hand);
    let lands = ["Plains", "Island", "Mountain", "Swamp"]
        .map(|name| put(&mut game, p, name, Zone::Library));
    let nongain = put(&mut game, p, "Hill Giant", Zone::Library);
    let route = printed(
        &game,
        spell,
        ManaCost {
            colored: [0, 0, 0, 0, 1, 0],
            generic: 3,
        },
    );
    act(&mut game, route);
    pay(&mut game);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseSearch { card: nongain });
    for card in lands {
        act(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::FinishSearch);
    for &id in &lands[..3] {
        let object = game.object_ref(id);
        branch_choice(&mut game, Action::ChooseEffectObject { object });
    }
    settle(&mut game);
    for (index, &id) in lands.iter().enumerate() {
        let row = game.object_view(id);
        if index < 3 {
            assert_eq!(row.zone, Zone::Battlefield);
            assert!(row.tapped);
            assert_eq!(row.controller, if index == 0 { p.other() } else { p });
        } else {
            assert_eq!(row.zone, Zone::Hand);
        }
    }
}
