pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            0,
            ScalingModifier {
                subject: Subject::Source,
                value: StatValue::LegendaryCreaturesYouControl,
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            },
        )],
    }],
    ..CardRules::EMPTY
};
