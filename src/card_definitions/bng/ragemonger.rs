pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: false,
            filter: CastFilter::Subtype("Minotaur"),
            amount: SpellReductionAmount::MatchingColors([0, 0, 1, 1, 0]),
            turn: CostTurn::Any,
            guard: StepGuard::Always,
        })],
    }],
    ..CardRules::EMPTY
};
