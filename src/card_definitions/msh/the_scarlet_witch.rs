pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: false,
            filter: CastFilter::ManaValueMinimum {
                filter: &CastFilter::InstantSorcery,
                minimum: 4,
            },
            amount: SpellReductionAmount::SourcePower,
            turn: CostTurn::Any,
            guard: StepGuard::Always,
        })],
    }],
    ..CardRules::EMPTY
};
