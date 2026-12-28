use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

use super::keywords::pass_pair;
use super::permanents::{activate, play};
use crate::flows::apply_raw_and_index;
const Q: Player = Player::P1;
#[test]
fn a_poison_trigger_uses_control_at_death_not_ownership_or_cast_time() {
    for dies_now in [true, false] {
        let mut g = scenario(P);
        let id = put(
            &mut g,
            P,
            if dies_now {
                "Elite Vanguard"
            } else {
                "Hill Giant"
            },
            Zone::Battlefield,
        );
        if dies_now {
            g.record_control(g.object_ref(id), Q, None);
        }
        let s = put(&mut g, P, "Virulent Wound", Zone::Hand);
        cast(&mut g, s, Some(Target::Card(id)));
        settle(&mut g);
        if !dies_now {
            assert_eq!(g.counter_count(id, CounterKind::MinusOne), 1);
            assert_eq!(g.state.players[1].poison_counters, 0);
            g.record_control(g.object_ref(id), Q, None);
            let kill = put(&mut g, P, "Shock", Zone::Hand);
            cast(&mut g, kill, Some(Target::Card(id)));
            settle(&mut g);
        }
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        assert_eq!(g.state.players[0].poison_counters, 0);
        assert_eq!(g.state.players[1].poison_counters, 1);
    }
}
#[test]
fn all_current_auras_and_equipment_are_destroyed_together() {
    let mut g = scenario(P);
    let id = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let target = Some(Target::Card(id));
    let one = play(&mut g, "Pacifism", target);
    let two = play(&mut g, "Holy Strength", target);
    let three = play(&mut g, "Bone Saw", None);
    activate(&mut g, three, 0, target);
    let spare = play(&mut g, "Pacifism", Some(Target::Card(other)));
    let spell = put(&mut g, P, "Strip Bare", Zone::Hand);
    cast(&mut g, spell, target);
    settle(&mut g);
    for attachment in [one, two, three] {
        assert_eq!(g.object_view(attachment).zone, Zone::Graveyard);
    }
    assert!(g.on_battlefield(spare));
    assert_eq!(stats(&g, id), (3, 3));
}
#[test]
fn a_food_can_be_sacrificed_on_resolution_for_the_larger_bonus() {
    for food in [None, Some(true), Some(false)] {
        let mut g = scenario(P);
        let t = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        let forbidden = put(&mut g, Q, "Gingerbrute", Zone::Battlefield);
        let other = put(&mut g, P, "Bone Saw", Zone::Battlefield);
        let ours = food.map(|_| put(&mut g, P, "Gingerbrute", Zone::Battlefield));
        let s = put(&mut g, P, "Pippin's Bravery", Zone::Hand);
        cast(&mut g, s, Some(Target::Card(t)));
        pass_pair(&mut g);
        if let Some(id) = ours {
            for bad in [other, forbidden] {
                let object = g.object_ref(bad);
                reject(&mut g, Action::Sacrifice { object });
            }
            let action = if food == Some(true) {
                Action::Sacrifice {
                    object: g.object_ref(id),
                }
            } else {
                Action::DeclineEffectPayment
            };
            apply_raw_and_index(&mut g, action);
            assert_eq!(g.on_battlefield(id), food == Some(false));
        }
        settle(&mut g);
        assert_eq!(
            stats(&g, t),
            if food == Some(true) { (6, 6) } else { (4, 4) }
        );
    }
}
#[test]
fn two_untap_steps_are_skipped_but_only_combat_damage_is_prevented() {
    let mut g = scenario(P);
    let id = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let s = put(&mut g, P, "Telekinesis", Zone::Hand);
    cast(&mut g, s, Some(Target::Card(id)));
    settle(&mut g);
    assert!(g.object_view(id).tapped);
    for combat in [true, false] {
        let event = DamageEvent {
            target: Target::Player(P),
            source: g.damage_source(id),
            combat,
            preventable: true,
            amount: 3,
        };
        g.apply_damage_batch(&[event]);
        g.advance_replacements(true);
        assert_eq!(g.state.players[0].life, if combat { 20 } else { 17 });
    }
    for step in 1..=5 {
        g.state.step = Step::End;
        pass_pair(&mut g);
        assert_eq!(g.object_view(id).tapped, step < 5);
    }
}
