use super::*;

fn verify_mana(g: &Game, p: Player, id: CardId, permitted: &[usize]) {
    for i in 0..6 {
        let mut b = g.clone();
        b.state.players[p.index()].mana = [0; 6];
        let tap = mana(id, 0, i, [0; 6]);
        if permitted.contains(&i) {
            checked(&mut b, tap.clone());
            assert_eq!(b.state.players[p.index()].mana[i], 1);
            assert!(b.object_view(id).tapped);
            assert!(b.state.stack.is_empty());
            reject(&mut b, tap);
        } else {
            reject(&mut b, tap);
        }
    }
}

#[test]
fn each_snarl_may_reveal_either_subtype_from_hand_and_produces_exactly_its_two_colors() {
    let p = Player::P1;
    for (name, basic, dual, colors) in [
        ("Frostboil Snarl", "Island", "Sacred Foundry", [1, 3]),
        ("Furycalm Snarl", "Mountain", "Godless Shrine", [3, 0]),
        ("Necroblossom Snarl", "Swamp", "Breeding Pool", [2, 4]),
        ("Shineshadow Snarl", "Plains", "Overgrown Tomb", [0, 2]),
        ("Vineglimmer Snarl", "Forest", "Steam Vents", [4, 1]),
    ] {
        let mut g = scenario(p);
        put(&mut g, p, basic, Zone::Battlefield);
        let good = [basic, dual].map(|n| put(&mut g, p, n, Zone::Hand));
        let bad = put(&mut g, p, "Hill Giant", Zone::Hand);
        let foreign = put(&mut g, p.other(), basic, Zone::Hand);
        let source = play(&mut g, p, name);
        assert!(g.observe(p.other()).actions.is_empty());
        for id in [bad, foreign] {
            let object = Some(g.object_ref(id));
            reject(&mut g, Action::ChooseEntryBehold { object });
        }
        for selected in [None, Some(good[0]), Some(good[1])] {
            let mut b = g.clone();
            let object = selected.map(|id| b.object_ref(id));
            checked(&mut b, Action::ChooseEntryBehold { object });
            finish(&mut b);
            assert_eq!(b.object_view(source).tapped, selected.is_none(), "{name}");
            for id in good {
                assert_eq!(
                    b.observe(p.other()).known_hand.contains(&b.object_ref(id)),
                    selected == Some(id)
                );
                assert_eq!(b.object_view(id).zone, Zone::Hand);
            }
            if selected.is_some() {
                verify_mana(&b, p, source, &colors);
            } else {
                reject(&mut b, mana(source, 0, colors[0], [0; 6]));
            }
        }
    }
}

#[test]
fn each_campus_enters_tapped_makes_both_colors_and_pays_four_for_one_private_scry() {
    let p = Player::P0;
    for (name, colors) in [
        ("Lorehold Campus", [3, 0]),
        ("Prismari Campus", [1, 3]),
        ("Quandrix Campus", [4, 1]),
        ("Silverquill Campus", [0, 2]),
        ("Witherbloom Campus", [2, 4]),
    ] {
        let mut g = scenario(p);
        let land = play(&mut g, p, name);
        assert!(g.object_view(land).tapped);
        reject(&mut g, ability(land, 1));
        next_main(&mut g);
        next_main(&mut g);
        verify_mana(&g, p, land, &colors);
        g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
        reject(&mut g, ability(land, 1));
        g.state.players[p.index()].mana[5] = 4;
        let top = put(&mut g, p, "Divination", Zone::Library);
        activate(&mut g, land, 1, None);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert!(g.object_view(land).tapped);
        pass_pair(&mut g);
        assert!(g.observe(p.other()).library_choice.is_none());
        assert!(g.observe(p.other()).objects.iter().all(|o| o.id != top));
        for destination in [LibraryDestination::Top, LibraryDestination::Bottom] {
            let mut b = g.clone();
            checked(
                &mut b,
                Action::ArrangeLibrary {
                    card: top,
                    destination,
                },
            );
            finish(&mut b);
            let lib = &b.state.players[p.index()].library;
            assert_eq!(
                if destination == LibraryDestination::Top {
                    *lib.last().unwrap()
                } else {
                    lib[0]
                },
                top
            );
        }
    }
}

#[test]
fn the_commons_requires_an_independent_payment_on_entry_and_then_taps_for_any_color() {
    let p = Player::P1;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let source = put(&mut g, p, "Forest", Zone::Battlefield);
    let land = play(&mut g, p, "Archway Commons");
    assert!(g.object_view(land).tapped);
    pass_pair(&mut g);
    let mut no = g.clone();
    checked(&mut no, Action::DeclineResolutionMana);
    finish(&mut no);
    assert_eq!(no.object_view(land).zone, Zone::Graveyard);
    checked(&mut g, Action::TapMana { card: source });
    checked(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 1, 0],
        },
    );
    finish(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Battlefield);
    assert!(g.object_view(land).tapped);
    next_main(&mut g);
    next_main(&mut g);
    verify_mana(&g, p, land, &[0, 1, 2, 3, 4]);
}

#[test]
fn a_tunnel_checks_effective_power_on_announcement_and_resolution_and_the_evasion_expires() {
    let p = Player::P0;
    let mut g = scenario(p);
    let land = play(&mut g, p, "Access Tunnel");
    verify_mana(&g, p, land, &[5]);
    let ally = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let big = put(&mut g, p, "Shivan Dragon", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    act(&mut g, ability(land, 1));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(big),
        },
    );
    assert!(g.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(foe)
    }));
    target(&mut g, Target::Card(ally));
    pay(&mut g);
    for early in [false, true] {
        let mut b = g.clone();
        if !early {
            finish(&mut b);
        }
        let buff = put(&mut b, p, "Giant Growth", Zone::Hand);
        cast(&mut b, buff, Some(Target::Card(ally)));
        finish(&mut b);
        attack(&mut b, &[ally]);
        reach(&mut b, |g| {
            g.legal_actions().contains(&Action::FinishBlockers)
        });
        let block = Action::Block {
            blocker: foe,
            attacker: ally,
        };
        if early {
            checked(&mut b, block);
        } else {
            reject(&mut b, block);
        }
        act(&mut b, Action::FinishBlockers);
        next_main(&mut b);
        assert!(!b.keywords(ally).contains(Keywords::CANT_BE_BLOCKED));
    }
}

#[test]
fn hand_count_opens_the_biblioplex_at_zero_or_seven_and_the_top_card_remains_private_until_taken() {
    let p = Player::P0;
    for n in [0, 1, 6, 7, 8] {
        for top_name in ["Divination", "Hill Giant"] {
            let mut g = scenario(p);
            let land = play(&mut g, p, "The Biblioplex");
            verify_mana(&g, p, land, &[5]);
            for _ in 0..n {
                put(&mut g, p, "Island", Zone::Hand);
            }
            let top = put(&mut g, p, top_name, Zone::Library);
            if n != 0 && n != 7 {
                reject(&mut g, ability(land, 1));
                continue;
            }
            activate(&mut g, land, 1, None);
            pass_pair(&mut g);
            assert!(g.observe(p.other()).library_selection.is_none());
            assert!(g.observe(p.other()).objects.iter().all(|o| o.id != top));
            if top_name == "Divination" {
                let mut take = g.clone();
                checked(&mut take, Action::SelectLibrary { card: top });
                act(&mut take, Action::FinishLibrarySelection);
                finish(&mut take);
                assert_eq!(take.object_view(top).zone, Zone::Hand);
                assert!(
                    take.observe(p.other())
                        .known_hand
                        .contains(&take.object_ref(top))
                );
            } else {
                reject(&mut g, Action::SelectLibrary { card: top });
            }
            if g.legal_actions().contains(&Action::FinishLibrarySelection)
                && !g
                    .legal_actions()
                    .contains(&Action::OrderLibraryBottom { card: top })
            {
                act(&mut g, Action::FinishLibrarySelection);
            }
            let mut keep = g.clone();
            checked(&mut keep, Action::FinishLibrarySelection);
            finish(&mut keep);
            assert_eq!(*keep.state.players[p.index()].library.last().unwrap(), top);
            checked(&mut g, Action::OrderLibraryBottom { card: top });
            finish(&mut g);
            assert_eq!(g.object_view(top).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn the_hall_filters_a_single_mana_and_places_counters_only_at_sorcery_speed_after_a_real_cast() {
    let p = Player::P1;
    let mut g = scenario(p);
    let land = play(&mut g, p, "Hall of Oracles");
    let creature = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    verify_mana(&g, p, land, &[5]);
    reject(&mut g, ability(land, 2));
    for i in 0..5 {
        let mut b = g.clone();
        b.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
        checked(&mut b, mana(land, 1, i, [0, 0, 0, 0, 0, 1]));
        assert!(b.object_view(land).tapped);
        assert_eq!(b.state.players[p.index()].mana[i], 1);
        assert_eq!(b.state.players[p.index()].mana[5], 0);
    }
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(p.other())));
    reject(&mut g, ability(land, 2));
    let counter = put(&mut g, p.other(), "Negate", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, counter, Some(Target::Spell(spell)));
    finish(&mut g);
    let mut later = g.clone();
    reach(&mut later, |g| {
        g.state.step == Step::BeginCombat && g.state.pending == Pending::Priority
    });
    reject(&mut later, ability(land, 2));
    activate(&mut g, land, 2, Some(Target::Card(creature)));
    finish(&mut g);
    assert_eq!(g.counter_count(creature, CounterKind::PlusOne), 1);
}
