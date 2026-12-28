const DISCOUNT: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Subtype("Aura"),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
    amount: SpellReductionAmount::Fixed(1),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(DISCOUNT)],
    }],
    ..CardRules::EMPTY
};
