use crate::{forks::branch, support::*};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::*, engine::*};

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn play(g: &mut Game, name: &str, target: Option<Target>) {
    let card = put(g, P, name, Zone::Hand);
    cast(g, card, target);
}
fn aim(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn bile_blight_samples_the_one_legal_targets_name_once_across_both_sides() {
    let mut g = scenario(P);
    let first = put(&mut g, P, "Aegis Turtle", Zone::Battlefield);
    let peer = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
    g.state.objects[peer as usize].gained_keywords = Keywords::HEXPROOF;
    let other = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    play(&mut g, "Bile Blight", Some(Target::Card(first)));
    let mut invalid = g.clone();
    invalid.move_object(first, Zone::Exile);
    settle(&mut invalid);
    assert_eq!(stats(&invalid, peer), (0, 5));
    let response = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
    settle(&mut g);
    let late = put(&mut g, P, "Aegis Turtle", Zone::Battlefield);
    for id in [first, peer, response] {
        assert_eq!(stats(&g, id), (-3, 2));
    }
    assert_eq!(stats(&g, late), (0, 5));
    assert_eq!(stats(&g, other), (3, 3));
    g.state.step = Step::End;
    g.give_priority();
    passes(&mut g);
    assert_eq!(stats(&g, peer), (0, 5));
}

#[test]
fn bile_blight_does_not_match_a_second_nameless_creature() {
    let mut g = scenario(P);
    let first = put(&mut g, P, "Bear Cub", Zone::Library);
    let second = put(&mut g, P, "Bear Cub", Zone::Library);
    play(&mut g, "Ethereal Ambush", None);
    settle(&mut g);
    play(&mut g, "Bile Blight", Some(Target::Card(first)));
    settle(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    assert_eq!(g.object_view(second).zone, Zone::Battlefield);
    assert_eq!(stats(&g, second), (2, 2));
}

#[test]
fn searing_blood_and_firedancer_use_different_damage_sources() {
    let mut g = scenario(P);
    let satyr = put(&mut g, P, "Satyr Firedancer", Zone::Battlefield);
    g.state.objects[satyr as usize].gained_keywords = Keywords::LIFELINK;
    let victim = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let survivor = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
    play(&mut g, "Searing Blood", Some(Target::Card(victim)));
    passes(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(g.state.players[1].life, 20);
    passes(&mut g);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (20, 17));
    reject(&mut g, aim(satyr));
    branch(&mut g, aim(survivor));
    let mut stolen = g.clone();
    stolen.change_controller(stolen.object_ref(survivor), P);
    settle(&mut stolen);
    assert_eq!(stolen.object_view(survivor).damage, 0);
    settle(&mut g);
    assert_eq!(g.object_view(survivor).damage, 3);
    assert_eq!(g.state.players[0].life, 23);
    play(&mut g, "Shock", Some(Target::Player(P)));
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 21);
    assert_eq!(g.object_view(survivor).damage, 3);
}

#[test]
fn blood_tracks_the_exact_victim_even_after_prevention_and_checks_its_last_controller() {
    let mut g = scenario(P);
    let creature = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.add_counter(creature, CounterKind::Shield, 1);
    play(&mut g, "Searing Blood", Some(Target::Card(creature)));
    settle(&mut g);
    assert_eq!(g.object_view(creature).damage, 0);
    assert_eq!(g.counter_count(creature, CounterKind::Shield), 0);
    for blink in [true, false] {
        let mut gone = g.clone();
        if blink {
            gone.move_object(creature, Zone::Exile);
            gone.move_object(creature, Zone::Battlefield);
        } else {
            gone.state.step = Step::End;
            gone.give_priority();
            passes(&mut gone);
        }
        gone.move_object(creature, Zone::Graveyard);
        gone.give_priority();
        settle(&mut gone);
        assert_eq!(gone.state.players[1].life, 20);
    }
    g.change_controller(g.object_ref(creature), P);
    play(&mut g, "Murder", Some(Target::Card(creature)));
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (17, 20));
}

#[test]
fn pinnacle_requires_two_distinct_targets_and_hits_each_surviving_one() {
    let mut g = scenario(P);
    let creature = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
    let card = put(&mut g, P, "Pinnacle of Rage", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    act(&mut g, aim(creature));
    reject(&mut g, Action::FinishTargets);
    reject(&mut g, aim(creature));
    branch(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    pay(&mut g);
    let mut partial = g.clone();
    partial.move_object(creature, Zone::Hand);
    settle(&mut partial);
    assert_eq!(partial.state.players[1].life, 17);
    settle(&mut g);
    assert_eq!(g.object_view(creature).damage, 3);
    assert_eq!(g.state.players[1].life, 17);
}

fn scry(g: &mut Game, n: usize) {
    let view = g.observe(P).library_choice.unwrap();
    assert_eq!(view.remaining.len(), n);
    assert!(!view.surveil);
    assert!(g.observe(Q).library_choice.is_none());
    for _ in 0..n {
        choose(g, |a| {
            matches!(
                a,
                Action::ArrangeLibrary {
                    destination: LibraryDestination::Bottom,
                    ..
                }
            )
        });
    }
    settle(g);
}

#[test]
fn targeted_burn_scries_after_prevention_but_never_after_target_loss() {
    for (name, n) in [("Bolt of Keranos", 1), ("Fated Conflagration", 2)] {
        let mut g = scenario(P);
        let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        g.add_counter(bear, CounterKind::Shield, 1);
        play(&mut g, name, Some(Target::Card(bear)));
        let mut invalid = g.clone();
        invalid.move_object(bear, Zone::Exile);
        settle(&mut invalid);
        assert!(invalid.observe(P).library_choice.is_none());
        passes(&mut g);
        assert_eq!(g.object_view(bear).damage, 0);
        assert_eq!(g.counter_count(bear, CounterKind::Shield), 0);
        scry(&mut g, n);
    }
    let mut g = scenario(P);
    play(&mut g, "Bolt of Keranos", Some(Target::Player(Q)));
    passes(&mut g);
    assert_eq!(g.state.players[1].life, 17);
    scry(&mut g, 1);
}

#[test]
fn conflagration_hits_a_planeswalker_but_only_scries_on_your_turn() {
    for active in [P, Q] {
        let mut g = scenario(active);
        let id = put(&mut g, Q, "Sorin, Solemn Visitor", Zone::Battlefield);
        g.add_counter(id, CounterKind::Loyalty, 6);
        let card = put(&mut g, P, "Fated Conflagration", Zone::Hand);
        if active == Q {
            act(&mut g, Action::Pass);
        }
        act(&mut g, Action::AnnounceCast { card });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(Q),
            },
        );
        act(&mut g, aim(id));
        pay(&mut g);
        passes(&mut g);
        assert_eq!(g.counter_count(id, CounterKind::Loyalty), 1);
        if active == P {
            scry(&mut g, 2);
        } else {
            assert_eq!(g.state.pending, Pending::Priority);
        }
    }
}

#[test]
fn sands_hits_only_the_opposing_creatures_then_scries_even_with_an_empty_board() {
    for occupied in [false, true] {
        let mut g = scenario(P);
        let ally = put(&mut g, P, "Llanowar Elves", Zone::Battlefield);
        let enemies = occupied
            .then(|| ["Llanowar Elves", "Bear Cub"].map(|n| put(&mut g, Q, n, Zone::Battlefield)));
        play(&mut g, "Scouring Sands", None);
        passes(&mut g);
        if let Some(ids) = enemies {
            for id in ids {
                assert_eq!(g.object_view(id).damage, 1);
            }
        }
        scry(&mut g, 1);
        assert_eq!(g.object_view(ally).damage, 0);
        if let Some(ids) = enemies {
            assert_eq!(g.object_view(ids[0]).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn whims_uses_two_independent_random_piles_including_empty_ones() {
    let mut g = scenario(Q);
    put(&mut g, P, "Leyline of Anticipation", Zone::Battlefield);
    let first = put(&mut g, P, "Forest", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    act(&mut g, Action::Pass);
    play(&mut g, "Whims of the Fates", None);
    passes(&mut g);
    let mut predicted = g.state.rng;
    let ours = predicted.below(3) as usize;
    let theirs = predicted.below(3) as usize;
    for hit in [true, false] {
        let mut trial = g.clone();
        let entry = trial.observe(P).sacrifice_piles.unwrap();
        assert_eq!(entry.controller, P);
        assert_eq!(entry.remaining[0].len(), 2);
        let pile = BattlefieldPile::ALL[(ours + usize::from(!hit)) % 3];
        for &object in &entry.remaining[0] {
            assert_eq!(trial.actor(), Some(P));
            branch(&mut trial, Action::AssignBattlefieldPile { object, pile });
        }
        assert_eq!(trial.actor(), Some(Q));
        assert_eq!(
            trial.observe(Q).sacrifice_piles.unwrap().piles[0][(ours + usize::from(!hit)) % 3]
                .len(),
            2
        );
        assert_eq!(trial.object_view(first).zone, Zone::Battlefield);
        let object = trial.object_ref(enemy);
        branch(
            &mut trial,
            Action::AssignBattlefieldPile {
                object,
                pile: BattlefieldPile::ALL[theirs],
            },
        );
        assert_eq!(trial.state.rng, predicted);
        assert_eq!(
            trial.object_view(first).zone,
            if hit {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(trial.object_view(enemy).zone, Zone::Graveyard);
    }
}
