use super::*;

fn pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn declare(g: &mut Game, attacker: CardId) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(g, Action::Attack { card: attacker });
    act(g, Action::FinishAttackers);
}

fn step_to(g: &mut Game, wanted: &Action) {
    for _ in 0..20 {
        if g.legal_actions().contains(wanted) {
            return;
        }
        choose(g, |a| matches!(a, Action::Pass | Action::PutTrigger { .. }));
    }
    panic!("missing {wanted:?} in {:?}", g.state.pending);
}

fn crew(g: &mut Game, source: CardId, contributor: CardId) {
    act(g, activate(source, 0));
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    let object = g.object_ref(contributor);
    act(g, Action::ChooseCrewer { object });
    act(g, Action::FinishCrew);
}

#[test]
fn vehicles_use_printed_crew_thresholds_and_hotshot_drives_as_four_power() {
    let p = Player::P0;
    for (name, base, flies) in [
        ("Futurist Sentinel", (6, 6), false),
        ("Dragonfly Suit", (3, 2), true),
        ("Imperial Recovery Unit", (3, 4), false),
        ("Mobilizer Mech", (3, 4), true),
    ] {
        let mut g = scenario(p);
        let vehicle = put(&mut g, p, name, Zone::Battlefield);
        let pilot = put(&mut g, p, "Hotshot Mechanic", Zone::Battlefield);
        let other = put(&mut g, p, "Dragonfly Suit", Zone::Battlefield);
        assert_eq!(stats(&g, pilot), (2, 1));
        crew(&mut g, vehicle, pilot);
        if name == "Mobilizer Mech" {
            let target = Action::ChooseTarget {
                target: Target::Card(other),
            };
            step_to(&mut g, &target);
            act(&mut g, target);
            if g.legal_actions().contains(&Action::FinishTargets) {
                act(&mut g, Action::FinishTargets);
            }
        }
        settle(&mut g);
        assert!(g.is_creature(vehicle));
        assert_eq!(stats(&g, vehicle), base);
        assert_eq!(
            g.object_view(vehicle).keywords.contains(Keywords::FLYING),
            flies
        );
        assert_eq!(g.is_creature(other), name == "Mobilizer Mech");
        if name == "Imperial Recovery Unit" {
            let small = put(&mut g, p, "Hotshot Mechanic", Zone::Graveyard);
            let large = put(&mut g, p, "Hill Giant", Zone::Graveyard);
            declare(&mut g, vehicle);
            let target = Action::ChooseTarget {
                target: Target::Card(small),
            };
            step_to(&mut g, &target);
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(large),
                },
            );
            act(&mut g, target);
            settle(&mut g);
            assert_eq!(g.object_view(small).zone, Zone::Hand);
        }
    }
}

#[test]
fn samurai_attack_triggers_apply_to_the_declared_warrior_and_respect_their_targets() {
    let p = Player::P1;
    for name in ["Eiganjo Exemplar", "Selfless Samurai", "Imperial Subduer"] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Battlefield);
        let warrior = put(&mut g, p, "Goblin Piker", Zone::Battlefield);
        let rival = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        declare(&mut g, warrior);
        if name == "Imperial Subduer" {
            let target = Action::ChooseTarget {
                target: Target::Card(rival),
            };
            step_to(&mut g, &target);
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(warrior),
                },
            );
            act(&mut g, target);
        }
        settle(&mut g);
        match name {
            "Eiganjo Exemplar" => assert_eq!(stats(&g, warrior), (3, 2)),
            "Selfless Samurai" => {
                assert!(g.object_view(warrior).keywords.contains(Keywords::LIFELINK));
                act(&mut g, activate(source, 0));
                target_card(&mut g, warrior);
                if matches!(g.state.pending, Pending::PayCosts { .. }) {
                    pay(&mut g);
                }
                settle(&mut g);
                assert_eq!(g.object_view(source).zone, Zone::Graveyard);
                assert!(
                    g.object_view(warrior)
                        .keywords
                        .contains(Keywords::INDESTRUCTIBLE)
                );
            }
            _ => assert!(g.object_view(rival).tapped),
        }
    }
}

#[test]
fn golden_tail_disciple_gains_life_and_moonfolk_puzzlemaker_scries_when_tapped() {
    let p = Player::P1;
    let mut g = scenario(p);
    let disciple = put(&mut g, p, "Golden-Tail Disciple", Zone::Battlefield);
    attack_through_damage(&mut g, disciple);
    assert_eq!(g.state.players[p.index()].life, 22);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    let mut g = scenario(p);
    let flyer = put(&mut g, p, "Moonfolk Puzzlemaker", Zone::Battlefield);
    declare(&mut g, flyer);
    pair(&mut g);
    assert_eq!(g.observe(p).library_choice.unwrap().remaining.len(), 1);
    assert!(g.observe(p.other()).library_choice.is_none());
}

#[test]
fn ninjutsu_returns_an_unblocked_attacker_and_preserves_each_ninjas_entry_or_damage_ability() {
    let p = Player::P1;
    for (name, generic, color) in [
        ("Blade-Blizzard Kitsune", 3, 0),
        ("Covert Technician", 1, 1),
        ("Moon-Circuit Hacker", 0, 1),
        ("Moonsnare Specialist", 2, 1),
        ("Prosperous Thief", 1, 1),
    ] {
        let mut g = scenario(p);
        let origin = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let ninja = put(&mut g, p, name, Zone::Hand);
        let rival = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let artifact = put(&mut g, p, "Swiftfoot Boots", Zone::Hand);
        let top = put(&mut g, p, "Island", Zone::Library);
        reject(&mut g, activate(ninja, 0));
        declare(&mut g, origin);
        pair(&mut g);
        act(&mut g, Action::FinishBlockers);
        g.state.players[p.index()].mana = [0; 6];
        g.state.players[p.index()].mana[color] = 1;
        g.state.players[p.index()].mana[5] = generic;
        act(&mut g, activate(ninja, 0));
        let object = g.object_ref(origin);
        act(&mut g, Action::ChooseAdditionalCost { object });
        pay(&mut g);
        pair(&mut g);
        assert_eq!(g.object_view(origin).zone, Zone::Hand);
        assert!(g.object_view(ninja).tapped);
        if name == "Moonsnare Specialist" {
            let target = Action::ChooseTarget {
                target: Target::Card(rival),
            };
            step_to(&mut g, &target);
            act(&mut g, target);
            if g.legal_actions().contains(&Action::FinishTargets) {
                act(&mut g, Action::FinishTargets);
            }
            settle(&mut g);
            assert_eq!(g.object_view(rival).zone, Zone::Hand);
        } else {
            pair(&mut g);
            match name {
                "Blade-Blizzard Kitsune" => {
                    assert_eq!(g.state.step, Step::FirstStrikeDamage);
                    pair(&mut g);
                    assert_eq!(g.state.players[p.other().index()].life, 16);
                }
                "Covert Technician" => {
                    pair(&mut g);
                    let object = g.object_ref(artifact);
                    act(&mut g, Action::PutHandPermanent { object });
                    assert!(g.on_battlefield(artifact));
                }
                "Moon-Circuit Hacker" => {
                    pair(&mut g);
                    act(&mut g, Action::ChooseOptional { accept: true });
                    assert_eq!(g.object_view(top).zone, Zone::Hand);
                    assert_eq!(g.object_view(origin).zone, Zone::Hand);
                    assert_eq!(g.state.pending, Pending::Priority);
                }
                _ => {
                    settle(&mut g);
                    assert!(
                        g.state
                            .objects
                            .iter()
                            .enumerate()
                            .any(|(i, o)| o.is_token() && g.has_subtype(i as CardId, "Treasure"))
                    );
                }
            }
        }
    }
}

#[test]
fn wanderers_intervention_only_hits_a_combatant_and_deals_four_damage() {
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Wanderer's Intervention", Zone::Hand);
    let attacker = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    declare(&mut g, attacker);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    target_card(&mut g, attacker);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(attacker).zone, Zone::Graveyard);
}
