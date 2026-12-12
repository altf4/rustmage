use super::*;

#[test]
fn paying_for_a_solo_attack_creates_a_new_untargeted_attachment_trigger() {
    let p = Player::P1;
    let mut g = scenario(p);
    let pick = put(&mut g, p, "Ancestral Katana", Zone::Battlefield);
    let attacker = put(&mut g, p, "Goblin Piker", Zone::Battlefield);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert!(decline.object_view(pick).attached_to.is_none());
    let saved = g.snapshot();
    let cost = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::PayResolutionMana { .. }))
        .unwrap();
    let idx = g.legal_actions().iter().position(|a| *a == cost).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, g.revision(), idx).unwrap();
    act(&mut g, cost);
    assert_eq!(g.snapshot(), indexed.snapshot());
    let trigger = g.state.stack.last().unwrap();
    assert!(trigger.targets.is_empty());
    assert_eq!(trigger.entering_object, Some(g.object_ref(attacker)));
    indexed.move_object(attacker, Zone::Hand);
    indexed.move_object(attacker, Zone::Battlefield);
    settle(&mut indexed);
    assert!(indexed.object_view(pick).attached_to.is_none());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, Action::DeclineResolutionMana);
    settle(&mut g);
    assert_eq!(
        g.object_view(pick).attached_to,
        Some(g.object_ref(attacker))
    );
}
