use super::*;

#[path = "../support/bfz_isolation.rs"]
mod isolation;

pub(super) fn exercise(audit: &mut Audit) {
    const CREATURE: CardRules = opener(2, 2);
    let mut t = Deal::new(&["Walking Ballista", "Doubling Season"])
        .other(&["Grizzly Bears", "Hill Giant"])
        .rules("Walking Ballista", &isolation::ISOLATION)
        .rules("Grizzly Bears", &CREATURE)
        .rules("Hill Giant", &CREATURE)
        .start(audit);
    t.resolve("Doubling Season");
    t.announce("Walking Ballista");
    t.act(Action::ChooseX { value: 1 });
    t.finish_payment();
    t.pass();
    if t.kind() == K::OrderTriggers {
        t.first(K::OrderTriggers);
    }
    assert_eq!(t.kind(), K::Targets);
    assert_eq!(
        t.game().object_view(t.id("Walking Ballista")).zone,
        Zone::Graveyard
    );
    t.target_card("Grizzly Bears");
    assert_eq!(t.kind(), K::Targets);
    t.target_card("Hill Giant");
    t.pass();
    for name in ["Grizzly Bears", "Hill Giant"] {
        assert_eq!(t.game().object_view(t.id(name)).zone, Zone::Battlefield);
    }
}
