use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn ability(card: CardId, n: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability: n,
        counter_payment: Counters::default(),
    }
}
fn reach(g: &mut Game, wanted: &Action) {
    for _ in 0..12 {
        if g.legal_actions().contains(wanted) {
            return;
        }
        choose(g, |a| matches!(a, Action::Pass | Action::PutTrigger { .. }));
    }
    panic!("expected {wanted:?}, pending {:?}", g.state.pending);
}
#[test]
fn woodcaller_animates_the_target_from_the_cast_profile_and_preserves_its_land_types() {
    let p = Player::P0;
    for (proto, base) in [(false, 8), (true, 3)] {
        let mut g = scenario(p);
        let land = put(&mut g, p, "Forest", Zone::Battlefield);
        g.state.objects[land as usize].tapped = true;
        let source = put(&mut g, p, "Woodcaller Automaton", Zone::Hand);
        if proto {
            act(
                &mut g,
                Action::AnnouncePrototype {
                    card: source,
                    flash_surcharge: false,
                },
            );
            pay(&mut g);
        } else {
            cast(&mut g, source, None);
        }
        let selection = Action::ChooseTarget {
            target: Target::Card(land),
        };
        reach(&mut g, &selection);
        act(&mut g, selection);
        g.state.objects[source as usize].growth.toughness = 2;
        g.move_object(source, Zone::Graveyard);
        settle(&mut g);
        let view = g.object_view(land);
        assert_eq!(stats(&g, land), (base, base + 2));
        assert!(!view.tapped);
        assert!(view.has_subtype("Forest") && view.has_subtype("Treefolk"));
        assert!(view.keywords.contains(Keywords::HASTE));
        g.move_object(source, Zone::Battlefield);
        g.prepare_triggers();
        assert!(g.state.stack.is_empty());
    }
}
#[test]
fn titania_returns_only_owned_lands_and_counts_animated_lands_once() {
    let p = Player::P1;
    let mut g = scenario(p);
    let existing = put(&mut g, p, "Forest", Zone::Battlefield);
    let returned = put(&mut g, p, "Plains", Zone::Graveyard);
    let other = put(&mut g, p.other(), "Island", Zone::Graveyard);
    let unused = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let face = put(&mut g, p, "Titania, Gaea Incarnate", Zone::Hand);
    g.move_object(face, Zone::Battlefield);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(stats(&g, face), (2, 2));
    assert!(
        g.keywords(face).contains(
            Keywords::VIGILANCE
                .union(Keywords::REACH)
                .union(Keywords::TRAMPLE)
                .union(Keywords::HASTE)
        )
    );
    assert_eq!(g.object_view(returned).zone, Zone::Battlefield);
    assert!(g.object_view(returned).tapped);
    for card in [other, unused] {
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    }
    act(&mut g, ability(face, 0));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(existing),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.counter_count(existing, CounterKind::PlusOne), 4);
    assert_eq!(stats(&g, existing), (4, 4));
    let view = g.object_view(existing);
    assert!(view.has_subtype("Forest") && view.has_subtype("Elemental"));
    assert!(view.keywords.contains(Keywords::HASTE));
    assert_eq!(stats(&g, face), (2, 2));
    g.move_object(returned, Zone::Hand);
    assert_eq!(stats(&g, face), (1, 1));
}
#[test]
fn enthusiast_makes_a_tapped_powerstone_at_its_own_end_step_and_draws_for_six() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Geology Enthusiast", Zone::Battlefield);
    act(&mut g, ability(source, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);
    assert_eq!(stats(&g, source), (3, 6));
    for active in [p.other(), p] {
        let mut branch = g.clone();
        branch.state.active = active;
        branch.begin_step(Step::End);
        branch.prepare_triggers();
        settle(&mut branch);
        let ids: Vec<_> = branch.controlled_token_ids(p).collect();
        assert_eq!(ids.len(), usize::from(active == p));
        if let Some(&id) = ids.first() {
            assert!(branch.has_subtype(id, "Powerstone"));
            assert!(branch.object_view(id).tapped);
        }
    }
}
#[test]
fn dragon_pumps_only_own_artifact_creatures_and_its_unearth_exiles_on_departure() {
    let p = Player::P1;
    let mut g = scenario(p);
    let dragon = put(&mut g, p, "Artificer's Dragon", Zone::Graveyard);
    let own = put(&mut g, p, "Gingerbrute", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Gingerbrute", Zone::Battlefield);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    act(&mut g, ability(dragon, 1));
    pay(&mut g);
    settle(&mut g);
    assert!(
        g.keywords(dragon)
            .contains(Keywords::HASTE.union(Keywords::FLYING))
    );
    act(&mut g, ability(dragon, 0));
    pay(&mut g);
    settle(&mut g);
    for (id, size) in [
        (dragon, (5, 4)),
        (own, (2, 1)),
        (foe, (1, 1)),
        (bear, (2, 2)),
    ] {
        assert_eq!(stats(&g, id), size);
    }
    g.move_object(dragon, Zone::Hand);
    assert_eq!(g.object_view(dragon).zone, Zone::Exile);
}
#[test]
fn terror_ballista_unearth_attacks_and_sacrifices_before_choosing_an_enemy_creature() {
    let p = Player::P0;
    let mut g = scenario(p);
    let ballista = put(&mut g, p, "Terror Ballista", Zone::Graveyard);
    let cost = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    act(&mut g, ability(ballista, 0));
    pay(&mut g);
    settle(&mut g);
    assert!(
        g.keywords(ballista)
            .contains(Keywords::HASTE.union(Keywords::MENACE))
    );
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: ballista });
    act(&mut g, Action::FinishAttackers);
    let sacrifice = Action::Sacrifice {
        object: g.object_ref(cost),
    };
    reach(&mut g, &sacrifice);
    let own = Action::Sacrifice {
        object: g.object_ref(ballista),
    };
    reject(&mut g, own);
    let mut declined = g.clone();
    act(&mut declined, Action::DeclineEffectPayment);
    settle(&mut declined);
    assert_eq!(declined.object_view(victim).zone, Zone::Battlefield);
    act(&mut g, sacrifice);
    let target = Action::ChooseTarget {
        target: Target::Card(victim),
    };
    reach(&mut g, &target);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(ballista),
        },
    );
    act(&mut g, target);
    settle(&mut g);
    assert_eq!(g.object_view(cost).zone, Zone::Graveyard);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
}

#[test]
fn retriever_flashes_in_counts_other_soldiers_and_shields_only_the_attacking_ones() {
    let p = Player::P0;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Earth Kingdom Soldier", Zone::Battlefield);
    let absent = put(
        &mut g,
        p.other(),
        "Earth Kingdom Soldier",
        Zone::Battlefield,
    );
    let bystander = put(&mut g, p, "Earth Kingdom Soldier", Zone::Battlefield);
    let kindred = put(&mut g, p, "Firdoch Core", Zone::Battlefield);
    assert_eq!(g.object_view(kindred).kinds & 1, 0);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    let dog = put(&mut g, p, "Rescue Retriever", Zone::Hand);
    cast(&mut g, dog, None);
    settle(&mut g);
    for (id, n) in [
        (dog, 0),
        (absent, 0),
        (attacker, 1),
        (bystander, 1),
        (kindred, 1),
    ] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), n);
    }
    for (id, n) in [(dog, 1), (attacker, 0), (bystander, 1)] {
        let event = DamageEvent {
            source: g.damage_source(absent),
            target: Target::Card(id),
            amount: 1,
            combat: false,
            preventable: true,
        };
        g.apply_damage_batch(&[event]);
        g.advance_replacements(true);
        assert_eq!(g.object_view(id).damage, n);
    }
}
