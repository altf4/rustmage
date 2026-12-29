pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::GRAVEYARD_CARDS,
                    minimum: Some(7),
                    maximum: None,
                },
                skip: 2,
            },
            Instruction::DamageWithController {
                damage: 4,
                controller_damage: AmountValue::Fixed(4),
            },
            Instruction::Skip(1),
            Instruction::damage(4),
        ],
    ),
    ..CardRules::EMPTY
};
