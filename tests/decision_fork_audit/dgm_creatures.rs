use super::*;

const UNLEASH: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Unleash],
    }],
    ..CardRules::EMPTY
};

pub(super) fn exercise(audit: &mut Audit) {
    for counter in [false, true] {
        let mut t = Deal::new(&["Rhythm of the Wild", "Grizzly Bears"])
            .rules("Grizzly Bears", &UNLEASH)
            .start(audit);
        t.resolve("Rhythm of the Wild");
        let id = t.id("Grizzly Bears");
        t.resolve("Grizzly Bears");
        assert_eq!(t.kind(), K::EntryUnleash);
        assert_eq!(t.game().actor(), Some(P0));
        let entry = t.game().object_ref(id);
        assert_eq!(
            t.game().observe(P1).entry_unleash.unwrap().entrant,
            Some(entry)
        );
        t.reject(Action::Pass);
        t.act(Action::ChooseEntryUnleash { counter });
        assert_eq!(t.kind(), K::EntryRiot);
        assert_eq!(
            t.game().observe(P0).entry_unleash.unwrap().counter,
            Some(counter)
        );
        t.act(Action::ChooseEntryRiot { counter: false });
        assert_eq!(
            t.game().counter_count(id, CounterKind::PlusOne),
            u64::from(counter)
        );
        assert!(t.game().keywords(id).contains(Keywords::HASTE));
    }
    const DEPLOY: CardRules = spell(&[Instruction::DeployHandPermanents]);
    let mut t = Deal::new(&["Opt", "Grizzly Bears", "Bear Cub"])
        .rules("Grizzly Bears", &UNLEASH)
        .rules("Opt", &DEPLOY)
        .start(audit);
    let object = t.game().object_ref(t.id("Grizzly Bears"));
    t.resolve("Opt");
    t.act(Action::ChooseHandCard {
        object: Some(object),
    });
    t.act(Action::ChooseHandCard { object: None });
    assert_eq!(t.kind(), K::EntryUnleash);
    assert_eq!(
        t.game().observe(P0).entry_unleash.unwrap().entrant,
        Some(object)
    );
    assert_eq!(t.game().observe(P1).entry_unleash.unwrap().entrant, None);
    t.act(Action::ChooseEntryUnleash { counter: true });
}
