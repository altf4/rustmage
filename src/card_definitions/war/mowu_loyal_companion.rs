const ADD_COUNTER: ReplacementSpec = ReplacementSpec::SelfCounters {
    kind: CounterKind::PlusOne,
    factor: 1,
    add: 1,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::VIGILANCE.union(Keywords::TRAMPLE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, ADD_COUNTER)],
    }],
    extras: &CardExtras {
        replacement_effects: &[ADD_COUNTER],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
