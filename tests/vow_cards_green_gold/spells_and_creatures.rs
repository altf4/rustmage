use super::common::*;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
#[test]
fn pump_spells_add_their_abilities_and_web_untaps() {
    let p = Player::P0;
    let mut g = scenario(p);
    let wolf = enter(&mut g, "Snarling Wolf");
    activate(&mut g, wolf, 0);
    finish(&mut g);
    assert_eq!(stats(&g, wolf), (3, 3));
    reject(
        &mut g,
        Action::AnnounceActivate {
            card: wolf,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    cast_card(&mut g, "Massive Might", Some(Target::Card(wolf)));
    finish(&mut g);
    assert_eq!(stats(&g, wolf), (5, 5));
    assert!(g.keywords(wolf).contains(Keywords::TRAMPLE));
    g.state.objects[wolf as usize].tapped = true;
    cast_card(&mut g, "Witch's Web", Some(Target::Card(wolf)));
    finish(&mut g);
    assert_eq!(stats(&g, wolf), (8, 8));
    assert!(g.keywords(wolf).contains(Keywords::REACH));
    assert!(!g.object_view(wolf).tapped);
    g.finish_cleanup();
    assert_eq!(stats(&g, wolf), (1, 1));
}
#[test]
fn wurm_gains_life_on_entry_and_as_an_exile_cost_and_reclamation_only_returns_lands() {
    let p = Player::P0;
    let mut g = scenario(p);
    let w = enter(&mut g, "Bramble Wurm");
    assert_eq!(g.state.players[p.index()].life, 25);
    assert!(
        g.keywords(w)
            .contains(Keywords::TRAMPLE.union(Keywords::REACH))
    );
    g.move_object(w, Zone::Graveyard);
    activate(&mut g, w, 0);
    assert_eq!(g.object_view(w).zone, Zone::Exile);
    finish(&mut g);
    assert_eq!(g.state.players[p.index()].life, 30);
    let lands = ["Mountain", "Swamp"].map(|n| put(&mut g, p, n, Zone::Graveyard));
    let other = put(&mut g, p.other(), "Forest", Zone::Graveyard);
    let body = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    cast_card(&mut g, "Splendid Reclamation", None);
    finish(&mut g);
    for id in lands {
        assert_eq!(g.object_view(id).zone, Zone::Battlefield);
        assert!(g.object_view(id).tapped);
    }
    for id in [other, body] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
}
#[test]
fn hunters_exclude_themselves_and_wolf_toughness_follows_the_turn() {
    let p = Player::P1;
    let mut g = scenario(p);
    let hunter = enter(&mut g, "Flourishing Hunter");
    assert_eq!(g.state.players[p.index()].life, 20);
    let wolf = enter(&mut g, "Sporeback Wolf");
    assert_eq!(stats(&g, wolf), (2, 4));
    g.move_object(hunter, Zone::Graveyard);
    enter(&mut g, "Flourishing Hunter");
    assert_eq!(g.state.players[p.index()].life, 24);
    g.state.active = p.other();
    assert_eq!(stats(&g, wolf), (2, 2));
}
#[test]
fn humans_pump_disciple_and_cadet_observes_a_training_counter_only_once() {
    let p = Player::P0;
    let mut g = scenario(p);
    let disciple = enter(&mut g, "Dawnhart Disciple");
    assert_eq!(stats(&g, disciple), (2, 2));
    let cadet = enter(&mut g, "Cloaked Cadet");
    assert_eq!(stats(&g, disciple), (3, 3));
    let giant = put(&mut g, p, "Shivan Dragon", Zone::Battlefield);
    let before = g.state.players[p.index()].library.len();
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for card in [cadet, giant] {
        g.state.objects[card as usize].summoning_sick = false;
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    finish(&mut g);
    assert_eq!(g.counter_count(cadet, CounterKind::PlusOne), 1);
    assert_eq!(g.state.players[p.index()].library.len(), before - 1);
}
#[test]
fn eruth_replaces_its_controllers_draw_and_rutstein_tests_the_actual_milled_card() {
    let p = Player::P0;
    let mut g = scenario(p);
    let cards = ["Forest", "Bear Cub", "Shock"];
    for (i, name) in cards.into_iter().enumerate() {
        let card = put(&mut g, p, name, Zone::Library);
        if i == 0 {
            enter(&mut g, "Old Rutstein");
        } else {
            step(&mut g, Step::Upkeep);
            finish(&mut g);
        }
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        assert_eq!(tokens(&g, p, ["Treasure", "Insect", "Blood"][i]).len(), 1);
    }
    g.state.step = Step::Main1;
    g.give_priority();
    enter(&mut g, "Eruth, Tormented Prophet");
    let cards = ["Bear Cub", "Forest"].map(|n| put(&mut g, p, n, Zone::Library));
    g.draw_many(p, 1);
    for id in cards {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
        assert!(
            g.observe(p)
                .exile_permissions
                .iter()
                .any(|perm| perm.object == g.object_ref(id) && perm.player == p)
        );
    }
}
#[test]
fn waltzer_and_purifier_resolve_combat_and_end_step_benefits() {
    let p = Player::P1;
    let mut g = scenario(p);
    let w = enter(&mut g, "Markov Waltzer");
    let a = enter(&mut g, "Markov Purifier");
    assert!(
        g.keywords(w)
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
    assert!(g.keywords(a).contains(Keywords::LIFELINK));
    step(&mut g, Step::BeginCombat);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(w),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(a),
        },
    );
    finish(&mut g);
    assert_eq!(stats(&g, w), (2, 3));
    assert_eq!(stats(&g, a), (3, 3));
    step(&mut g, Step::End);
    assert!(g.state.stack.is_empty());
    g.gain_life(p, 1);
    step(&mut g, Step::End);
    resolve_one(&mut g);
    let lib = g.state.players[p.index()].library.len();
    choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
    finish(&mut g);
    assert_eq!(g.state.players[p.index()].library.len(), lib - 1);
}
#[test]
fn lumberknot_changes_combat_assignment_for_its_controllers_creatures() {
    let p = Player::P0;
    let mut g = scenario(p);
    let knot = enter(&mut g, "Ancient Lumberknot");
    let own = put(&mut g, p, "Apprentice Sharpshooter", Zone::Battlefield);
    let foe = put(
        &mut g,
        p.other(),
        "Apprentice Sharpshooter",
        Zone::Battlefield,
    );
    assert_eq!(g.combat_assignment_amount(knot, g.keywords(knot)), 4);
    assert_eq!(g.combat_assignment_amount(own, g.keywords(own)), 4);
    assert_eq!(g.combat_assignment_amount(foe, g.keywords(foe)), 1);
}
