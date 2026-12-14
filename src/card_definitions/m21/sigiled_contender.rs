pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceCounterKeywords {
            kind: CounterKind::PlusOne,
            minimum: 1,
            keywords: Keywords::LIFELINK,
        }],
    }],
    ..CardRules::EMPTY
};
