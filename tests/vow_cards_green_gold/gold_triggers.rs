use super::common::*;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
#[test]
fn anje_and_harvester_produce_blood_and_pay_their_distinct_sacrifice_costs() {
    let p = Player::P1;
    let mut g = scenario(p);
    let anje = enter(&mut g, "Anje, Maid of Dishonor");
    let harvester = enter(&mut g, "Bloodtithe Harvester");
    let blood = tokens(&g, p, "Blood");
    assert_eq!(blood.len(), 2);
    let target = put(&mut g, p.other(), "Shivan Dragon", Zone::Battlefield);
    g.state.objects[harvester as usize].summoning_sick = false;
    act(
        &mut g,
        Action::AnnounceActivate {
            card: harvester,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    finish(&mut g);
    assert_eq!(stats(&g, target), (1, 1));
    assert_eq!(g.object_view(harvester).zone, Zone::Graveyard);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: anje,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let payment = g.object_ref(blood[0]);
    act(&mut g, Action::ChooseAdditionalCost { object: payment });
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    finish(&mut g);
    assert_eq!(g.state.players[p.index()].life, 22);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    assert_eq!(tokens(&g, p, "Blood").len(), 1);
}
#[test]
fn millipede_counts_earlier_creatures_and_laid_to_rest_sees_both_events_on_a_countered_human() {
    let p = Player::P0;
    let mut g = scenario(p);
    enter(&mut g, "Laid to Rest");
    put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    put(&mut g, p, "Bear Cub", Zone::Library);
    let bug = enter(&mut g, "Moldgraf Millipede");
    assert_eq!(g.counter_count(bug, CounterKind::PlusOne), 2);
    let human = put(&mut g, p, "Dawnhart Disciple", Zone::Battlefield);
    g.add_counter(human, CounterKind::PlusOne, 1);
    let before = g.state.players[p.index()].library.len();
    g.move_object(human, Zone::Graveyard);
    g.prepare_triggers();
    finish(&mut g);
    assert_eq!(g.state.players[p.index()].life, 22);
    assert_eq!(g.state.players[p.index()].library.len(), before - 1);
}
#[test]
fn odric_counts_each_keyword_once_and_paladin_requires_a_real_plus_one_placement() {
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Serra Angel", Zone::Battlefield);
    put(&mut g, p, "Serra Angel", Zone::Battlefield);
    enter(&mut g, "Odric, Blood-Cursed");
    assert_eq!(tokens(&g, p, "Blood").len(), 2);
    let a = enter(&mut g, "Sigardian Paladin");
    assert!(!g.keywords(a).contains(Keywords::LIFELINK));
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    cast_card(&mut g, "Snakeskin Veil", Some(Target::Card(bear)));
    finish(&mut g);
    assert!(
        g.keywords(a)
            .contains(Keywords::LIFELINK.union(Keywords::TRAMPLE))
    );
    act(
        &mut g,
        Action::AnnounceActivate {
            card: a,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    finish(&mut g);
    assert!(
        g.keywords(bear)
            .contains(Keywords::TRAMPLE.union(Keywords::LIFELINK))
    );
}
