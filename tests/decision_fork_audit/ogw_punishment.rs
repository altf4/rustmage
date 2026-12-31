use super::*;

#[path = "../ogw_support/punishment.rs"]
mod costs;

#[test]
fn private_discard_pair_and_followup_sacrifice_replay_through_resolution() {
    const BEAR: CardRules = opener(2, 2);
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Divination"])
        .other(&["Grizzly Bears", "Shock", "Opt"])
        .rules("Grizzly Bears", &BEAR)
        .rules("Divination", &costs::TWICE)
        .start(&mut audit);
    t.cast("Divination", Some(Target::Player(P1)));
    t.pass();
    assert_eq!(t.kind(), K::ResolutionMana);
    let [bear, shock, opt] =
        ["Grizzly Bears", "Shock", "Opt"].map(|name| t.game().object_ref(t.id(name)));
    let commit = Action::PayResolutionMana { payment: [0; 6] };
    t.act(Action::ChooseResolutionCost { index: 0 });
    t.act(Action::ChooseAdditionalCost { object: shock });
    assert!(
        t.game()
            .observe(P0)
            .resolution_payment
            .unwrap()
            .selected_objects
            .is_empty()
    );
    t.reject(commit.clone());
    t.reject(Action::ChooseAdditionalCost { object: shock });
    t.act(Action::ChooseAdditionalCost { object: opt });
    t.act(commit.clone());
    assert_eq!(t.kind(), K::ResolutionMana);
    t.act(Action::ChooseResolutionCost { index: 1 });
    t.reject(Action::ChooseAdditionalCost { object: shock });
    t.act(Action::ChooseAdditionalCost { object: bear });
    t.act(commit);
    assert_eq!(t.kind(), K::Priority);
    for object in [bear, shock, opt] {
        assert_eq!(t.game().object_view(object.card).zone, Zone::Graveyard);
    }
    assert_eq!(t.game().state.players[P1.index()].life, 20);
    t.pass();
}
