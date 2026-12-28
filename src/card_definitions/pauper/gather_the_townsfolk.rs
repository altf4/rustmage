pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::ControllerLife,
                    minimum: None,
                    maximum: Some(5),
                },
                skip: 2,
            },
            Instruction::create_tokens(Card::from_catalogue_id(5254), 5),
            Instruction::Skip(1),
            Instruction::create_tokens(Card::from_catalogue_id(5254), 2),
        ],
    ),
    ..CardRules::EMPTY
};
