use super::*;

#[test]
fn graveyard_union_returns_artifact_lands_and_only_uses_preexisting_aura_hosts() {
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Scene of the Crime", Zone::Graveyard);
    let artifact_creature = put(&mut g, p, "Gingerbrute", Zone::Graveyard);
    let aura = put(&mut g, p, "Pacifism", Zone::Graveyard);
    let simple = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Swiftfoot Boots", Zone::Graveyard);
    let spell = put(&mut g, p, "Brilliant Restoration", Zone::Hand);
    let mut empty = g.clone();
    cast(&mut empty, spell, None);
    settle(&mut empty);
    assert!(empty.on_battlefield(artifact_creature));
    assert_eq!(empty.object_view(aura).zone, Zone::Graveyard);
    let host = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let incoming = g.object_ref(artifact_creature);
    reject(&mut g, Action::ChooseAuraAttachment { object: incoming });
    let object = g.object_ref(host);
    act(&mut g, Action::ChooseAuraAttachment { object });
    settle(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(object));
    assert!(g.on_battlefield(land) && g.on_battlefield(artifact_creature));
    assert!(g.object_view(land).tapped);
    assert_eq!(g.object_view(simple).zone, Zone::Graveyard);
    assert_eq!(g.object_view(foreign).zone, Zone::Graveyard);
}
