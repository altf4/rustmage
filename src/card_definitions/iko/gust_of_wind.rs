pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            nonland: true,
            ..ObjectTarget::OPPONENTS
        })),
        &[Instruction::RETURN_TO_HAND, Instruction::draw(1)],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            amount: SpellReductionAmount::Fixed(2),
            turn: CostTurn::Any,
            guard: StepGuard::Expression {
                value: StatValue::ControlledCreatureKeywordCount(Keywords::FLYING),
                minimum: Some(1),
                maximum: None,
            },
        })],
    }],
    ..CardRules::EMPTY
};
