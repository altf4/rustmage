pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    enters: InitialCounters {
        plus_one: 2,
        ..CardRules::EMPTY.enters
    },
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledCreatureCounterRule {
            kind: Some(CounterKind::PlusOne),
            keywords: Keywords::MENACE,
        }],
    }],
    ..CardRules::EMPTY
};
