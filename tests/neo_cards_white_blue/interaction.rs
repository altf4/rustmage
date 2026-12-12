use super::*;

fn select_clause(g: &mut Game, wanted: CastCostClause) {
    let index = g
        .observe(g.actor().unwrap())
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == wanted && !row.paid)
        .unwrap();
    act(
        g,
        Action::ChooseCastCost {
            clause: index as u16,
        },
    );
}

fn pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn a_white_march_checks_the_objects_mana_value_and_blue_march_phases_multiple_controllers() {
    let p = Player::P0;
    for white in [true, false] {
        let mut g = scenario(p);
        let (name, pitch, color) = if white {
            ("March of Otherworldly Light", "Golden-Tail Disciple", 0)
        } else {
            ("March of Swirling Mist", "Moonfolk Puzzlemaker", 1)
        };
        let spell = put(&mut g, p, name, Zone::Hand);
        let discarded = put(&mut g, p, pitch, Zone::Hand);
        let one = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let two = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let costly = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        g.state.players[p.index()].mana = [0; 6];
        g.state.players[p.index()].mana[color] = 1;
        act(&mut g, Action::AnnounceCast { card: spell });
        act(&mut g, Action::ChooseX { value: 2 });
        act(&mut g, Action::ChooseX { value: 1 });
        if white {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(costly),
                },
            );
        }
        target_card(&mut g, one);
        if !white {
            let mut stop_after_one = g.clone();
            act(&mut stop_after_one, Action::FinishTargets);
            assert!(matches!(
                stop_after_one.state.pending,
                Pending::PayCosts { .. }
            ));
            target_card(&mut g, two);
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(costly),
                },
            );
        }
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        act(&mut g, Action::BeginOrderedCosts);
        select_clause(&mut g, CastCostClause::Additional);
        let object = g.object_ref(discarded);
        act(&mut g, Action::ChooseAdditionalCost { object });
        select_clause(&mut g, CastCostClause::Mana);
        pay(&mut g);
        assert_eq!(g.object_view(discarded).zone, Zone::Exile);
        settle(&mut g);
        if white {
            assert_eq!(g.object_view(one).zone, Zone::Exile);
            assert!(g.on_battlefield(two));
        } else {
            assert!(!g.on_battlefield(one));
            assert!(!g.on_battlefield(two));
            g.phase_in_for_untap(p);
            assert!(g.on_battlefield(one));
            assert!(!g.on_battlefield(two));
        }
        assert!(g.on_battlefield(costly));
    }
}
#[test]
fn regents_authority_uses_the_targets_live_enchantment_or_legendary_status() {
    let p = Player::P1;
    for (name, permanent) in [
        ("Grizzly Bears", 0),
        ("Spirited Companion", 1),
        ("Light-Paws, Emperor's Voice", 1),
    ] {
        let mut g = scenario(p);
        let target = put(&mut g, p, name, Zone::Battlefield);
        let base = stats(&g, target);
        let spell = put(&mut g, p, "Regent's Authority", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(target)));
        settle(&mut g);
        assert_eq!(stats(&g, target), (base.0 + 2, base.1 + 2));
        assert_eq!(g.counter_count(target, CounterKind::PlusOne), permanent);
        g.finish_cleanup();
        assert_eq!(
            stats(&g, target),
            (
                base.0 + i128::from(permanent),
                base.1 + i128::from(permanent)
            )
        );
    }
}
#[test]
fn essence_capture_counters_a_creature_spell_and_can_place_the_counter_independently() {
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p.other(), "Essence Capture", Zone::Hand);
    let victim = put(&mut g, p, "Hill Giant", Zone::Hand);
    let bear = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    cast(&mut g, victim, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Spell(victim),
        },
    );
    let mut none = g.clone();
    act(&mut none, Action::FinishTargets);
    pay(&mut none);
    settle(&mut none);
    assert_eq!(none.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(none.counter_count(bear, CounterKind::PlusOne), 0);
    target_card(&mut g, bear);
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(g.counter_count(bear, CounterKind::PlusOne), 1);
}
#[test]
fn disruption_protocol_pays_one_generic_or_taps_an_artifact_to_counter_the_spell() {
    let p = Player::P1;
    for tap in [false, true] {
        let mut g = scenario(p);
        let spell = put(&mut g, p.other(), "Disruption Protocol", Zone::Hand);
        let enemy = put(&mut g, p, "Hill Giant", Zone::Hand);
        let boots = put(&mut g, p.other(), "Swiftfoot Boots", Zone::Battlefield);
        g.state.players[p.other().index()].mana = [0, 2, 0, 0, 0, 1];
        cast(&mut g, enemy, None);
        act(&mut g, Action::Pass);
        act(&mut g, Action::AnnounceCast { card: spell });
        act(
            &mut g,
            Action::ChooseSpellCost {
                cost: if tap { 0 } else { 1 },
            },
        );
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Spell(enemy),
            },
        );
        if tap {
            let object = g.object_ref(boots);
            act(&mut g, Action::ChooseAdditionalCost { object });
        }
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(boots).tapped, tap);
        assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
        assert_eq!(g.state.players[p.other().index()].mana[5], u32::from(tap));
    }
}
#[test]
fn the_prototypes_channel_choice_belongs_to_the_targets_owner() {
    let p = Player::P0;
    let mut g = scenario(p);
    let prototype = put(&mut g, p, "Moonsnare Prototype", Zone::Hand);
    let host = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.record_control(g.object_ref(host), p, None);
    act(&mut g, activate(prototype, 1));
    target_card(&mut g, host);
    pay(&mut g);
    pair(&mut g);
    assert_eq!(g.actor(), Some(p.other()));
    for destination in [LibraryDestination::Top, LibraryDestination::Bottom] {
        let mut branch = g.clone();
        let object = branch.object_ref(host);
        act(
            &mut branch,
            Action::ChooseLibraryDestination {
                object,
                destination,
            },
        );
        assert_eq!(branch.object_view(host).zone, Zone::Library);
        let library = &branch.state.players[p.other().index()].library;
        assert_eq!(
            if destination == LibraryDestination::Top {
                library.last()
            } else {
                library.first()
            },
            Some(&host)
        );
    }
}
