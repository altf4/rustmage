use super::*;

#[test]
fn combat_damage_that_reaches_the_player_bounds_the_required_graveyard_target_and_the_return_is_optional()
 {
    let p = Player::P1;
    let q = p.other();
    for blocked in [false, true] {
        let mut g = scenario(p);
        let source = put(&mut g, p, "Venerable Warsinger", Zone::Battlefield);
        let blocker = put(&mut g, q, "Llanowar Elves", Zone::Battlefield);
        let two = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
        let three = put(&mut g, p, "Vampire Spawn", Zone::Graveyard);
        let four = put(&mut g, p, "Hill Giant", Zone::Graveyard);
        let foreign = put(&mut g, q, "Grizzly Bears", Zone::Graveyard);
        attack(&mut g, &[source]);
        assert!(!g.object_view(source).tapped);
        reach(&mut g, |g| {
            g.legal_actions().contains(&Action::FinishBlockers)
        });
        if blocked {
            act(
                &mut g,
                Action::Block {
                    attacker: source,
                    blocker,
                },
            );
        }
        act(&mut g, Action::FinishBlockers);
        reach(&mut g, |g| {
            matches!(g.state.pending, Pending::Targets { .. })
        });
        assert_eq!(
            g.state.players[q.index()].life,
            if blocked { 18 } else { 17 }
        );
        reject(&mut g, Action::FinishTargets);
        for id in [four, foreign] {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(id),
                },
            );
        }
        assert_eq!(
            g.legal_actions().contains(&Action::ChooseTarget {
                target: Target::Card(three)
            }),
            !blocked
        );
        target(&mut g, Target::Card(two));
        let mut prohibited = g.clone();
        put(&mut prohibited, q, "Weathered Runestone", Zone::Battlefield);
        pass_pair(&mut prohibited);
        reject(&mut prohibited, Action::ChooseOptional { accept: true });
        assert_eq!(prohibited.state.pending, Pending::Priority);
        assert_eq!(prohibited.object_view(two).zone, Zone::Graveyard);
        pass_pair(&mut g);
        let mut decline = g.clone();
        checked(&mut decline, Action::ChooseOptional { accept: false });
        finish(&mut decline);
        assert_eq!(decline.object_view(two).zone, Zone::Graveyard);
        checked(&mut g, Action::ChooseOptional { accept: true });
        finish(&mut g);
        assert_eq!(g.object_view(two).zone, Zone::Battlefield);
    }
}

#[test]
fn hybrid_payments_and_each_own_spell_or_copy_apply_the_two_witherbloom_life_abilities_independently()
 {
    let p = Player::P0;
    for black in 0..=2 {
        let mut g = scenario(p);
        let c = put(&mut g, p, "Witherbloom Pledgemage", Zone::Hand);
        g.state.players[p.index()].mana = [0, 0, black, 0, 2 - black, 3];
        act(&mut g, Action::AnnounceCast { card: c });
        if matches!(g.state.pending, Pending::SpellCost { .. }) {
            choose(&mut g, |a| matches!(a, Action::ChooseSpellCost { .. }));
        }
        pay(&mut g);
        finish(&mut g);
        assert_eq!(stats(&g, c), (5, 5));
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    }
    let mut g = scenario(p);
    let teach = put(&mut g, p, "Teach by Example", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: teach });
    if matches!(g.state.pending, Pending::SpellCost { .. }) {
        choose(&mut g, |a| matches!(a, Action::ChooseSpellCost { .. }));
    }
    pay(&mut g);
    finish(&mut g);
    put(&mut g, p, "Witherbloom Apprentice", Zone::Battlefield);
    put(&mut g, p, "Witherbloom Pledgemage", Zone::Battlefield);
    let permanent = put(&mut g, p, "Hill Giant", Zone::Hand);
    cast(&mut g, permanent, None);
    finish(&mut g);
    assert_eq!(g.state.players[p.index()].life, 20);
    let s = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, s, Some(Target::Player(p.other())));
    reach(&mut g, |g| {
        g.legal_actions().contains(&Action::FinishStackTargets)
    });
    checked(&mut g, Action::FinishStackTargets);
    finish(&mut g);
    assert_eq!(
        (
            g.state.players[p.index()].life,
            g.state.players[p.other().index()].life
        ),
        (24, 14)
    );
    let enemy = put(&mut g, p.other(), "Shock", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, enemy, Some(Target::Player(p)));
    finish(&mut g);
    assert_eq!(
        (
            g.state.players[p.index()].life,
            g.state.players[p.other().index()].life
        ),
        (22, 14)
    );
}

#[test]
fn the_six_witherbloom_command_pairs_distinguish_who_mills_who_recovers_and_the_target_kinds() {
    let p = Player::P1;
    let q = p.other();
    let pairs = [[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]];
    for (mode, parts) in pairs.into_iter().enumerate() {
        for player in [p, q] {
            let mut g = scenario(p);
            let top = put(&mut g, player, "Mountain", Zone::Library);
            let yard = put(&mut g, p, "Plains", Zone::Graveyard);
            let bad = put(&mut g, q, "Island", Zone::Graveyard);
            let weak = put(&mut g, q, "Hill Giant", Zone::Battlefield);
            let cheap = put(&mut g, q, "Short Bow", Zone::Battlefield);
            let high = put(&mut g, q, "Phyrexian Arena", Zone::Battlefield);
            let land = put(&mut g, q, "Swamp", Zone::Battlefield);
            let spell = put(&mut g, p, "Witherbloom Command", Zone::Hand);
            act(&mut g, Action::AnnounceCast { card: spell });
            act(&mut g, Action::ChooseMode { mode: mode as u16 });
            for part in parts {
                match part {
                    0 => target(&mut g, Target::Player(player)),
                    1 => {
                        for id in [weak, high, land] {
                            reject(
                                &mut g,
                                Action::ChooseTarget {
                                    target: Target::Card(id),
                                },
                            );
                        }
                        target(&mut g, Target::Card(cheap));
                    }
                    2 => target(&mut g, Target::Card(weak)),
                    3 => {
                        reject(
                            &mut g,
                            Action::ChooseTarget {
                                target: Target::Player(p),
                            },
                        );
                        target(&mut g, Target::Player(q));
                    }
                    _ => unreachable!(),
                }
            }
            pay(&mut g);
            if parts.contains(&0) {
                reach(&mut g, |g| {
                    g.legal_actions()
                        .iter()
                        .any(|a| matches!(a, Action::SelectGraveyardReturn { .. }))
                });
                let object = g.object_ref(bad);
                reject(&mut g, Action::SelectGraveyardReturn { object });
                reject(&mut g, Action::ChooseOptional { accept: false });
                let object = g.object_ref(if player == p { top } else { yard });
                checked(&mut g, Action::SelectGraveyardReturn { object });
            }
            finish(&mut g);
            assert_eq!(
                g.object_view(cheap).zone,
                if parts.contains(&1) {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                }
            );
            assert_eq!(
                stats(&g, weak),
                if parts.contains(&2) { (0, 2) } else { (3, 3) }
            );
            assert_eq!(
                (
                    g.state.players[p.index()].life,
                    g.state.players[q.index()].life
                ),
                if parts.contains(&3) {
                    (22, 18)
                } else {
                    (20, 20)
                }
            );
            if parts.contains(&0) {
                assert_eq!(
                    g.object_view(if player == p { top } else { yard }).zone,
                    Zone::Hand
                );
                if player == q {
                    assert_eq!(g.object_view(top).zone, Zone::Graveyard);
                }
            }
        }
    }
}

#[test]
fn zimones_land_entry_does_not_spend_a_land_play_and_the_second_ability_counts_lands_on_resolution()
{
    let p = Player::P0;
    let mut root = scenario(p);
    let source = put(&mut root, p, "Zimone, Quandrix Prodigy", Zone::Battlefield);
    let private = put(&mut root, p, "Forest", Zone::Hand);
    let other = put(&mut root, p, "Grizzly Bears", Zone::Hand);
    let mut first = root.clone();
    activate(&mut first, source, 0, None);
    pass_pair(&mut first);
    assert!(first.observe(p.other()).effect_choice.is_none());
    let object = first.object_ref(other);
    reject(&mut first, Action::PutHandLand { object });
    let mut no = first.clone();
    checked(&mut no, Action::DeclineHandEntry);
    finish(&mut no);
    assert_eq!(no.object_view(private).zone, Zone::Hand);
    let object = first.object_ref(private);
    checked(&mut first, Action::PutHandLand { object });
    finish(&mut first);
    assert!(first.object_view(private).tapped);
    assert!(!first.state.land_played);
    for _ in 0..7 {
        put(&mut root, p, "Island", Zone::Battlefield);
    }
    for eight in [false, true] {
        let mut g = root.clone();
        let extra = eight.then(|| put(&mut g, p, "Evolving Wilds", Zone::Battlefield));
        activate(&mut g, source, 1, None);
        if let Some(land) = extra {
            let mut changed = g.clone();
            activate(&mut changed, land, 0, None);
            pass_pair(&mut changed);
            checked(&mut changed, Action::FinishSearch);
            finish(&mut changed);
            assert_eq!(changed.state.players[p.index()].cards_drawn_this_turn, 1);
        }
        finish(&mut g);
        assert_eq!(
            g.state.players[p.index()].cards_drawn_this_turn,
            if eight { 2 } else { 1 }
        );
    }
}

#[test]
fn the_flying_assistant_may_put_one_of_its_controllers_spells_on_top_and_a_changed_object_stays_put()
 {
    let p = Player::P1;
    let mut g = scenario(p);
    let allowed = ["Shock", "Divination"].map(|n| put(&mut g, p, n, Zone::Graveyard));
    let bad = [
        put(&mut g, p, "Hill Giant", Zone::Graveyard),
        put(&mut g, p.other(), "Shock", Zone::Graveyard),
    ];
    let assistant = put(&mut g, p, "Biblioplex Assistant", Zone::Hand);
    cast(&mut g, assistant, None);
    reach(&mut g, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    assert!(g.keywords(assistant).contains(Keywords::FLYING));
    for id in bad {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    let mut none = g.clone();
    checked(&mut none, Action::FinishTargets);
    finish(&mut none);
    for id in allowed {
        assert_eq!(none.object_view(id).zone, Zone::Graveyard);
        let mut b = g.clone();
        target(&mut b, Target::Card(id));
        let mut stale = b.clone();
        let exile = put(&mut stale, p, "Return to Nature", Zone::Hand);
        act(&mut stale, Action::AnnounceCast { card: exile });
        act(&mut stale, Action::ChooseMode { mode: 2 });
        target(&mut stale, Target::Card(id));
        pay(&mut stale);
        finish(&mut stale);
        assert_eq!(stale.object_view(id).zone, Zone::Exile);
        finish(&mut b);
        assert_eq!(*b.state.players[p.index()].library.last().unwrap(), id);
    }
}
