use crate::support::*;
use rustmage as _;
use rustmage_core::cards::Counters;
use rustmage_core::engine::*;

#[test]
fn distinct_robot_token_names() {
    let p = Player::P0;
    let mut g = scenario(p);
    let esper = put(&mut g, p, "Retrieve the Esper", Zone::Hand);
    cast(&mut g, esper, None);
    settle(&mut g);
    let warrior = (g.state.objects.len() - 1) as CardId;
    assert!(g.has_subtype(warrior, "Warrior"));
    let boosters = put(&mut g, p, "Auxiliary Boosters", Zone::Hand);
    cast(&mut g, boosters, None);
    settle(&mut g);
    let robot = g.object_view(boosters).attached_to.unwrap().card;
    assert!(g.has_subtype(robot, "Robot"));
    assert!(!g.has_subtype(robot, "Warrior"));
    let name = g.object_view(warrior).name.to_string();
    let pulse = put(&mut g, p, "Maelstrom Pulse", Zone::Hand);
    cast(&mut g, pulse, Some(Target::Card(robot)));
    settle(&mut g);
    assert_ne!(g.object_view(robot).zone, Zone::Battlefield);
    assert_eq!(
        (name.as_str(), g.object_view(warrior).zone),
        ("Robot Warrior Token", Zone::Battlefield)
    );
}

#[test]
fn pulse_destroys_both_spirits() {
    let p = Player::P0;
    let mut g = scenario(p);
    let walker = put(&mut g, p, "Kaya, Spirits' Justice", Zone::Hand);
    cast(&mut g, walker, None);
    settle(&mut g);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: walker,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut g);
    settle(&mut g);
    let first = (g.state.objects.len() - 1) as CardId;
    assert!(g.has_subtype(first, "Spirit"));
    assert_eq!(stats(&g, first), (1, 1));
    let summoning = put(&mut g, p, "Spirit Summoning", Zone::Hand);
    cast(&mut g, summoning, None);
    settle(&mut g);
    let second = (g.state.objects.len() - 1) as CardId;
    assert!(g.has_subtype(second, "Spirit"));
    assert_eq!(stats(&g, second), (3, 2));
    assert_eq!(g.object_view(first).name, "Spirit Token");
    assert_eq!(g.object_view(second).name, "Spirit Token");
    let pulse = put(&mut g, p, "Maelstrom Pulse", Zone::Hand);
    cast(&mut g, pulse, Some(Target::Card(second)));
    settle(&mut g);
    assert_ne!(g.object_view(second).zone, Zone::Battlefield);
    assert_ne!(g.object_view(first).zone, Zone::Battlefield);
}

#[test]
fn oko_elk_name() {
    let p = Player::P0;
    let mut g = scenario(p);
    let walker = put(&mut g, p, "Oko, the Ringleader", Zone::Hand);
    cast(&mut g, walker, None);
    settle(&mut g);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: walker,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut g);
    settle(&mut g);
    let elk = (g.state.objects.len() - 1) as CardId;
    assert!(g.has_subtype(elk, "Elk"));
    assert_eq!(stats(&g, elk), (3, 3));
    assert_eq!(g.object_view(elk).name, "Elk Token");
}
