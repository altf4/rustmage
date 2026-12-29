pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    keywords: Keywords::FLYING.union(Keywords::FLASH),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            amount: SpellReductionAmount::CreaturePower {
                filter: CreatureFilter {
                    keyword: Keywords::FLYING,
                    ..CreatureFilter::YOURS
                },
                greatest: false,
            },
            turn: CostTurn::Any,
            guard: StepGuard::Always,
        })],
    }],
    ..CardRules::EMPTY
};
