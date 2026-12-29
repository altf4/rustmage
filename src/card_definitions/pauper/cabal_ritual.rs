pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::GRAVEYARD_CARDS,
                    minimum: Some(7),
                    maximum: None,
                },
                skip: 2,
            },
            Instruction::AddMana(ManaProduction::Fixed([0, 0, 5, 0, 0, 0])),
            Instruction::Skip(1),
            Instruction::AddMana(ManaProduction::Fixed([0, 0, 3, 0, 0, 0])),
        ],
    ),
    ..CardRules::EMPTY
};
