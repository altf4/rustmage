pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(ScalingModifier {
            subject: Subject::Source,
            value: StatValue::ControllerHandSize,
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        })],
    }],
    ..CardRules::EMPTY
};
