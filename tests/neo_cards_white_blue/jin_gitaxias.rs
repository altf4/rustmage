use super::*;

#[test]
fn copying_own_artifact_and_countering_opposing_spell_have_independent_limits_and_exact_links() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(
        &mut g,
        p,
        "Jin-Gitaxias, Progress Tyrant",
        Zone::Battlefield,
    );
    let creature = put(&mut g, p, "Hill Giant", Zone::Hand);
    cast(&mut g, creature, None);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    let artifact = put(&mut g, p, "Swiftfoot Boots", Zone::Hand);
    cast(&mut g, artifact, None);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(
        g.state
            .objects
            .iter()
            .filter(|o| o.is_token() && o.zone == Zone::Battlefield)
            .count(),
        1
    );
    let second = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, second, Some(Target::Player(p)));
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 18);
    act(&mut g, Action::Pass);
    let first = put(&mut g, p.other(), "Shock", Zone::Hand);
    cast(&mut g, first, Some(Target::Player(p.other())));
    let link = g.state.stack.last().unwrap().related_stack.unwrap();
    assert_eq!(link.id, g.state.stack[0].id);
    assert_eq!(link.controller, p.other());
    let mut gone = g.clone();
    assert!(gone.counter_stack_item(link.id, false));
    settle(&mut gone);
    assert_eq!(gone.state.players[p.other().index()].life, 20);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 20);
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    if g.actor() == Some(p) {
        act(&mut g, Action::Pass);
    }
    let second = put(&mut g, p.other(), "Shock", Zone::Hand);
    cast(&mut g, second, Some(Target::Player(p.other())));
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 18);
}
