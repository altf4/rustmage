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
                skip: 1,
            },
            Instruction::damage_group(
                BattlefieldGroup::CREATURES_WITHOUT_FLYING,
                AmountValue::Fixed(5),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
