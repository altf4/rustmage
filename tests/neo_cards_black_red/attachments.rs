use super::*;

#[test]
fn crackling_emergence_protects_its_animated_land_after_a_real_destruction_spell() {
    let p = Player::P0;
    let mut g = scenario(p);
    let own = put(&mut g, p, "Mountain", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let aura = put(&mut g, p, "Crackling Emergence", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: aura });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(foe),
        },
    );
    super::spells_and_activations::choose_target(&mut g, Target::Card(own));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, own), (3, 3));
    assert!(g.is_creature(own) && g.keywords(own).contains(Keywords::HASTE));
    assert!(g.has_subtype(own, "Spirit") && g.has_subtype(own, "Mountain"));
    let murder = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, murder, Some(Target::Card(own)));
    settle(&mut g);
    assert!(g.on_battlefield(own));
    assert!(!g.is_creature(own));
    assert!(g.keywords(own).contains(Keywords::INDESTRUCTIBLE));
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    g.finish_cleanup();
    assert!(!g.keywords(own).contains(Keywords::INDESTRUCTIBLE));
}
