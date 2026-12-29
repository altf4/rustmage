pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            amount: SpellReductionAmount::Stat {
                value: StatValue::CountUnion(&[
                    CountFilter {
                        subtype: Some("Assassin"),
                        ..CountFilter::controlled(0)
                    },
                    CountFilter {
                        subtype: Some("Mercenary"),
                        ..CountFilter::controlled(0)
                    },
                    CountFilter {
                        subtype: Some("Pirate"),
                        ..CountFilter::controlled(0)
                    },
                    CountFilter {
                        subtype: Some("Rogue"),
                        ..CountFilter::controlled(0)
                    },
                    CountFilter {
                        subtype: Some("Warlock"),
                        ..CountFilter::controlled(0)
                    },
                ]),
                factor: 1,
            },
            turn: CostTurn::Any,
            guard: StepGuard::Always,
        })],
    }],
    ..CardRules::EMPTY
};
