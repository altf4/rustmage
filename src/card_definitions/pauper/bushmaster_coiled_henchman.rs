pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::DEATHTOUCH,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::CounterKeywordOther(
            CounterKind::PlusOne,
            Keywords::DEATHTOUCH,
        )],
    }],
    ..CardRules::EMPTY
};
