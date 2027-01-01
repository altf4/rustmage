use super::*;

#[path = "../m15_support/tormentor.rs"]
mod costs;

#[test]
fn targeted_upkeep_sacrifice_life_and_decline_replay_through_the_same_offer() {
    const BEAR: CardRules = opener(2, 2);
    let mut audit = Audit::default();
    for route in [Some(0), Some(1), None] {
        let mut t = Deal::new(&["Hill Giant"])
            .other(&["Grizzly Bears"])
            .rules("Grizzly Bears", &BEAR)
            .rules("Hill Giant", &costs::WATCH)
            .start(&mut audit);
        t.resolve("Hill Giant");
        t.until(K::Targets);
        t.act(Action::ChooseTarget {
            target: Target::Player(P1),
        });
        if t.game().legal_actions().contains(&Action::FinishTargets) {
            t.act(Action::FinishTargets);
        }
        t.pass();
        assert_eq!(t.kind(), K::ResolutionMana);
        assert_eq!(t.game().actor(), Some(P1));
        let object = t.game().object_ref(t.id("Grizzly Bears"));
        if let Some(index) = route {
            t.act(Action::ChooseResolutionCost { index });
            let pay = Action::PayResolutionMana { payment: [0; 6] };
            if index == 0 {
                t.reject(pay.clone());
                t.act(Action::ChooseAdditionalCost { object });
            }
            t.act(pay);
        } else {
            t.act(Action::DeclineResolutionMana);
        }
        assert_eq!(t.kind(), K::Priority);
        assert_eq!(
            t.game().state.players[P1.index()].life,
            if route == Some(1) { 17 } else { 20 }
        );
        assert_eq!(t.game().on_battlefield(object.card), route != Some(0));
        assert_eq!(
            t.game().state.players[P0.index()].cards_drawn_this_turn,
            if route.is_none() { 1 } else { 0 }
        );
        t.pass();
    }
}
