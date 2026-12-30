pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(
                0,
                ReplacementSpec::DoubleTokens { effects_only: true },
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(
                1,
                ReplacementSpec::Counters {
                    filter: ReplacementFilter::Permanent,
                    kind: None,
                    factor: 2,
                    add: 0,
                    effects_only: true,
                },
            )],
        },
    ],
    ..CardRules::EMPTY
};
