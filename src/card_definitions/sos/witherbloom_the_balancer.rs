pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING.union(Keywords::DEATHTOUCH),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
                source_only: true,
                filter: CastFilter::Any,
                amount: SpellReductionAmount::Stat {
                    value: StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
                    factor: 1,
                },
                turn: CostTurn::Any,
                guard: StepGuard::Always,
            })],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
                source_only: false,
                filter: CastFilter::InstantSorcery,
                amount: SpellReductionAmount::Stat {
                    value: StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
                    factor: 1,
                },
                turn: CostTurn::Any,
                guard: StepGuard::Always,
            })],
        },
    ],
    ..CardRules::EMPTY
};
