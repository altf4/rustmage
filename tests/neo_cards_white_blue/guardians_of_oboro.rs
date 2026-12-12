use super::*;

#[test]
fn defender_remains_present_and_only_modified_controlled_creatures_can_attack() {
    let p = Player::P0;
    let mut g = scenario(p);
    let wall = put(&mut g, p, "Guardians of Oboro", Zone::Battlefield);
    let opposing = put(&mut g, p.other(), "Guardians of Oboro", Zone::Battlefield);
    let bow = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    assert!(!g.can_declare_attacker(p, wall));
    assert!(g.attach_equipment(g.object_ref(bow), g.object_ref(wall)));
    assert!(g.can_declare_attacker(p, wall));
    assert!(g.object_view(wall).keywords.contains(Keywords::DEFENDER));
    assert!(!g.can_declare_attacker(p, opposing));
    assert!(g.unattach(g.object_ref(bow)));
    assert!(!g.can_declare_attacker(p, wall));
    g.set_counters(wall, Counters::of(CounterKind::Charge, 1));
    assert!(g.can_declare_attacker(p, wall));
    g.set_counters(wall, Counters::default());
    assert!(!g.can_declare_attacker(p, wall));
}
