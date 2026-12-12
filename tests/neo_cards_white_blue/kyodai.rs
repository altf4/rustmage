use super::*;
fn advance(g: &mut Game, done: impl Fn(&Game) -> bool) {
    for _ in 0..26 {
        if done(g) {
            return;
        }
        choose(g, |a| matches!(a, Action::PutTrigger { .. } | Action::Pass));
    }
    panic!("missing choice, {:?}", g.state.pending);
}

#[test]
fn losing_and_regaining_a_source_ends_the_keyword_duration_even_before_resolution() {
    let p = Player::P0;
    let mut g = scenario(p);
    let recipient = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let source = put(&mut g, p, "Kyodai, Soul of Kamigawa", Zone::Hand);
    cast(&mut g, source, None);
    let choice = Action::ChooseTarget {
        target: Target::Card(recipient),
    };
    advance(&mut g, |g| g.legal_actions().contains(&choice));
    act(&mut g, choice);
    let mut before = g.clone();
    let reference = g.object_ref(source);
    before.record_control(reference, p.other(), None);
    before.record_control(reference, p, None);
    settle(&mut before);
    assert!(
        !before
            .object_view(recipient)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    settle(&mut g);
    assert!(
        g.object_view(recipient)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    let checkpoint = g.snapshot();
    g.record_control(reference, p.other(), None);
    g.record_control(reference, p, None);
    assert!(
        !g.object_view(recipient)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    g.restore(&checkpoint).unwrap();
    g.move_object(source, Zone::Exile);
    g.move_object(source, Zone::Battlefield);
    assert!(
        !g.object_view(recipient)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
}
