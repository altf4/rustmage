const ANGEL_DISCOUNT: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Subtype("Angel"),
    amount: SpellReductionAmount::Fixed(2),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, ANGEL_DISCOUNT)],
    }],
    extras: &CardExtras {
        cost_reductions: &[ANGEL_DISCOUNT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
