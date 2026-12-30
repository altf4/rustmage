use super::common::*;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
#[test]
fn caretaker_protects_other_permanents_only_at_night_and_counters_the_right_creatures() {
    let p = Player::P0;
    let mut g = scenario(p);
    let c = enter(&mut g, "Avabruck Caretaker");
    let artifact = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    step(&mut g, Step::BeginCombat);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(c),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    finish(&mut g);
    assert_eq!(g.counter_count(bear, CounterKind::PlusOne), 2);
    assert!(!g.keywords(artifact).contains(Keywords::HEXPROOF));
    g.become_day_night(DayNight::Night);
    assert_eq!(
        g.object_view(c).card,
        Card::from_name("Hollowhenge Huntmaster").unwrap()
    );
    assert!(g.keywords(artifact).contains(Keywords::HEXPROOF));
    step(&mut g, Step::BeginCombat);
    finish(&mut g);
    assert_eq!(g.counter_count(bear, CounterKind::PlusOne), 4);
    assert_eq!(g.counter_count(c, CounterKind::PlusOne), 2);
}
#[test]
fn dormant_grove_uses_postcounter_toughness_and_oddity_grants_other_creatures_its_bonus() {
    let p = Player::P0;
    let mut g = scenario(p);
    let grove = enter(&mut g, "Dormant Grove");
    let odd = enter(&mut g, "Ulvenwald Oddity");
    step(&mut g, Step::BeginCombat);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(odd),
        },
    );
    finish(&mut g);
    assert_eq!(stats(&g, odd), (5, 5));
    assert!(!g.is_creature(grove));
    step(&mut g, Step::BeginCombat);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(odd),
        },
    );
    finish(&mut g);
    assert_eq!(
        g.object_view(grove).card,
        Card::from_name("Gnarled Grovestrider").unwrap()
    );
    assert!(g.keywords(odd).contains(Keywords::VIGILANCE));
    g.state.step = Step::Main2;
    g.state.players[p.index()].mana = [8; 6];
    activate(&mut g, odd, 0);
    finish(&mut g);
    assert_eq!(
        g.object_view(odd).card,
        Card::from_name("Ulvenwald Behemoth").unwrap()
    );
    assert_eq!(stats(&g, odd), (10, 10));
    assert!(
        g.keywords(grove)
            .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
    );
    assert_eq!(stats(&g, grove), (4, 7));
}
#[test]
fn wolves_discount_outcast_and_wedding_crasher_draws_for_actual_wolf_deaths() {
    let p = Player::P1;
    let mut g = scenario(p);
    let out = put(&mut g, p, "Wolfkin Outcast", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 3];
    reject(&mut g, Action::AnnounceCast { card: out });
    let wolf = put(&mut g, p, "Sporeback Wolf", Zone::Battlefield);
    cast(&mut g, out, None);
    finish(&mut g);
    g.become_day_night(DayNight::Night);
    assert_eq!(
        g.object_view(out).card,
        Card::from_name("Wedding Crasher").unwrap()
    );
    let before = g.state.players[p.index()].library.len();
    g.move_object(wolf, Zone::Graveyard);
    g.prepare_triggers();
    finish(&mut g);
    g.move_object(out, Zone::Graveyard);
    g.prepare_triggers();
    finish(&mut g);
    assert_eq!(g.state.players[p.index()].library.len(), before - 2);
}
#[test]
fn child_of_the_pack_creates_wolves_and_savage_packmate_buffs_only_other_creatures() {
    let p = Player::P1;
    let mut g = scenario(p);
    let child = enter(&mut g, "Child of the Pack");
    activate(&mut g, child, 0);
    finish(&mut g);
    let wolf = tokens(&g, p, "Wolf")[0];
    assert_eq!(stats(&g, wolf), (2, 2));
    g.become_day_night(DayNight::Night);
    assert_eq!(
        g.object_view(child).card,
        Card::from_name("Savage Packmate").unwrap()
    );
    assert!(g.keywords(child).contains(Keywords::TRAMPLE));
    assert_eq!(stats(&g, child), (5, 5));
    assert_eq!(stats(&g, wolf), (3, 2));
}
#[test]
fn wolf_strike_uses_the_own_creature_as_damage_source_and_night_bonus_only_at_night() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Shivan Dragon", Zone::Battlefield);
    let strike = put(&mut g, p, "Wolf Strike", Zone::Hand);
    for boosted in [false, true] {
        let mut b = g.clone();
        if boosted {
            b.become_day_night(DayNight::Night);
        }
        announce(&mut b, strike, &[Target::Card(source), Target::Card(foe)]);
        finish(&mut b);
        let expected = if boosted { 4 } else { 2 };
        assert_eq!(stats(&b, source), (expected, 2));
        assert_eq!(b.object_view(foe).damage, expected);
        assert!(b.state.objects[source as usize].dealt_damage_this_turn());
    }
}
