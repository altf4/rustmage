use super::*;
fn resolve(g: &mut Game, choice: impl Fn(&Action) -> bool) {
    for _ in 0..64 {
        if g.state.pending == Pending::Priority
            && g.state.stack.is_empty()
            && g.state.resolving.is_none()
        {
            return;
        }
        choose(g, |a| {
            matches!(a, Action::Pass | Action::PutTrigger { .. }) || choice(a)
        });
    }
    panic!("unfinished resolution");
}
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn chill_and_geistlight_reduce_their_own_costs_and_apply_their_stack_effects() {
    let p = Player::P1;
    let mut g = scenario(p);
    let giant = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let chill = put(&mut g, p, "Chill of the Grave", Zone::Hand);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
    reject(&mut g, Action::AnnounceCast { card: chill });
    put(&mut g, p, "Selhoff Entomber", Zone::Battlefield);
    cast(&mut g, chill, Some(Target::Card(giant)));
    settle(&mut g);
    assert!(g.object_view(giant).tapped);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    g.state.active = p.other();
    g.begin_step(Step::Untap);
    assert!(g.object_view(giant).tapped);
    let mut g = scenario(p.other());
    let threat = put(&mut g, p.other(), "Hill Giant", Zone::Hand);
    cast(&mut g, threat, None);
    act(&mut g, Action::Pass);
    let snare = put(&mut g, p, "Geistlight Snare", Zone::Hand);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    put(&mut g, p, "Dawnhart Geist", Zone::Battlefield);
    reject(&mut g, Action::AnnounceCast { card: snare });
    put(&mut g, p, "Sigarda's Summons", Zone::Battlefield);
    cast(&mut g, snare, Some(Target::Spell(threat)));
    resolve(&mut g, |a| matches!(a, Action::DeclineResolutionMana));
    assert_eq!(g.object_view(threat).zone, Zone::Graveyard);
}

#[test]
fn cobbled_lancer_and_skywarp_skaab_exile_exact_creature_cards() {
    let p = Player::P0;
    let mut g = scenario(p);
    let lancer = put(&mut g, p, "Cobbled Lancer", Zone::Hand);
    let land = put(&mut g, p, "Forest", Zone::Graveyard);
    reject(&mut g, Action::AnnounceCast { card: lancer });
    let bear = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    act(&mut g, Action::AnnounceCast { card: lancer });
    let wrong = g.object_ref(land);
    reject(&mut g, Action::ChooseAdditionalCost { object: wrong });
    let object = g.object_ref(bear);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Exile);
    g.move_object(lancer, Zone::Graveyard);
    act(&mut g, activate(lancer, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(lancer).zone, Zone::Exile);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    let choices = [0, 1].map(|_| put(&mut g, p, "Bear Cub", Zone::Graveyard));
    let skaab = put(&mut g, p, "Skywarp Skaab", Zone::Hand);
    cast(&mut g, skaab, None);
    resolve(&mut g, |a| {
        matches!(
            a,
            Action::ChooseResolutionCost { .. } | Action::PayResolutionMana { .. }
        ) || matches!(a,Action::ChooseEffectObject{object}|Action::SelectResolutionExile{object}|Action::ChooseAdditionalCost{object} if choices.contains(&object.card))
    });
    for id in choices {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    assert!(g.object_view(skaab).keywords.contains(Keywords::FLYING));
}

#[test]
fn cradle_flash_protects_its_bearer_and_fear_of_death_counts_its_controllers_graveyard() {
    let p = Player::P1;
    let mut g = scenario(p.other());
    let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let cradle = put(&mut g, p, "Cradle of Safety", Zone::Hand);
    act(&mut g, Action::Pass);
    act(&mut g, Action::AnnounceCast { card: cradle });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    target_card(&mut g, own);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, own), (3, 3));
    assert!(g.object_view(own).keywords.contains(Keywords::HEXPROOF));
    for (name, after_entry, owner) in [
        ("Fear of Death", 1, p),
        ("Spontaneous Mutation", 3, p),
        ("Disturbing Conversion", 1, p.other()),
    ] {
        let mut g = scenario(p);
        let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let aura = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, aura, Some(Target::Card(enemy)));
        settle(&mut g);
        assert_eq!(stats(&g, enemy), (after_entry, 3), "{name}");
        put(&mut g, owner.other(), "Mountain", Zone::Graveyard);
        assert_eq!(stats(&g, enemy), (after_entry, 3), "{name}");
        let extra = put(&mut g, owner, "Island", Zone::Graveyard);
        assert_eq!(stats(&g, enemy), (after_entry - 1, 3), "{name}");
        g.move_object(extra, Zone::Hand);
        assert_eq!(stats(&g, enemy), (after_entry, 3), "{name}");
    }
}

#[test]
fn cruel_witness_surveils_only_when_its_controller_casts_a_noncreature() {
    let p = Player::P1;
    let mut g = scenario(p);
    let witness = put(&mut g, p, "Cruel Witness", Zone::Battlefield);
    assert!(g.object_view(witness).keywords.contains(Keywords::FLYING));
    let bear = put(&mut g, p, "Bear Cub", Zone::Hand);
    cast(&mut g, bear, None);
    settle(&mut g);
    let spell = put(&mut g, p, "Short Bow", Zone::Hand);
    let top = g.top_library_card(p).unwrap();
    cast(&mut g, spell, None);
    passes(&mut g);
    assert!(g.observe(p).library_choice.unwrap().surveil);
    assert!(g.observe(p.other()).library_choice.is_none());
    choose(&mut g, |a| {
        matches!(
            a,
            Action::ArrangeLibrary {
                destination: LibraryDestination::Graveyard,
                ..
            }
        )
    });
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Graveyard);
}

#[test]
fn the_exploit_creatures_counter_return_and_offer_the_owners_library_choice() {
    let p = Player::P1;
    for name in ["Diver Skaab", "Repository Skaab", "Overcharged Amalgam"] {
        let mut g = scenario(p);
        let bear = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let spell = put(&mut g, p, "Giant Growth", Zone::Graveyard);
        let to_counter = put(&mut g, p, "Hill Giant", Zone::Hand);
        if name == "Overcharged Amalgam" {
            cast(&mut g, to_counter, None);
        }
        let source = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, source, None);
        passes(&mut g);
        passes(&mut g);
        let mut declines = g.clone();
        act(&mut declines, Action::DeclineEffectPayment);
        settle(&mut declines);
        assert_eq!(declines.object_view(source).zone, Zone::Battlefield);
        let object = g.object_ref(source);
        act(&mut g, Action::Sacrifice { object });
        let target = match name {
            "Diver Skaab" => Target::Card(bear),
            "Repository Skaab" => Target::Card(spell),
            _ => Target::Spell(to_counter),
        };
        choose_trigger_target(&mut g, target);
        if name == "Diver Skaab" {
            passes(&mut g);
            assert_eq!(g.actor(), Some(p.other()));
            choose(&mut g, |a| {
                matches!(
                    a,
                    Action::ChooseLibraryDestination {
                        destination: LibraryDestination::Bottom,
                        ..
                    }
                )
            });
        }
        settle(&mut g);
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        match name {
            "Diver Skaab" => assert_eq!(g.object_view(bear).zone, Zone::Library),
            "Repository Skaab" => assert_eq!(g.object_view(spell).zone, Zone::Hand),
            _ => assert_eq!(g.object_view(to_counter).zone, Zone::Graveyard),
        }
    }
}

#[test]
fn dreadlight_checks_exile_ownership_and_taxes_opposing_targeted_spells() {
    let p = Player::P0;
    let mut g = scenario(p);
    let crab = put(&mut g, p, "Dreadlight Monstrosity", Zone::Battlefield);
    put(&mut g, p.other(), "Forest", Zone::Exile);
    reject(&mut g, activate(crab, 0));
    put(&mut g, p, "Island", Zone::Exile);
    act(&mut g, activate(crab, 0));
    pay(&mut g);
    settle(&mut g);
    assert!(
        g.object_view(crab)
            .keywords
            .contains(Keywords::CANT_BE_BLOCKED)
    );
    let spell = put(&mut g, p.other(), "Giant Growth", Zone::Hand);
    g.state.priority = p.other();
    cast(&mut g, spell, Some(Target::Card(crab)));
    resolve(&mut g, |a| matches!(a, Action::DeclineResolutionMana));
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(stats(&g, crab), (5, 5));
}

#[test]
fn dreamshackle_and_hullbreaker_allow_zero_or_one_independent_targeted_mode() {
    let p = Player::P0;
    for mode in 0..=2 {
        let mut g = scenario(p);
        let src = put(&mut g, p, "Dreamshackle Geist", Zone::Battlefield);
        let foe = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        assert!(g.object_view(src).keywords.contains(Keywords::FLYING));
        g.begin_step(Step::BeginCombat);
        g.give_priority();
        g.prepare_triggers();
        act(&mut g, Action::ChooseMode { mode });
        if mode == 0 {
            assert_eq!(g.state.stack.len(), 0);
        }
        resolve(
            &mut g,
            |a| matches!(a,Action::ChooseTarget{target:Target::Card(id)} if *id==foe),
        );
        assert_eq!(g.object_view(foe).tapped, mode == 1);
        if mode == 2 {
            g.state.objects[foe as usize].tapped = true;
            g.state.active = p.other();
            g.begin_step(Step::Untap);
            assert!(g.object_view(foe).tapped);
        }
    }
    for mode in 0..=2 {
        let mut g = scenario(p.other());
        let hull = put(&mut g, p, "Hullbreaker Horror", Zone::Battlefield);
        let foe = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let creature = put(&mut g, p.other(), "Bear Cub", Zone::Hand);
        cast(&mut g, creature, None);
        act(&mut g, Action::Pass);
        let spell = put(&mut g, p, "Giant Growth", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(hull)));
        act(&mut g, Action::ChooseMode { mode });
        if mode == 0 {
            assert_eq!(g.state.stack.len(), 2);
        }
        resolve(&mut g, |a| {
            matches!(a,Action::ChooseTarget{target:Target::Card(id)}if *id==foe)
                || matches!(a,Action::ChooseTarget{target:Target::Spell(id)}if *id==creature)
        });
        assert_eq!(
            g.object_view(foe).zone,
            if mode == 2 {
                Zone::Hand
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(
            g.object_view(creature).zone,
            if mode == 1 {
                Zone::Hand
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn necroduality_copies_only_nontoken_zombies_and_patchwork_borrows_only_its_exile() {
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Necroduality", Zone::Battlefield);
    let crawler = put(&mut g, p, "Patchwork Crawler", Zone::Hand);
    cast(&mut g, crawler, None);
    settle(&mut g);
    assert_eq!(
        g.state
            .objects
            .iter()
            .filter(|o| o.zone == Zone::Battlefield && o.is_token())
            .count(),
        1
    );
    let donor = put(&mut g, p, "Unholy Officiant", Zone::Graveyard);
    act(&mut g, activate(crawler, 0));
    target_card(&mut g, donor);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.counter_count(crawler, CounterKind::PlusOne), 1);
    let exiled = g.object_ref(donor);
    let borrowed = Action::AnnounceBorrowedAbility {
        card: crawler,
        exiled,
        ability: 0,
        counter_payment: Counters::default(),
    };
    act(&mut g, borrowed.clone());
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.counter_count(crawler, CounterKind::PlusOne), 2);
    g.move_object(donor, Zone::Hand);
    g.move_object(donor, Zone::Exile);
    reject(&mut g, borrowed);
}

#[test]
fn scattered_thoughts_selects_two_cards_and_selhoff_discards_only_a_creature() {
    let p = Player::P0;
    let mut g = scenario(p);
    let entomber = put(&mut g, p, "Selhoff Entomber", Zone::Battlefield);
    put(&mut g, p, "Island", Zone::Hand);
    reject(&mut g, activate(entomber, 0));
    let discard = put(&mut g, p, "Hill Giant", Zone::Hand);
    act(&mut g, activate(entomber, 0));
    let object = g.object_ref(discard);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    let spell = put(&mut g, p, "Scattered Thoughts", Zone::Hand);
    let top: Vec<_> = g.state.players[p.index()]
        .library
        .iter()
        .rev()
        .take(4)
        .copied()
        .collect();
    cast(&mut g, spell, None);
    resolve(&mut g, |a| {
        matches!(a,Action::SelectLibrary{card} if top[1..3].contains(card))
            || matches!(a, Action::FinishLibrarySelection)
    });
    for (n, id) in top.into_iter().enumerate() {
        assert_eq!(
            g.object_view(id).zone,
            if (1..3).contains(&n) {
                Zone::Hand
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn screaming_swarm_mills_for_declared_attackers_and_returns_second_from_top() {
    let p = Player::P1;
    let mut g = scenario(p);
    let swarm = put(&mut g, p, "Screaming Swarm", Zone::Battlefield);
    let attacker = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let size = g.state.players[p.other().index()].library.len();
    begin_attack(&mut g, &[swarm, attacker]);
    choose_trigger_target(&mut g, Target::Player(p.other()));
    g.move_object(attacker, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].library.len(), size - 2);
    let mut g = scenario(p);
    let swarm = put(&mut g, p, "Screaming Swarm", Zone::Graveyard);
    let top = g.top_library_card(p);
    act(&mut g, activate(swarm, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.top_library_card(p), top);
    assert_eq!(
        g.state.players[p.index()].library.iter().rev().nth(1),
        Some(&swarm)
    );
}

#[test]
fn serpentine_ambush_changes_color_creature_types_and_base_stats_until_cleanup() {
    for (name, base) in [("Serpentine Ambush", 5), ("Startling Development", 4)] {
        let p = Player::P0;
        let mut g = scenario(p);
        let host = put(&mut g, p.other(), "Goldhound", Zone::Battlefield);
        g.add_counter(host, CounterKind::PlusOne, 1);
        let spell = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(host)));
        settle(&mut g);
        assert_eq!(stats(&g, host), (base + 1, base + 1));
        for viewer in [p, p.other()] {
            let view = g.observe(viewer);
            let mut forms = view
                .animations
                .iter()
                .filter(|row| row.object == g.object_ref(host));
            let form = forms.next().unwrap();
            assert_eq!(form.base, Some((base, base)));
            assert_eq!(form.colors, Some(2), "{name}");
            assert!(forms.next().is_none());
        }
        let v = g.object_view(host);
        assert_eq!(v.colors, 2);
        assert!(g.has_subtype(host, "Serpent") && !g.has_subtype(host, "Dog"));
        assert!(v.keywords.contains(Keywords::MENACE));
        assert_ne!(g.current_kinds(host) & 16, 0);
        g.begin_step(Step::End);
        g.give_priority();
        passes(&mut g);
        assert!(g.has_subtype(host, "Dog") && !g.has_subtype(host, "Serpent"));
        assert_eq!(stats(&g, host), (2, 2));
        assert_eq!(g.object_view(host).colors, 8);
    }
}
