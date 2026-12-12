use super::*;

#[test]
fn damage_from_spells_and_the_actual_combat_defender_control_the_window() {
    let artifact = Card::from_name("Boarded Window").unwrap();
    let p = Player::P0;
    let mut g = scenario(p);
    let window = spawn(&mut g, p.other(), artifact, Zone::Battlefield);
    let attacker = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let battle = put(&mut g, p, "@fixture/siege-front", Zone::Battlefield);
    let defender = g.object_ref(battle);
    g.add_counter(battle, CounterKind::Defense, 8);
    g.set_battle_protector(defender, p.other());
    let original = g.snapshot();
    for (action, expected) in [
        (
            Action::AttackBattle {
                card: attacker,
                defender,
            },
            3,
        ),
        (Action::Attack { card: attacker }, 2),
    ] {
        g.restore(&original).unwrap();
        g.state.step = Step::Attackers;
        g.state.pending = Pending::Attackers;
        act(&mut g, action);
        act(&mut g, Action::FinishAttackers);
        assert_eq!(g.stats(attacker).power, expected);
    }
    g.restore(&original).unwrap();
    for n in 1..=2 {
        let spell = put(&mut g, p, "Shock", Zone::Hand);
        cast(&mut g, spell, Some(Target::Player(p.other())));
        settle(&mut g);
        assert_eq!(
            g.observe(p).players[p.other().index()].damage_received_this_turn,
            n * 2
        );
    }
    g.begin_step(Step::End);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(window).zone, Zone::Exile);
}

#[test]
fn copied_cost_card_retains_its_types_and_scaling_while_only_the_original_token_gains_haste() {
    let p = Player::P1;
    let artifact = Card::from_name("Dollhouse of Horrors").unwrap();
    let mut g = scenario(p);
    let source = spawn(&mut g, p, artifact, Zone::Battlefield);
    let creature = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let other = put(&mut g, p.other(), "Grizzly Bears", Zone::Graveyard);
    let announce = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    g.state.step = Step::End;
    reject(&mut g, announce.clone());
    g.state.step = Step::Main1;
    act(&mut g, announce);
    let illegal = g.object_ref(other);
    reject(&mut g, Action::ChooseAdditionalCost { object: illegal });
    let paid = g.object_ref(creature);
    act(&mut g, Action::ChooseAdditionalCost { object: paid });
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    assert_eq!(g.object_view(creature).zone, Zone::Exile);
    g.move_object(source, Zone::Graveyard);
    g.move_object(creature, Zone::Hand);
    settle(&mut g);
    let tokens = |g: &Game| {
        g.state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, o)| {
                (o.zone == Zone::Battlefield && o.is_token()).then_some(id as CardId)
            })
            .collect::<Vec<_>>()
    };
    let first = tokens(&g)[0];
    let first_view = g.object_view(first);
    assert!(first_view.keywords.contains(Keywords::HASTE));
    assert!(first_view.has_subtype("Construct") && first_view.has_subtype("Bear"));
    assert_eq!(first_view.kinds & 17, 17);
    assert_eq!((first_view.power, first_view.toughness), (1, 1));
    {
        let mut branch = g.clone();
        let mimic = put(
            &mut branch,
            p,
            "Taskmaster, Mercenary Mimic",
            Zone::Battlefield,
        );
        branch.begin_step(Step::Main1);
        branch.prepare_triggers();
        act(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(first),
            },
        );
        if branch.legal_actions().contains(&Action::FinishTargets) {
            act(&mut branch, Action::FinishTargets);
        }
        settle(&mut branch);
        let copy = branch.object_view(mimic);
        assert!(
            copy.has_subtype("Human")
                && copy.has_subtype("Mercenary")
                && copy.has_subtype("Villain")
        );
        assert!(!copy.has_subtype("Bear") && !copy.has_subtype("Construct"));
        assert_eq!((copy.power, copy.toughness), (1, 1));
        assert_eq!(stats(&branch, first), (1, 1));
    }
    let recipe = g.copiable_recipe(g.object_ref(first));
    g.stage_copy_creation(p, recipe, 1);
    let second = tokens(&g)[1];
    assert_eq!(
        g.stats(first),
        Stats {
            power: 2,
            toughness: 2
        }
    );
    assert_eq!(
        g.stats(second),
        Stats {
            power: 2,
            toughness: 2
        }
    );
    assert!(!g.object_view(second).keywords.contains(Keywords::HASTE));
    g.move_object(first, Zone::Exile);
    assert_eq!(
        g.stats(second),
        Stats {
            power: 1,
            toughness: 1
        }
    );
}

#[test]
fn journal_draws_for_a_tap_and_counter_or_sacrifices_without_tapping() {
    let p = Player::P0;
    let mut g = scenario(p);
    for _ in 0..2 {
        put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    }
    let journal = cast_hand(&mut g, p, "Investigator's Journal");
    settle(&mut g);
    assert_eq!(g.counter_count(journal, CounterKind::Suspect), 2);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: journal,
            ability: 0,
            counter_payment: Counters::of(CounterKind::Suspect, 1),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(journal).tapped);
    assert_eq!(g.counter_count(journal, CounterKind::Suspect), 1);
    assert_eq!(g.hand_count(p), 1);
    start(&mut g, journal, 1);
    pay(&mut g);
    assert_eq!(g.object_view(journal).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 2);
}

#[test]
fn heirloom_and_lantern_choose_either_graveyard_and_lantern_then_empties_both() {
    let p = Player::P1;
    for name in ["Honored Heirloom", "Lantern of the Lost"] {
        let mut g = scenario(p);
        let first = put(&mut g, p.other(), "Island", Zone::Graveyard);
        let mine = put(&mut g, p, "Swamp", Zone::Graveyard);
        let theirs = put(&mut g, p.other(), "Hill Giant", Zone::Graveyard);
        let art = cast_hand(&mut g, p, name);
        if name == "Honored Heirloom" {
            settle(&mut g);
            let mana = g.clone();
            for color in 0..5 {
                let mut branch = mana.clone();
                let mut production = [0; 6];
                production[color] = 1;
                act(
                    &mut branch,
                    Action::ActivateMana {
                        card: art,
                        ability: 0,
                        payment: [0; 6],
                        counter_payment: Counters::default(),
                        production,
                    },
                );
                assert!(branch.object_view(art).tapped);
                assert_eq!(
                    branch.state.players[p.index()].mana[color],
                    mana.state.players[p.index()].mana[color] + 1
                );
            }
            start(&mut g, art, 1);
            choose_target(&mut g, Target::Card(first));
            pay(&mut g);
        } else {
            pair(&mut g);
            choose_target(&mut g, Target::Card(first));
        }
        settle(&mut g);
        assert_eq!(g.object_view(first).zone, Zone::Exile);
        if name == "Lantern of the Lost" {
            let hand = g.hand_count(p);
            start(&mut g, art, 0);
            pay(&mut g);
            assert_eq!(g.object_view(art).zone, Zone::Exile);
            settle(&mut g);
            assert_eq!(g.hand_count(p), hand + 1);
            assert_eq!(g.object_view(mine).zone, Zone::Exile);
            assert_eq!(g.object_view(theirs).zone, Zone::Exile);
        }
    }
}

#[test]
fn invitation_grants_evasion_to_either_player_and_lifelink_only_to_vampires() {
    let p = Player::P0;
    for (name, vampire) in [("Vampire Spawn", true), ("Hill Giant", false)] {
        let mut g = scenario(p);
        let target = put(&mut g, p.other(), name, Zone::Battlefield);
        let art = cast_hand(&mut g, p, "Wedding Invitation");
        settle(&mut g);
        assert_eq!(g.hand_count(p), 1);
        start(&mut g, art, 0);
        choose_target(&mut g, Target::Card(target));
        pay(&mut g);
        assert_eq!(g.object_view(art).zone, Zone::Graveyard);
        settle(&mut g);
        assert!(g.keywords(target).contains(Keywords::CANT_BE_BLOCKED));
        assert_eq!(g.keywords(target).contains(Keywords::LIFELINK), vampire);
        g.finish_cleanup();
        assert!(!g.keywords(target).contains(Keywords::CANT_BE_BLOCKED));
        assert!(!g.keywords(target).contains(Keywords::LIFELINK));
    }
}

#[test]
fn knife_grants_the_creature_its_damage_trigger_and_counts_one_simultaneous_batch() {
    let p = Player::P1;
    let mut g = scenario(p);
    let knife = put(&mut g, p, "Ceremonial Knife", Zone::Battlefield);
    let wearer = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let opposing = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    start(&mut g, knife, 0);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(opposing),
        },
    );
    choose_target(&mut g, Target::Card(wearer));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, wearer), (4, 3));
    for combat in [false, true] {
        g.apply_damage_batch(&[
            DamageEvent {
                source: g.damage_source(wearer),
                target: Target::Card(opposing),
                amount: 1,
                combat,
                preventable: true,
            },
            DamageEvent {
                source: g.damage_source(wearer),
                target: Target::Player(p.other()),
                amount: 1,
                combat,
                preventable: true,
            },
        ]);
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(tokens(&g, p, "Blood").len(), usize::from(combat));
    }
}
