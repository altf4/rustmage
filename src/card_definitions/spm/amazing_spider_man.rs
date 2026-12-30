pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::VIGILANCE.union(Keywords::REACH),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ColoredLegendaryWebSlinging(
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::White, ChoiceColor::Blue, ChoiceColor::Green],
            ),
        )],
    }],
    ..CardRules::EMPTY
};
