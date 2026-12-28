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
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5254),
                amount: 5,
                tapped: false,
            },
            Instruction::Skip(1),
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5254),
                amount: 2,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
