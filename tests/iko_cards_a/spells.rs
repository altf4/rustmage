use super::*;

#[test]
fn farfinder_can_decline_fail_to_find_or_reveal_a_single_basic_before_shuffling() {
    let p = Player::P1;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Island", Zone::Library);
    let nonbasic = put(&mut g, p, "Field of Ruin", Zone::Library);
    let spell = put(&mut g, p, "Shock", Zone::Library);
    let finder = hand(&mut g, p, "Farfinder");
    let before = g.state.players[p.index()].library.clone();
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
    cast(&mut g, finder, None);
    pass_pair(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(stats(&g, finder), (1, 1));
    assert!(g.keywords(finder).contains(Keywords::VIGILANCE));
    pass_pair(&mut g);
    let mut declined = g.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert_eq!(declined.state.players[p.index()].library, before);
    act(&mut g, Action::ChooseOptional { accept: true });
    assert!(g.observe(p).search_choice.is_some());
    assert!(g.observe(p.other()).search_choice.is_none());
    for card in [nonbasic, spell] {
        reject(&mut g, Action::ChooseSearch { card });
    }
    let mut failed = g.clone();
    act(&mut failed, Action::FinishSearch);
    settle(&mut failed);
    assert_eq!(failed.hand_count(p), 0);
    assert_ne!(failed.state.players[p.index()].library, before);
    g = branch(g, Action::ChooseSearch { card: land });
    act(&mut g, Action::FinishSearch);
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Hand);
    assert_eq!(g.hand_count(p), 1);
    assert!(
        g.observe(p.other())
            .known_hand
            .contains(&g.object_ref(land))
    );
    assert!(
        !g.observe(p.other())
            .objects
            .iter()
            .any(|o| o.id == spell || o.id == nonbasic)
    );
    assert_ne!(
        g.state.players[p.index()].library.to_vec(),
        before
            .into_iter()
            .filter(|&id| id != land)
            .collect::<Vec<_>>()
    );
}

#[test]
fn anticipate_look_selection_and_bottom_order_are_private_and_owned() {
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = hand(&mut g, p, "Anticipate");
    let below = put(&mut g, p, "Mountain", Zone::Library);
    let [third, middle, top] =
        ["Shock", "Island", "Divination"].map(|name| put(&mut g, p, name, Zone::Library));
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
    cast(&mut g, spell, None);
    pass_pair(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    let view = g.observe(p).library_selection.unwrap();
    assert_eq!(
        view.remaining.iter().map(|o| o.id).collect::<Vec<_>>(),
        [top, middle, third]
    );
    assert_eq!((view.minimum, view.maximum), (1, 1));
    assert!(g.observe(p.other()).library_selection.is_none());
    reject(&mut g, Action::SelectLibrary { card: below });
    reject(&mut g, Action::FinishLibrarySelection);
    g = branch(g, Action::SelectLibrary { card: middle });
    reject(&mut g, Action::SelectLibrary { card: top });
    act(&mut g, Action::FinishLibrarySelection);
    let mut results = Vec::new();
    for [first, second] in [[third, top], [top, third]] {
        let mut result = branch(g.clone(), Action::OrderLibraryBottom { card: first });
        reject(&mut result, Action::OrderLibraryBottom { card: first });
        act(&mut result, Action::OrderLibraryBottom { card: second });
        settle(&mut result);
        assert_eq!(result.top_library_card(p), Some(below));
        assert_eq!(result.object_view(middle).zone, Zone::Hand);
        assert_eq!(result.state.players[p.index()].cards_drawn_this_turn, 0);
        assert_eq!(
            &result.state.players[p.index()].library[..2],
            &[second, first]
        );
        let opponent = result.observe(p.other());
        assert!(
            !opponent
                .objects
                .iter()
                .any(|o| [top, middle, third].contains(&o.id))
        );
        results.push(serde_json::to_value(opponent).unwrap());
    }
    assert_eq!(results[0], results[1]);
}

#[test]
fn anticipate_does_not_draw_from_short_or_empty_libraries() {
    let p = Player::P1;
    for count in [0, 1] {
        let mut g = scenario(p);
        for id in g.state.players[p.index()].library.clone() {
            g.move_object(id, Zone::Exile);
        }
        let only = (count == 1).then(|| put(&mut g, p, "Island", Zone::Library));
        let spell = hand(&mut g, p, "Anticipate");
        cast(&mut g, spell, None);
        pass_pair(&mut g);
        if g.observe(p).library_selection.is_some() {
            act(
                &mut g,
                Action::SelectLibrary {
                    card: only.unwrap(),
                },
            );
            act(&mut g, Action::FinishLibrarySelection);
        }
        settle(&mut g);
        assert_eq!(g.hand_count(p), count);
        assert!(g.state.players[p.index()].library.is_empty());
        assert!(g.outcome().is_none());
    }
}

#[test]
fn convolute_allows_only_the_spell_controller_to_pay_four_and_respects_uncounterability() {
    let p = Player::P1;
    for (name, mana, pays, survives) in [
        ("Bear Cub", 4, false, false),
        ("Bear Cub", 4, true, true),
        ("Bear Cub", 3, false, false),
        ("Thrun, Breaker of Silence", 4, false, true),
    ] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, name, Zone::Hand);
        let answer = hand(&mut g, p.other(), "Convolute");
        cast(&mut g, spell, None);
        act(&mut g, Action::Pass);
        g.state.players[p.other().index()].mana = [0, 1, 0, 0, 0, 2];
        cast(&mut g, answer, Some(Target::Spell(spell)));
        assert_eq!(g.state.players[p.other().index()].mana, [0; 6]);
        g.state.players[p.index()].mana = [0, 0, 0, 0, 0, mana];
        pass_pair(&mut g);
        let payment = Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 4],
        };
        if g.legal_actions().contains(&Action::DeclineResolutionMana) {
            assert_eq!(g.actor(), Some(p));
            assert_eq!(g.legal_actions().contains(&payment), mana == 4);
            reject(
                &mut g,
                Action::PayResolutionMana {
                    payment: [0, 0, 0, 0, 0, 3],
                },
            );
            act(
                &mut g,
                if pays {
                    payment
                } else {
                    Action::DeclineResolutionMana
                },
            );
        } else {
            assert_eq!(mana, 3);
        }
        settle(&mut g);
        assert_eq!(
            g.state.players[p.index()].mana[5],
            if pays { 0 } else { mana }
        );
        assert_eq!(
            g.object_view(spell).zone,
            if survives {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn facet_reader_draws_before_the_private_discard_and_pays_by_tapping() {
    let p = Player::P0;
    let mut g = scenario(p);
    let reader = deploy(&mut g, "Facet Reader", [0, 1, 0, 0, 0, 1]);
    assert_eq!(stats(&g, reader), (1, 2));
    let old = put(&mut g, p, "Island", Zone::Hand);
    let new = put(&mut g, p, "Shock", Zone::Library);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut g, activate(reader));
    g.state.objects[reader as usize].summoning_sick = false;
    act(&mut g, activate(reader));
    complete(&mut g);
    assert!(g.object_view(reader).tapped);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    pass_pair(&mut g);
    assert_eq!(g.hand_count(p), 2);
    assert!(
        !g.observe(p.other())
            .objects
            .iter()
            .any(|o| o.id == old || o.id == new)
    );
    reject(&mut g, Action::Discard { card: reader });
    for (card, kept) in [(old, new), (new, old)] {
        let mut result = branch(g.clone(), Action::Discard { card });
        settle(&mut result);
        assert_eq!(result.object_view(card).zone, Zone::Graveyard);
        assert_eq!(result.object_view(kept).zone, Zone::Hand);
        assert!(
            !result
                .observe(p.other())
                .objects
                .iter()
                .any(|o| o.id == kept)
        );
    }
}

#[test]
fn lynx_taps_only_an_opposing_creature_and_its_lock_survives_control_change_but_not_blink() {
    let p = Player::P1;
    let mut g = scenario(p);
    let victim = field(&mut g, p.other(), "Glimmerbell");
    let ally = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let lynx = hand(&mut g, p, "Frost Lynx");
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 2];
    cast(&mut g, lynx, None);
    pass_pair(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(stats(&g, lynx), (2, 2));
    reject(&mut g, target(ally));
    act(&mut g, target(victim));
    complete(&mut g);
    let mut stale = g.clone();
    stale.move_object(victim, Zone::Exile);
    stale.move_object(victim, Zone::Battlefield);
    settle(&mut stale);
    assert!(!stale.object_view(victim).tapped);
    assert!(stale.observe(p).next_controller_untap_locks.is_empty());
    let mut tapped = g.clone();
    tapped.state.objects[victim as usize].tapped = true;
    settle(&mut tapped);
    act(&mut tapped, Action::Pass);
    act(&mut tapped, activate(victim));
    complete(&mut tapped);
    settle(&mut tapped);
    assert!(!tapped.object_view(victim).tapped);
    assert_eq!(
        tapped.observe(p).next_controller_untap_locks,
        [tapped.object_ref(victim)]
    );
    settle(&mut g);
    assert!(g.object_view(victim).tapped);
    let locked = g.object_ref(victim);
    g.record_control(locked, p, None);
    next_main(&mut g);
    assert_eq!(g.observe(p).next_controller_untap_locks, [locked]);
    next_main(&mut g);
    assert!(g.object_view(victim).tapped);
    assert!(g.observe(p).next_controller_untap_locks.is_empty());
}

#[test]
fn gust_requires_a_flying_creature_for_its_discount_and_a_live_opposing_nonland_to_draw() {
    let p = Player::P0;
    for flyer in ["none", "vehicle", "counter", "printed"] {
        let mut g = scenario(p);
        let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        match flyer {
            "vehicle" => {
                let ship = put(&mut g, p, "Valor's Flagship", Zone::Battlefield);
                assert!(g.keywords(ship).contains(Keywords::FLYING));
                assert_eq!(g.object_view(ship).kinds & 1, 0);
            }
            "counter" => g.add_counter(own, CounterKind::Flying, 1),
            "printed" => {
                field(&mut g, p, "Glimmerbell");
            }
            _ => {}
        }
        let enchantment = put(&mut g, p.other(), "Glorious Anthem", Zone::Battlefield);
        let land = put(&mut g, p.other(), "Island", Zone::Battlefield);
        let gust = hand(&mut g, p, "Gust of Wind");
        g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
        if matches!(flyer, "none" | "vehicle") {
            reject(&mut g, Action::AnnounceCast { card: gust });
            g.state.players[p.index()].mana[5] = 3;
        }
        act(&mut g, Action::AnnounceCast { card: gust });
        reject(&mut g, target(own));
        reject(&mut g, target(land));
        act(&mut g, target(enchantment));
        complete(&mut g);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        let mut lost = g.clone();
        lost.change_controller(lost.object_ref(enchantment), p);
        settle(&mut lost);
        assert_eq!(lost.object_view(enchantment).zone, Zone::Battlefield);
        assert_eq!(lost.hand_count(p), 0);
        settle(&mut g);
        assert_eq!(g.object_view(enchantment).zone, Zone::Hand);
        assert_eq!(g.hand_count(p.other()), 1);
        assert_eq!(g.hand_count(p), 1);
    }
}

#[test]
fn of_one_mind_requires_control_of_two_different_groups_and_changeling_only_counts_as_human() {
    let p = Player::P1;
    let mut g = scenario(p);
    let human = field(&mut g, p, "Facet Reader");
    let bear = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let changeling = put(&mut g, p, "Barkform Harvester", Zone::Battlefield);
    let spell = hand(&mut g, p, "Of One Mind");
    let cast_spell = Action::AnnounceCast { card: spell };
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    reject(&mut g, cast_spell.clone());
    let mut full = g.clone();
    full.state.players[p.index()].mana[5] = 2;
    cast(&mut full, spell, None);
    settle(&mut full);
    assert_eq!(full.hand_count(p), 2);
    assert_eq!(full.state.players[p.index()].mana, [0; 6]);
    g.move_object(human, Zone::Graveyard);
    reject(&mut g, cast_spell.clone());
    g.record_control(g.object_ref(bear), p, None);
    let mut no_human = g.clone();
    no_human.move_object(changeling, Zone::Graveyard);
    reject(&mut no_human, cast_spell);
    cast(&mut g, spell, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(g.hand_count(p), 2);
}

#[test]
fn keep_safe_recognizes_land_aura_and_multiple_targets_and_requires_a_live_friendly_target() {
    let p = Player::P0;
    for name in ["Cleansing Wildfire", "Pacifism", "Frostveil Ambush"] {
        let mut g = scenario(p.other());
        let creature = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let land = put(&mut g, p, "Forest", Zone::Battlefield);
        let second = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let threat = hand(&mut g, p.other(), name);
        let save = hand(&mut g, p, "Keep Safe");
        let protected = if name == "Cleansing Wildfire" {
            land
        } else {
            creature
        };
        if name == "Frostveil Ambush" {
            announce(
                &mut g,
                threat,
                &[Target::Card(second), Target::Card(creature)],
            );
        } else {
            cast(&mut g, threat, Some(Target::Card(protected)));
        }
        act(&mut g, Action::Pass);
        g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
        cast(&mut g, save, Some(Target::Spell(threat)));
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        let mut gone = g.clone();
        gone.move_object(protected, Zone::Exile);
        gone.move_object(protected, Zone::Battlefield);
        pass_pair(&mut gone);
        assert_eq!(gone.hand_count(p), 0);
        assert_eq!(gone.object_view(threat).zone, Zone::Stack);
        if name == "Frostveil Ambush" {
            settle(&mut gone);
            assert!(gone.object_view(second).tapped);
            assert!(!gone.object_view(creature).tapped);
        }
        settle(&mut g);
        assert_eq!(g.object_view(threat).zone, Zone::Graveyard);
        assert_eq!(g.object_view(protected).zone, Zone::Battlefield);
        assert_eq!(g.hand_count(p), 1);
        assert!(!g.object_view(second).tapped);
    }
}

#[test]
fn keep_safe_ignores_abilities_and_player_only_spells_but_draws_against_uncounterable_spells() {
    let p = Player::P1;
    let mut g = scenario(p.other());
    let officer = field(&mut g, p.other(), "Checkpoint Officer");
    let creature = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let save = hand(&mut g, p, "Keep Safe");
    act(&mut g, activate(officer));
    act(&mut g, target(creature));
    complete(&mut g);
    act(&mut g, Action::Pass);
    reject(&mut g, Action::AnnounceCast { card: save });
    settle(&mut g);
    let shock = put(&mut g, p.other(), "Shock", Zone::Hand);
    let mut player = g.clone();
    cast(&mut player, shock, Some(Target::Player(p)));
    act(&mut player, Action::Pass);
    reject(&mut player, Action::AnnounceCast { card: save });
    cast(&mut g, shock, Some(Target::Card(creature)));
    let id = g.state.stack.last().unwrap().id;
    g.state
        .uncounterable_spell_ids
        .get_or_insert_with(Default::default)
        .push(id);
    act(&mut g, Action::Pass);
    cast(&mut g, save, Some(Target::Spell(shock)));
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);
    assert_eq!(g.object_view(creature).damage, 2);
}
