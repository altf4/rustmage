pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SingleTargetStackObject),
        &[Instruction::ChangeSingleStackTarget],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            amount: SpellReductionAmount::Fixed(3),
            turn: CostTurn::Any,
            guard: StepGuard::at_least(
                StatValue::ControlledCreaturePowerAtLeast {
                    minimum: 4,
                    other: false,
                },
                1,
            ),
        })],
    }],
    ..CardRules::EMPTY
};
