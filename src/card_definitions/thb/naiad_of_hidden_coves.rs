const DISCOUNT: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Any,
    turn: CostTurn::Other,
    guard: StepGuard::Always,
    amount: SpellReductionAmount::Fixed(1),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, DISCOUNT)],
    }],
    extras: &CardExtras {
        cost_reductions: &[DISCOUNT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
