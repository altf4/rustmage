use super::*;
use rustmage::LibraryDestination;

#[test]
fn the_archaic_taxes_the_opponent_then_lets_its_own_controller_copy_with_a_new_target() {
    let p = Player::P0;
    let q = p.other();
    let mut root = scenario(p);
    put(&mut root, p, "Wandering Archaic", Zone::Battlefield);
    let bolt = put(&mut root, q, "Shock", Zone::Hand);
    act(&mut root, Action::Pass);
    cast(&mut root, bolt, Some(Target::Player(p)));
    passes(&mut root);
    let tax = root.observe(q).resolution_payment.unwrap();
    assert_eq!((tax.payer, tax.cost.generic), (q, 2));
    let mut paid = root.clone();
    choose(&mut paid, |a| matches!(a, Action::PayResolutionMana { .. }));
    settle(&mut paid);
    assert_eq!(paid.observe(p).players[p.index()].life, 18);
    assert_eq!(paid.observe(p).players[q.index()].life, 20);
    act(&mut root, Action::DeclineResolutionMana);
    assert_eq!(root.actor(), Some(p));
    let mut decline = root.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.observe(q).players[q.index()].life, 20);
    act(&mut root, Action::ChooseOptional { accept: true });
    act(
        &mut root,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(q),
        },
    );
    act(&mut root, Action::FinishStackTargets);
    settle(&mut root);
    let observed = root.observe(p);
    assert_eq!(
        (
            observed.players[p.index()].life,
            observed.players[q.index()].life
        ),
        (18, 18)
    );
    assert_eq!(observed.players[p.index()].spells_cast_this_turn, 0);
}

#[test]
fn exploring_the_reverse_face_reveals_in_turn_order_and_puts_both_selections_into_hands_together() {
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let card = put(&mut game, p, "Wandering Archaic", Zone::Hand);
    let one = put(&mut game, p, "Shock", Zone::Library);
    let second_spell = put(&mut game, p, "Divination", Zone::Library);
    let land = put(&mut game, p, "Mountain", Zone::Library);
    let secret = put(&mut game, q, "Hill Giant", Zone::Library);
    let taken = put(&mut game, q, "Island", Zone::Library);
    act(&mut game, Action::AnnounceBack { card });
    pay(&mut game);
    assert_eq!(
        game.observe(p).stack[0].source().unwrap().card.name(),
        "Explore the Vastlands"
    );
    passes(&mut game);
    for viewer in [p, q] {
        assert_eq!(
            game.observe(viewer)
                .library_selection
                .unwrap()
                .remaining
                .len(),
            5
        );
    }
    act(&mut game, Action::SelectLibrary { card: one });
    reject(&mut game, Action::SelectLibrary { card: second_spell });
    act(&mut game, Action::SelectLibrary { card: land });
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.actor(), Some(q));
    assert_eq!(game.observe(q).revealed_library_batch.len(), 2);
    assert_eq!(game.observe(p).players[p.index()].hand_count, 0);
    reject(&mut game, Action::SelectLibrary { card: secret });
    act(&mut game, Action::SelectLibrary { card: taken });
    act(&mut game, Action::FinishLibrarySelection);
    settle(&mut game);
    let view = game.observe(q);
    for id in [one, land, taken] {
        assert!(view.known_hand.contains(&visible(&game, q, id).reference));
    }
    for who in [p, q] {
        assert_eq!(view.players[who.index()].life, 23);
    }
    assert!(game.observe(p).objects.iter().all(|o| o.id != secret));
}

#[test]
fn semesters_end_returns_borrowed_permanents_to_the_owner_with_the_proper_entry_counters() {
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let creature = put(&mut game, q, "Grizzly Bears", Zone::Battlefield);
    let opposing = put(&mut game, q, "Goblin Piker", Zone::Battlefield);
    let control = put(&mut game, p, "Confiscate", Zone::Hand);
    let walker = put(&mut game, p, "Liliana of the Veil", Zone::Hand);
    let spell = put(&mut game, p, "Semester's End", Zone::Hand);
    cast(&mut game, control, Some(Target::Card(creature)));
    settle(&mut game);
    cast(&mut game, walker, None);
    settle(&mut game);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, target(opposing));
    reject(&mut game, target(control));
    let mut none = game.clone();
    act(&mut none, Action::FinishTargets);
    pay(&mut none);
    settle(&mut none);
    assert_eq!(visible(&none, p, creature).controller, p);
    for id in [walker, creature] {
        act(&mut game, target(id));
    }
    finish_targets(&mut game);
    settle(&mut game);
    for id in [walker, creature] {
        assert_eq!(visible(&game, q, id).zone, Zone::Exile);
    }
    next_main(&mut game, q);
    let returned = visible(&game, q, creature);
    assert_eq!((returned.zone, returned.controller), (Zone::Battlefield, q));
    assert_eq!(returned.counters.get(CounterKind::PlusOne), 1);
    assert_eq!(returned.counters.get(CounterKind::Loyalty), 0);
    let liliana = visible(&game, q, walker);
    assert_eq!(liliana.counters.get(CounterKind::Loyalty), 4);
    assert_eq!(liliana.counters.get(CounterKind::PlusOne), 0);
}

#[test]
fn strict_proctor_and_reject_present_separate_prices_and_exile_only_a_countered_spell() {
    let p = Player::P1;
    let q = p.other();
    let mut root = scenario(q);
    let proctor = put(&mut root, p, "Strict Proctor", Zone::Battlefield);
    let response = put(&mut root, p, "Reject", Zone::Hand);
    let creature = put(&mut root, q, "Dueling Coach", Zone::Hand);
    assert!(
        visible(&root, q, proctor)
            .keywords
            .contains(Keywords::FLYING)
    );
    cast(&mut root, creature, None);
    act(&mut root, Action::Pass);
    cast(&mut root, response, Some(Target::Spell(creature)));
    passes(&mut root);
    let price = root.observe(q).resolution_payment.unwrap();
    assert_eq!((price.payer, price.cost.generic), (q, 3));
    let mut exile = root.clone();
    act(&mut exile, Action::DeclineResolutionMana);
    settle(&mut exile);
    assert_eq!(visible(&exile, q, creature).zone, Zone::Exile);
    choose(&mut root, |a| matches!(a, Action::PayResolutionMana { .. }));
    reach(&mut root, &target(proctor));
    act(&mut root, target(proctor));
    finish_if_asked(&mut root);
    reach(&mut root, &Action::DeclineResolutionMana);
    let tax = root.observe(q).resolution_payment.unwrap();
    assert_eq!((tax.payer, tax.cost.generic), (q, 2));
    for pay_tax in [false, true] {
        let mut game = root.clone();
        if pay_tax {
            choose(&mut game, |a| matches!(a, Action::PayResolutionMana { .. }));
        } else {
            act(&mut game, Action::DeclineResolutionMana);
        }
        settle(&mut game);
        assert_eq!(
            visible(&game, p, proctor)
                .counters
                .get(CounterKind::PlusOne),
            u64::from(pay_tax)
        );
        assert_eq!(visible(&game, q, creature).zone, Zone::Battlefield);
    }
}

#[test]
fn mentors_guidance_doubles_with_a_wizard_and_each_magecraft_changes_only_base_power() {
    let p = Player::P0;
    let q = p.other();
    for qualifying in [false, true] {
        let mut game = scenario(p);
        if qualifying {
            let sage = put(&mut game, p, "Symmetry Sage", Zone::Battlefield);
            assert!(visible(&game, p, sage).keywords.contains(Keywords::FLYING));
        }
        let own = put(&mut game, p, "Hill Giant", Zone::Battlefield);
        let enemy = put(&mut game, q, "Hill Giant", Zone::Battlefield);
        let spell = put(&mut game, p, "Mentor's Guidance", Zone::Hand);
        game.add_counter(own, CounterKind::PlusOne, 1);
        cast(&mut game, spell, None);
        let mut choices = 0;
        let mut scries = 0;
        for _ in 0..64 {
            let view = game.observe(p);
            if view.stack.is_empty() && view.decision == "priority" {
                break;
            }
            if game.legal_actions().contains(&target(own)) {
                reject(&mut game, target(enemy));
                act(&mut game, target(own));
                if game.legal_actions().contains(&Action::FinishTargets) {
                    act(&mut game, Action::FinishTargets);
                }
                choices += 1;
            } else if let Some(look) = view.library_choice {
                assert_eq!(look.remaining.len(), 1);
                assert!(game.observe(q).library_choice.is_none());
                act(
                    &mut game,
                    Action::ArrangeLibrary {
                        card: look.remaining[0].id,
                        destination: LibraryDestination::Top,
                    },
                );
                scries += 1;
            } else {
                choose(&mut game, |a| {
                    matches!(
                        a,
                        Action::Pass | Action::PutTrigger { .. } | Action::FinishStackTargets
                    )
                });
            }
        }
        assert_eq!(scries, if qualifying { 2 } else { 1 });
        assert_eq!(choices, if qualifying { 2 } else { 0 });
        assert_eq!(
            game.observe(p).players[p.index()].cards_drawn_this_turn,
            scries
        );
        assert_eq!(
            (
                visible(&game, p, own).power,
                visible(&game, p, own).toughness
            ),
            (if qualifying { 3 } else { 4 }, 4)
        );
        assert_eq!(visible(&game, p, enemy).power, 3);
        next_main(&mut game, q);
        assert_eq!(
            (
                visible(&game, p, own).power,
                visible(&game, p, own).toughness
            ),
            (4, 4)
        );
    }
}

#[test]
fn mercurial_forms_are_chosen_during_resolution_and_each_one_expires() {
    let p = Player::P0;
    let q = p.other();
    let mut root = scenario(p);
    let victim = put(&mut root, q, "Llanowar Elves", Zone::Battlefield);
    let land = put(&mut root, q, "Island", Zone::Battlefield);
    let spell = put(&mut root, p, "Mercurial Transformation", Zone::Hand);
    act(&mut root, Action::AnnounceCast { card: spell });
    reject(&mut root, target(land));
    act(&mut root, target(victim));
    finish_targets(&mut root);
    passes(&mut root);
    let mut outcomes = Vec::new();
    for accept in [false, true] {
        let mut game = root.clone();
        act(&mut game, Action::ChooseOptional { accept });
        settle(&mut game);
        let form = visible(&game, p, victim);
        assert_eq!(form.colors, 2);
        assert!(!form.has_subtype("Elf"));
        assert_eq!(form.power, form.toughness);
        outcomes.push((
            form.has_subtype("Frog"),
            form.has_subtype("Octopus"),
            form.power,
        ));
        act(&mut game, Action::Pass);
        reject(&mut game, Action::TapMana { card: victim });
        next_main(&mut game, q);
        assert!(visible(&game, q, victim).has_subtype("Elf"));
        assert_eq!(visible(&game, q, victim).colors, 16);
        assert!(
            game.legal_actions()
                .contains(&Action::TapMana { card: victim })
        );
    }
    outcomes.sort_unstable();
    assert_eq!(outcomes, [(false, true, 4), (true, false, 1)]);
}

#[test]
fn multiple_choice_distinguishes_each_x_and_bounces_before_the_elemental_enters() {
    let p = Player::P1;
    let q = p.other();
    for x in [0, 1, 2, 3, 4, 5] {
        let mut root = scenario(p);
        let spell = put(&mut root, p, "Multiple Choice", Zone::Hand);
        let own = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut root, q, "Goblin Piker", Zone::Battlefield);
        let top = put(&mut root, p, "Mountain", Zone::Library);
        act(&mut root, Action::AnnounceCast { card: spell });
        act(&mut root, Action::ChooseX { value: x });
        pay(&mut root);
        passes(&mut root);
        if x == 1 || x >= 4 {
            assert_eq!(root.observe(p).library_choice.unwrap().remaining.len(), 1);
            act(
                &mut root,
                Action::ArrangeLibrary {
                    card: top,
                    destination: LibraryDestination::Top,
                },
            );
            assert_eq!(visible(&root, p, top).zone, Zone::Hand);
        }
        let optional_return = x == 2 || x >= 4;
        let mut visiting = vec![root];
        let mut outcomes = Vec::new();
        for _ in 0..5 {
            let mut children = vec![];
            for game in visiting {
                let observation = game.observe(p);
                if observation.decision == "priority" {
                    let ours_returned = visible(&game, p, own).zone == Zone::Hand;
                    let theirs_returned = visible(&game, q, enemy).zone == Zone::Hand;
                    outcomes.push((ours_returned, theirs_returned));
                    let tokens: Vec<_> = observation
                        .objects
                        .iter()
                        .filter(|o| o.is_token())
                        .collect();
                    assert_eq!(tokens.len(), usize::from(x >= 3));
                    if let Some(token) = tokens.first() {
                        assert_eq!(
                            (token.card, token.controller),
                            (Card::from_catalogue_id(8983), p)
                        );
                    }
                    assert_eq!(
                        observation.players[p.index()].cards_drawn_this_turn,
                        u64::from(x == 1 || x >= 4)
                    );
                    continue;
                }
                assert!(optional_return);
                assert!(observation.objects.iter().all(|o| !o.is_token()));
                for action in game.legal_actions() {
                    match action {
                        Action::ChooseOptional { .. } => assert_eq!(game.actor(), Some(p)),
                        Action::ChooseEffectObject { object }
                            if object.card == own || object.card == enemy =>
                        {
                            assert_eq!(game.actor(), Some(if object.card == own { p } else { q }));
                        }
                        _ => continue,
                    }
                    let mut branch = game.clone();
                    act(&mut branch, action);
                    children.push(branch);
                }
            }
            visiting = children;
            if visiting.is_empty() {
                break;
            }
        }
        outcomes.sort_unstable();
        outcomes.dedup();
        let expected = if optional_return {
            vec![(false, false), (false, true), (true, false)]
        } else {
            vec![(false, false)]
        };
        assert_eq!(outcomes, expected, "X={x}");
    }
}

#[test]
fn snow_day_loots_with_zero_targets_and_preserves_the_next_untap_exception_of_each_legal_target() {
    let p = Player::P0;
    let q = p.other();
    for count in [0, 2] {
        let mut game = scenario(p);
        let subjects =
            ["Grizzly Bears", "Hill Giant"].map(|n| put(&mut game, q, n, Zone::Battlefield));
        let spell = put(&mut game, p, "Snow Day", Zone::Hand);
        let first = put(&mut game, p, "Island", Zone::Library);
        let top = put(&mut game, p, "Mountain", Zone::Library);
        act(&mut game, Action::AnnounceCast { card: spell });
        for &id in &subjects[..count] {
            act(&mut game, target(id));
        }
        finish_targets(&mut game);
        passes(&mut game);
        assert_eq!(game.observe(p).players[p.index()].cards_drawn_this_turn, 2);
        assert_eq!(visible(&game, p, first).zone, Zone::Hand);
        for id in subjects {
            let view = visible(&game, q, id);
            assert_eq!(view.tapped, count != 0);
            assert_eq!(view.counters.get(CounterKind::Stun), 0);
        }
        act(&mut game, Action::Discard { card: top });
        settle(&mut game);
        next_main(&mut game, q);
        for id in subjects {
            assert_eq!(visible(&game, q, id).tapped, count != 0);
        }
        next_main(&mut game, p);
        next_main(&mut game, q);
        for id in subjects {
            assert!(!visible(&game, q, id).tapped);
        }
    }
}

#[test]
fn onyx_orders_her_private_selection_forces_a_strongest_sacrifice_and_resolves_seven_rounds() {
    let p = Player::P0;
    let q = p.other();
    let mut root = scenario(p);
    let walker = put(&mut root, p, "Professor Onyx", Zone::Hand);
    let top = ["Grizzly Bears", "Island", "Swamp"].map(|n| put(&mut root, p, n, Zone::Library));
    let strongest = ["Hill Giant", "Hill Giant"].map(|n| put(&mut root, q, n, Zone::Battlefield));
    let weak = put(&mut root, q, "Goblin Piker", Zone::Battlefield);
    cast(&mut root, walker, None);
    settle(&mut root);
    assert_eq!(
        visible(&root, p, walker).counters.get(CounterKind::Loyalty),
        5
    );
    reject(&mut root, activate(walker, 2));
    let mut plus = root.clone();
    act(&mut plus, activate(walker, 0));
    finish_if_asked(&mut plus);
    passes(&mut plus);
    assert_eq!(plus.observe(p).players[p.index()].life, 19);
    let looked = plus.observe(p).library_selection.unwrap();
    assert_eq!(looked.remaining.len(), 3);
    assert!(plus.observe(q).library_selection.is_none());
    reject(&mut plus, Action::FinishLibrarySelection);
    act(&mut plus, Action::SelectLibrary { card: top[1] });
    if plus
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut plus, Action::FinishLibrarySelection);
    }
    settle(&mut plus);
    assert_eq!(visible(&plus, p, top[1]).zone, Zone::Hand);
    for id in [top[0], top[2]] {
        assert_eq!(visible(&plus, q, id).zone, Zone::Graveyard);
    }
    reject(&mut plus, activate(walker, 1));
    let mut minus = root.clone();
    act(&mut minus, activate(walker, 1));
    finish_if_asked(&mut minus);
    passes(&mut minus);
    assert_eq!(minus.actor(), Some(q));
    let smaller = visible(&minus, q, weak).reference;
    reject(&mut minus, Action::Sacrifice { object: smaller });
    let elected = visible(&minus, q, strongest[1]).reference;
    act(&mut minus, Action::Sacrifice { object: elected });
    settle(&mut minus);
    assert_eq!(visible(&minus, q, strongest[0]).zone, Zone::Battlefield);
    assert_eq!(visible(&minus, q, strongest[1]).zone, Zone::Graveyard);
    let hand = ["Mountain", "Swamp"].map(|n| put(&mut root, q, n, Zone::Hand));
    root.add_counter(walker, CounterKind::Loyalty, 3);
    act(&mut root, activate(walker, 2));
    finish_if_asked(&mut root);
    passes(&mut root);
    for id in hand {
        act(&mut root, Action::Discard { card: id });
    }
    settle(&mut root);
    assert_eq!(root.observe(q).players[q.index()].life, 5);
    assert_eq!(root.observe(q).players[q.index()].hand_count, 0);
    assert_eq!(visible(&root, q, walker).zone, Zone::Graveyard);
}
