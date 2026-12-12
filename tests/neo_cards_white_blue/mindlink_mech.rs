use super::*;
fn pass_to(g: &mut Game, done: impl Fn(&Game) -> bool) {
    for _ in 0..32 {
        if done(g) {
            return;
        }
        choose(g, |a| matches!(a, Action::PutTrigger { .. } | Action::Pass));
    }
    panic!("pending {:?}", g.state.pending);
}
fn crew(g: &mut Game, vehicle: CardId, contributors: &[CardId]) {
    act(
        g,
        Action::AnnounceActivate {
            card: vehicle,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    for &id in contributors {
        let object = g.object_ref(id);
        act(g, Action::ChooseCrewer { object });
    }
    act(g, Action::FinishCrew);
}

#[test]
fn mindlink_copies_only_its_actual_nonlegendary_crewer() {
    let vehicle_card = Card::from_name("Mindlink Mech").unwrap();
    let player = Player::P0;
    let mut g = scenario(player);
    let source = spawn(&mut g, player, vehicle_card, Zone::Battlefield);
    let donor = put(&mut g, player, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut g, player, "Hill Giant", Zone::Battlefield);
    crew(&mut g, source, &[donor]);
    let target = Action::ChooseTarget {
        target: Target::Card(donor),
    };
    pass_to(&mut g, |g| g.legal_actions().contains(&target));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    act(&mut g, target);
    let mut blinked = g.clone();
    blinked.move_object(donor, Zone::Exile);
    blinked.move_object(donor, Zone::Battlefield);
    settle(&mut blinked);
    assert_eq!(blinked.object_view(source).name, "Mindlink Mech");
    settle(&mut g);
    let view = g.object_view(source);
    assert_eq!(view.name, "Grizzly Bears");
    assert_eq!(stats(&g, source), (4, 3));
    assert!(view.has_subtype("Vehicle") && view.has_subtype("Bear"));
    assert!(view.keywords.contains(Keywords::FLYING));
    assert_eq!(view.kinds & 17, 17);
}
