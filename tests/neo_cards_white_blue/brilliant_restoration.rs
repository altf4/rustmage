use super::*;

#[test]
fn raw_attachment_checks_only_the_named_aura_host_and_incarnation() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Pacifism", Zone::Graveyard);
    let first = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let last = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut g, p, "Brilliant Restoration", Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let host = |object| Action::ChooseAuraAttachment { object };
    let mut stale = g.object_ref(first);
    stale.generation += 1;
    check_numeric_proposal(&g, host(g.object_ref(last)), true);
    check_numeric_proposal(&g, host(stale), false);
    reject(&mut g, host(stale));
    stale.card = CardId::MAX;
    check_numeric_proposal(&g, host(stale), false);
    reject(&mut g, host(stale));
}
#[test]
fn restoration_indexes_simultaneous_arrivals_once_for_all_aura_hosts() {
    let p = Player::P0;
    let mut g = scenario(p);
    let aura = put(&mut g, p, "Pacifism", Zone::Graveyard);
    let mut hosts = Vec::new();
    let mut incoming = Vec::new();
    for _ in 0..32 {
        let id = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        hosts.push(g.object_ref(id));
        let id = put(&mut g, p, "Gingerbrute", Zone::Graveyard);
        incoming.push(g.object_ref(id));
    }
    let spell = put(&mut g, p, "Brilliant Restoration", Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    Game::take_relation_reads();
    let view = g.observe(p);
    let reads = Game::take_relation_reads();
    assert_eq!(view.aura_entry.unwrap().candidates, hosts);
    let actual = view
        .actions
        .iter()
        .filter_map(|a| match a {
            Action::ChooseAuraAttachment { object } => Some(*object),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(actual, hosts);
    assert!(
        reads <= 3 * (incoming.len() + 1),
        "{reads} rows for a batch of 33"
    );
    reject(
        &mut g,
        Action::ChooseAuraAttachment {
            object: incoming[31],
        },
    );
    let object = hosts[31];
    let choice = Action::ChooseAuraAttachment { object };
    let mut indexed = g.clone();
    indexed
        .apply_index(
            p,
            g.revision(),
            view.actions.iter().position(|a| *a == choice).unwrap(),
        )
        .unwrap();
    act(&mut g, choice);
    assert_eq!(indexed.snapshot(), g.snapshot());
    settle(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(object));
}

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
