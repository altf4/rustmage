use super::*;

fn pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn until(g: &mut Game, wanted: &Action) {
    for _ in 0..16 {
        if g.legal_actions().contains(wanted) {
            return;
        }
        choose(g, |a| matches!(a, Action::Pass | Action::PutTrigger { .. }));
    }
    panic!("missing {wanted:?}");
}
fn finish(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}
fn modal(g: &mut Game, source: CardId, mode: u16, target: Option<CardId>) {
    act(g, Action::AnnounceCast { card: source });
    act(g, Action::ChooseMode { mode });
    if let Some(target) = target {
        target_card(g, target);
    }
    finish(g);
}

#[test]
fn farewell_all_fifteen_mode_combinations_move_only_the_selected_zones() {
    let p = Player::P1;
    for (mode, mask) in [1, 2, 4, 8, 3, 5, 9, 6, 10, 12, 7, 11, 13, 14, 15]
        .into_iter()
        .enumerate()
    {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Farewell", Zone::Hand);
        let artifact = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
        let creature = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let enchantment = put(&mut g, p.other(), "Doubling Season", Zone::Battlefield);
        let grave = put(&mut g, p, "Island", Zone::Graveyard);
        let enemy = put(&mut g, p.other(), "Opt", Zone::Graveyard);
        modal(&mut g, spell, mode as u16, None);
        settle(&mut g);
        for (id, bit) in [
            (artifact, 1),
            (creature, 2),
            (enchantment, 4),
            (grave, 8),
            (enemy, 8),
        ] {
            assert_eq!(
                g.object_view(id).zone == Zone::Exile,
                mask & bit != 0,
                "{mode}: {bit}"
            );
        }
        assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    }
}

#[test]
fn repelling_exile_and_light_the_way_offer_distinct_permanent_targets() {
    let p = Player::P0;
    for (name, mode, host) in [
        ("Repel the Vile", 0, "Shivan Dragon"),
        ("Repel the Vile", 1, "Doubling Season"),
        ("Light the Way", 0, "Dragonfly Suit"),
        ("Light the Way", 1, "Island"),
    ] {
        let mut g = scenario(p);
        let target = put(&mut g, p, host, Zone::Battlefield);
        g.state.objects[target as usize].tapped = true;
        let spell = put(&mut g, p, name, Zone::Hand);
        modal(&mut g, spell, mode, Some(target));
        settle(&mut g);
        match (name, mode) {
            ("Repel the Vile", _) => assert_eq!(g.object_view(target).zone, Zone::Exile),
            (_, 0) => {
                assert_eq!(g.counter_count(target, CounterKind::PlusOne), 1);
                assert!(!g.object_view(target).tapped);
            }
            _ => assert_eq!(g.object_view(target).zone, Zone::Hand),
        }
    }
}

#[test]
fn both_neon_dragons_choose_a_death_mode_and_resolve_it_after_departure() {
    let p = Player::P0;
    for (dragon, mode) in [
        ("Ao, the Dawn Sky", 0),
        ("Ao, the Dawn Sky", 1),
        ("Kairi, the Swirling Sky", 0),
        ("Kairi, the Swirling Sky", 1),
    ] {
        let mut g = scenario(p);
        let id = put(&mut g, p, dragon, Zone::Battlefield);
        let land = put(&mut g, p, "Plains", Zone::Library);
        let cheap = put(&mut g, p, "Swiftfoot Boots", Zone::Library);
        let vehicle = put(&mut g, p, "Dragonfly Suit", Zone::Battlefield);
        let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let prior = put(&mut g, p, "Opt", Zone::Graveyard);
        let kill = put(&mut g, p, "Murder", Zone::Hand);
        cast(&mut g, kill, Some(Target::Card(id)));
        let pick = Action::ChooseMode { mode };
        until(&mut g, &pick);
        act(&mut g, pick);
        if dragon.starts_with("Ao") && mode == 0 {
            pair(&mut g);
            assert!(g.observe(p.other()).library_selection.is_none());
            reject(&mut g, Action::SelectLibrary { card: land });
            act(&mut g, Action::SelectLibrary { card: cheap });
            act(&mut g, Action::FinishLibrarySelection);
            settle(&mut g);
            assert!(g.on_battlefield(cheap));
        } else if dragon.starts_with("Ao") {
            settle(&mut g);
            assert_eq!(g.counter_count(vehicle, CounterKind::PlusOne), 2);
            assert_eq!(g.counter_count(victim, CounterKind::PlusOne), 0);
        } else if mode == 0 {
            target_card(&mut g, victim);
            finish(&mut g);
            settle(&mut g);
            assert_eq!(g.object_view(victim).zone, Zone::Hand);
        } else {
            pair(&mut g);
            assert_eq!(g.object_view(cheap).zone, Zone::Graveyard);
            assert_eq!(g.object_view(land).zone, Zone::Graveyard);
            for card in [prior, kill] {
                let object = g.object_ref(card);
                act(&mut g, Action::SelectGraveyardReturn { object });
            }
            if g.legal_actions().contains(&Action::FinishGraveyardReturn) {
                act(&mut g, Action::FinishGraveyardReturn);
            }
            assert_eq!(g.object_view(prior).zone, Zone::Hand);
            assert_eq!(g.object_view(kill).zone, Zone::Hand);
        }
    }
}

#[test]
fn artifact_and_enchantment_effects_test_the_board_after_destruction() {
    let p = Player::P1;
    let mut root = scenario(p);
    let both = put(&mut root, p, "Swiftfoot Boots", Zone::Battlefield);
    root.add_characteristics_to(
        &[root.object_ref(both)],
        CharacteristicAddition {
            card_types: 32,
            creature_types: &[],
            colors: 0,
            duration: AnimationDuration::Permanent,
        },
    );
    let bear = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    for destroyed in [false, true] {
        let mut g = root.clone();
        let spell = put(&mut g, p, "Banishing Slash", Zone::Hand);
        let targets = if destroyed {
            vec![Target::Card(both)]
        } else {
            vec![]
        };
        announce(&mut g, spell, &targets);
        settle(&mut g);
        assert_eq!(
            g.state.objects.iter().filter(|o| o.is_token()).count(),
            usize::from(!destroyed)
        );
    }
    let spell = put(&mut root, p, "When We Were Young", Zone::Hand);
    announce(&mut root, spell, &[Target::Card(bear), Target::Card(other)]);
    let mut missing = root.clone();
    missing.move_object(both, Zone::Hand);
    settle(&mut missing);
    assert!(
        !missing
            .object_view(bear)
            .keywords
            .contains(Keywords::LIFELINK)
    );
    settle(&mut root);
    assert_eq!(stats(&root, bear), (4, 4));
    assert_eq!(stats(&root, other), (5, 5));
    assert!(
        root.object_view(other)
            .keywords
            .contains(Keywords::LIFELINK)
    );
}

#[test]
fn shrine_end_steps_count_current_shrines_and_blue_selects_its_player_only_after_payment() {
    let p = Player::P1;
    for name in ["Go-Shintai of Shared Purpose", "Go-Shintai of Lost Wisdom"] {
        let mut g = scenario(p);
        put(&mut g, p, name, Zone::Battlefield);
        g.begin_step(Step::End);
        g.prepare_triggers();
        pair(&mut g);
        let mut declined = g.clone();
        act(&mut declined, Action::DeclineResolutionMana);
        assert!(declined.state.stack.is_empty());
        choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
        if name.ends_with("Wisdom") {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Player(p.other()),
                },
            );
            settle(&mut g);
            assert_eq!(g.state.players[p.other().index()].library.len(), 7);
        } else {
            settle(&mut g);
            assert!(
                g.state
                    .objects
                    .iter()
                    .enumerate()
                    .any(|(i, o)| o.is_token() && g.has_subtype(i as CardId, "Spirit"))
            );
        }
    }
}

#[test]
fn kitsune_ace_and_norika_use_the_attacking_objects_event() {
    let p = Player::P0;
    let mut g = scenario(p);
    let ace = put(&mut g, p, "Kitsune Ace", Zone::Battlefield);
    g.state.objects[ace as usize].tapped = true;
    let mech = put(&mut g, p, "Dragonfly Suit", Zone::Battlefield);
    let pilot = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    act(&mut g, activate(mech, 0));
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    let crewer = g.object_ref(pilot);
    act(&mut g, Action::ChooseCrewer { object: crewer });
    act(&mut g, Action::FinishCrew);
    settle(&mut g);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: mech });
    act(&mut g, Action::FinishAttackers);
    for mode in [0, 1] {
        let mut branch = g.clone();
        let choice = Action::ChooseMode { mode };
        until(&mut branch, &choice);
        act(&mut branch, choice);
        settle(&mut branch);
        assert_eq!(
            branch
                .object_view(mech)
                .keywords
                .contains(Keywords::FIRST_STRIKE),
            mode == 0
        );
        assert_eq!(branch.object_view(ace).tapped, mode == 0);
    }
    let mut g = scenario(p);
    let samurai = put(&mut g, p, "Norika Yamazaki, the Poet", Zone::Battlefield);
    let en = put(&mut g, p, "Doubling Season", Zone::Graveyard);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: samurai });
    act(&mut g, Action::FinishAttackers);
    target_card(&mut g, en);
    settle(&mut g);
    g.state.step = Step::Main2;
    cast(&mut g, en, None);
    settle(&mut g);
    assert!(g.on_battlefield(en));
    assert!(!g.object_view(samurai).tapped);
}
