use super::*;

#[path = "../support/bfz_awaken.rs"]
mod awaken;

pub(super) fn exercise(audit: &mut Audit) {
    const CREATURE: CardRules = opener(2, 2);
    let mut t = Deal::new(&["Unsummon", "Island", "Grizzly Bears"])
        .rules("Unsummon", &awaken::TARGETED)
        .rules("Grizzly Bears", &CREATURE)
        .start(audit);
    let land = t.id("Island");
    let creature = t.id("Grizzly Bears");
    let route = awaken::announce_awaken(t.game(), t.id("Unsummon"), PaidCastOrigin::Ordinary);
    t.reject(route.clone());
    t.land("Island");
    t.act(route);
    assert_eq!(t.kind(), K::Targets);
    t.reject(Action::ChooseTarget {
        target: Target::Card(land),
    });
    t.target_card("Grizzly Bears");
    assert_eq!(t.kind(), K::Targets);
    t.reject(Action::ChooseTarget {
        target: Target::Card(creature),
    });
    t.act(Action::ChooseTarget {
        target: Target::Card(land),
    });
    if t.game().legal_actions().contains(&Action::FinishTargets) {
        t.act(Action::FinishTargets);
    }
    t.finish_payment();
    t.pass();
    assert_eq!(t.game().object_view(creature).zone, Zone::Hand);
    let land = t.game().object_view(land);
    assert_eq!(
        land.kinds & (LAND_KIND | CREATURE_KIND),
        LAND_KIND | CREATURE_KIND
    );
    assert!(land.has_subtype("Island") && land.has_subtype("Elemental"));
    assert!(land.keywords.contains(Keywords::HASTE));
    assert_eq!((land.power, land.toughness), (3, 3));
}
