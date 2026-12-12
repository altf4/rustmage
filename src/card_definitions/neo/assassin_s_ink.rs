const fn reduction(kinds: u16) -> SpellReduction {
    SpellReduction {
        source_only: true,
        filter: CastFilter::Any,
        amount: SpellReductionAmount::Fixed(1),
        turn: CostTurn::Any,
        guard: StepGuard::Expression {
            value: StatValue::ControlsEachPermanentType(kinds),
            minimum: Some(1),
            maximum: None,
        },
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(1 | 64)), &[Instruction::Destroy]),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CostReduction(0, reduction(16)),
            StaticAbilityFragment::CostReduction(1, reduction(32)),
        ],
    }],
    extras: &CardExtras {
        cost_reductions: &[reduction(16), reduction(32)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
