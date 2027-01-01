//! Cast-trigger identity, signed damage quantities and combat-only grants.
use crate::{bng_green_inspired_cards::*, forks::*, support::*};
use rustmage_core::{cards::*, engine::*};

const HERO: &str = "Hero of Leina Tower";
const REAP: &str = "Reap What Is Sown";
const PROWESS: &str = "Hunter's Prowess";

#[test]
fn heroic_pays_x_at_resolution_before_the_multi_target_spell() {
    let mut g = scenario(P);
    let hero = play(&mut g, P, HERO, None);
    let cub = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let card = put(&mut g, P, REAP, Zone::Hand);
    announce(&mut g, card, &[Target::Card(hero), Target::Card(cub)]);
    assert_eq!(g.state.stack.len(), 2);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 3];
    passes(&mut g);
    assert!(g.observe(Q).x_choice.is_none());
    reject(&mut g, Action::Pass);
    reject(&mut g, Action::ChooseX { value: 4 });
    for action in [Action::DeclineResolutionMana, Action::ChooseX { value: 0 }] {
        let mut free = g.clone();
        branch(&mut free, action);
        assert_eq!(stats(&free, hero), (1, 1));
        settle(&mut free);
        assert_eq!(stats(&free, hero), (2, 2));
        assert_eq!(free.state.players[0].mana[5], 3);
    }
    branch(&mut g, Action::ChooseX { value: 3 });
    reject(&mut g, Action::Pass);
    reject(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    branch(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 3],
        },
    );
    assert_eq!(g.state.pending, Pending::Priority);
    assert_eq!(g.counter_count(hero, CounterKind::PlusOne), 3);
    assert_eq!(stats(&g, cub), (2, 2));
    assert_eq!(g.state.players[0].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(stats(&g, hero), (5, 5));
    assert_eq!(stats(&g, cub), (3, 3));
}

#[test]
fn heroic_ignores_opposing_spells_retargeting_and_uncast_copies() {
    for (answer, copy) in [("Bolt Bend", false), ("Narset's Reversal", true)] {
        let mut g = scenario(P);
        let hero = put(&mut g, P, HERO, Zone::Battlefield);
        let other = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let growth = put(&mut g, P, "Giant Growth", Zone::Hand);
        let redirect = put(&mut g, P, answer, Zone::Hand);
        cast(&mut g, growth, Some(Target::Card(other)));
        cast(&mut g, redirect, Some(Target::Spell(growth)));
        passes(&mut g);
        branch(
            &mut g,
            Action::SetStackTarget {
                index: 0,
                target: Target::Card(hero),
            },
        );
        if g.legal_actions().contains(&Action::FinishStackTargets) {
            act(&mut g, Action::FinishStackTargets);
        }
        assert_eq!(g.state.stack.len(), 1);
        assert_eq!(g.state.stack[0].is_copy, copy);
        settle(&mut g);
        assert_eq!(stats(&g, hero), (4, 4));
        act(&mut g, Action::Pass);
        play(&mut g, Q, "Giant Growth", Some(hero));
        assert_eq!(stats(&g, hero), (7, 7));
        assert_eq!(g.counter_count(hero, CounterKind::PlusOne), 0);
    }
}

#[test]
fn reap_and_mischief_require_distinct_targets_and_resolve_for_survivors() {
    for (name, max, bonus) in [(REAP, 3, 1), ("Mischief and Mayhem", 2, 4)] {
        for n in 0..=max {
            for blink in [false, true] {
                let mut g = scenario(P);
                let ids = [P, Q, P, Q].map(|p| put(&mut g, p, "Bear Cub", Zone::Battlefield));
                let land = put(&mut g, Q, "Forest", Zone::Battlefield);
                let card = put(&mut g, P, name, Zone::Hand);
                act(&mut g, Action::AnnounceCast { card });
                reject(&mut g, target(land));
                for &id in &ids[..n] {
                    branch(&mut g, target(id));
                    reject(&mut g, target(id));
                }
                if n == max {
                    reject(&mut g, target(ids[n]));
                }
                if g.legal_actions().contains(&Action::FinishTargets) {
                    branch(&mut g, Action::FinishTargets);
                }
                pay(&mut g);
                if blink {
                    g.move_object(ids[0], Zone::Exile);
                    g.move_object(ids[0], Zone::Battlefield);
                }
                settle(&mut g);
                for (i, id) in ids.into_iter().enumerate() {
                    let affected = i < n && !(i == 0 && blink);
                    let expected = if affected { 2 + bonus } else { 2 };
                    assert_eq!(stats(&g, id), (expected, expected));
                    assert_eq!(
                        g.counter_count(id, CounterKind::PlusOne),
                        if affected && name == REAP { 1 } else { 0 }
                    );
                }
                g.finish_cleanup();
                for (i, id) in ids.into_iter().enumerate() {
                    let expected = if name == REAP && i < n && !(i == 0 && blink) {
                        3
                    } else {
                        2
                    };
                    assert_eq!(stats(&g, id), (expected, expected));
                }
            }
        }
    }
}

#[test]
fn skyreaping_samples_current_devotion_and_all_fliers_in_one_damage_batch() {
    let mut g = scenario(P);
    let green = put(&mut g, P, "Colossal Dreadmaw", Zone::Battlefield);
    let ground = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let ally = put(&mut g, P, "Serra Angel", Zone::Battlefield);
    let foe = put(&mut g, Q, "Serra Angel", Zone::Battlefield);
    let protected = put(&mut g, Q, "Wind Drake", Zone::Battlefield);
    g.add_counter(protected, CounterKind::Shield, 1);
    let fliers: Vec<_> = (0..40)
        .map(|_| put(&mut g, Q, "Wind Drake", Zone::Battlefield))
        .collect();
    let spell = put(&mut g, P, "Skyreaping", Zone::Hand);
    cast(&mut g, spell, None);
    let mut reduced = g.clone();
    reduced.move_object(green, Zone::Exile);
    settle(&mut reduced);
    for &id in &fliers {
        assert_eq!(reduced.object_view(id).damage, 1);
    }
    settle(&mut g);
    for id in [ally, foe] {
        assert_eq!(g.object_view(id).damage, 3);
    }
    for id in [ground, protected, green] {
        assert_eq!(g.object_view(id).damage, 0);
    }
    assert_eq!(g.counter_count(protected, CounterKind::Shield), 0);
    for id in fliers {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(g.state.players[0].life, 20);
    assert_eq!(g.state.players[1].life, 20);
}

#[test]
fn skyreaping_obeys_imaginations_grant_and_prohibition() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Archetype of Imagination", Zone::Battlefield);
    let cub = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let opposing = put(&mut g, Q, "Wind Drake", Zone::Battlefield);
    play(&mut g, P, "Skyreaping", None);
    assert_eq!(g.object_view(source).damage, 1);
    assert_eq!(g.object_view(cub).damage, 1);
    assert_eq!(g.object_view(opposing).damage, 0);
}

#[test]
fn prowess_draws_for_actual_trample_overflow_and_again_on_the_second_strike() {
    let mut g = scenario(P);
    let ace = put(&mut g, P, "Fencing Ace", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    play(&mut g, P, PROWESS, Some(ace));
    assert_eq!(stats(&g, ace), (4, 4));
    assert!(g.keywords(ace).contains(Keywords::TRAMPLE));
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: ace });
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    act(
        &mut g,
        Action::Block {
            blocker,
            attacker: ace,
        },
    );
    act(&mut g, Action::FinishBlockers);
    let mut prevented = g.clone();
    let forest = put(&mut prevented, P, "Forest", Zone::Battlefield);
    act(&mut prevented, Action::TapMana { card: forest });
    play(&mut prevented, P, "Fog", None);
    for (mut trial, fog) in [(prevented, true), (g, false)] {
        for _ in 0..32 {
            if trial.state.step == Step::Main2 {
                break;
            }
            if let Some(range) = trial.damage_assignment_range() {
                let amount = if range.target == Target::Card(blocker) {
                    2
                } else {
                    range.maximum
                };
                branch(
                    &mut trial,
                    Action::AssignDamage {
                        target: range.target,
                        amount,
                    },
                );
            } else {
                act(&mut trial, Action::Pass);
            }
        }
        assert_eq!(trial.state.step, Step::Main2);
        assert_eq!(trial.state.players[1].life, if fog { 20 } else { 14 });
        assert_eq!(
            trial.state.players[0].cards_drawn_this_turn,
            if fog { 0 } else { 6 }
        );
        trial.finish_cleanup();
        assert_eq!(stats(&trial, ace), (1, 1));
        assert!(!trial.keywords(ace).contains(Keywords::TRAMPLE));
    }
}

#[test]
fn the_prowess_bearer_controller_draws_only_for_combat_damage_to_players() {
    let mut g = scenario(P);
    let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let walker = play(&mut g, P, "Kiora, the Crashing Wave", None);
    play(&mut g, P, PROWESS, Some(foe));
    for (target, combat, n) in [
        (Target::Card(walker), true, 0),
        (Target::Player(P), false, 0),
        (Target::Player(P), true, 2),
    ] {
        let mut trial = g.clone();
        trial.apply_damage_batch(&[DamageEvent {
            source: trial.damage_source(foe),
            target,
            combat,
            amount: 2,
            preventable: true,
        }]);
        trial.advance_replacements(true);
        trial.prepare_triggers();
        settle(&mut trial);
        assert_eq!(trial.state.players[1].cards_drawn_this_turn, n);
        assert_eq!(trial.state.players[0].cards_drawn_this_turn, 0);
    }
}
