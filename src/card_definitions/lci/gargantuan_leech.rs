pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::LIFELINK,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            amount: SpellReductionAmount::Stat {
                value: StatValue::Sum(&[
                    StatValue::Count(CountFilter {
                        subtype: Some("Cave"),
                        ..CountFilter::controlled(0)
                    }),
                    StatValue::Count(CountFilter {
                        subtype: Some("Cave"),
                        ..CountFilter::in_your_graveyard(0)
                    }),
                ]),
                factor: 1,
            },
            turn: CostTurn::Any,
            guard: StepGuard::Always,
        })],
    }],
    ..CardRules::EMPTY
};
