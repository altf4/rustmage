// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        devour: Some(DevourSpec {
            kinds: CREATURE_KIND | PLANESWALKER_KIND,
            counters_per_permanent: 2,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
